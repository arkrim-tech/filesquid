//! Reading a library's file objects and aggregate objects (API-S-039 **Derived snapshot**):
//! what the snapshot and the catalog index are rebuilt from. Generic over the host's storage
//! backend; every function here performs storage I/O through it and none takes a filesystem
//! path.
//!
//! Object roots are discovered in bounded pages through `filesquid-ocfl`'s
//! [`StorageRoot::discover`] (Task IO-1.9, OCFL-S-004), which never lists inside an object
//! and ignores `extensions/` and root description files. Each object is read at its head:
//! its record, decoded only through the `metadata` module's codec, the head version and the
//! operation that version's message names. A tombstone of an expired file is purged history,
//! not a file, and is skipped.

use super::aggregate::{
    aggregate_object_root, aggregate_record_path, object_uuid, AGGREGATES_ROOT,
};
use super::hierarchy::{Entry, EntryKind, LibraryIndex};
use super::layout::{file_object_root, SNAPSHOT_ROOT};
use super::message::message_operation_id;
use super::original::{companion_path, decode_record};
use super::refusal::{ParentRefusal, ProfileError};
use super::store::{has_object, read_small, MAX_SNAPSHOT_ENTITIES};
use super::tombstone::TOMBSTONE_RECORD;
use super::unregistered::FILES_ROOT;
use super::CanonicalError;
use filesquid_core::FileId;
use filesquid_metadata::aggregate::{AggregateRecord, TYPE_LIBRARY};
use filesquid_metadata::store::ocfl::MAX_RECORD_BYTES;
use filesquid_ocfl::read::{Object, StorageRoot, MAX_OBJECT_ROOTS_PAGE, MAX_STORAGE_ROOT_OBJECTS};
use filesquid_ocfl::storage::StorageBackend;
use filesquid_ocfl::VersionNum;
use std::collections::BTreeMap;

/// What the head version of one object says about the operation that wrote it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeadFacts {
    /// The operation ID the head version's message names, when it names one.
    pub operation_id: Option<String>,
    /// The head version's `created` value, RFC 3339 text as written.
    pub created: String,
}

/// Every file and aggregate of a library, read from its objects alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjectsRead {
    /// The objects and their parent links.
    pub index: LibraryIndex,
    /// The head facts of each object, by its UUID.
    pub heads: BTreeMap<String, HeadFacts>,
    /// Every object whose stored parent link the hierarchy rules refuse, with the refusal.
    /// Such an object is still read, so one bad link never makes a library unreadable; the
    /// host journals and repairs it.
    pub invalid_links: Vec<(String, ParentRefusal)>,
    /// The object roots of the storage root that are outside the layout: not a file, an
    /// aggregate, the history object or the journal object. They are not read.
    pub other_roots: Vec<String>,
}

/// The object roots of a library that are neither a file's nor an aggregate's.
const KNOWN_ROOTS: [&str; 3] = [SNAPSHOT_ROOT, HISTORY_ROOT, JOURNAL_ROOT];

/// The object root of a library's PROV-O history object (API-S-028).
const HISTORY_ROOT: &str = "history";

/// The object root of a library's journal object (API-S-032).
const JOURNAL_ROOT: &str = "journal";

/// Upper bound on discovery pages for one storage root (`AGENTS.md` §22).
const MAX_DISCOVERY_PAGES: usize = (MAX_STORAGE_ROOT_OBJECTS / MAX_OBJECT_ROOTS_PAGE) + 2;

/// A decode failure of the object at `object_root` with a fixed `reason`.
fn refuse(object_root: &str, reason: &str) -> ProfileError {
    ProfileError::Canonical(CanonicalError::Decode {
        path: object_root.to_string(),
        reason: reason.to_string(),
    })
}

/// Every file object and aggregate object of the library `library_id` in the storage root
/// `backend`, discovered in bounded pages (OCFL-S-004) and each read at its head.
///
/// # Errors
/// [`ProfileError::LibraryAggregate`] when the root holds objects and not exactly one
/// `library` aggregate, or one that is not `library_id`'s; [`ProfileError::Canonical`] for
/// more than [`MAX_SNAPSHOT_ENTITIES`] objects, a record that cannot be read back, one
/// identifier carried by a file object and an aggregate object, or a storage failure.
pub async fn read_objects<B: StorageBackend>(
    backend: &B,
    library_id: &str,
) -> Result<ObjectsRead, ProfileError> {
    read_objects_with_limit(backend, library_id, MAX_SNAPSHOT_ENTITIES).await
}

/// Like [`read_objects`], enforcing at most `max_entities` file and aggregate objects.
///
/// # Errors
/// As [`read_objects`].
pub async fn read_objects_with_limit<B: StorageBackend>(
    backend: &B,
    library_id: &str,
    max_entities: usize,
) -> Result<ObjectsRead, ProfileError> {
    let limit = max_entities.clamp(1, MAX_SNAPSHOT_ENTITIES);
    let mut discovery = StorageRoot::discover(backend)
        .await
        .map_err(CanonicalError::from)?;
    let mut read = ObjectsRead {
        index: LibraryIndex::new(library_id),
        heads: BTreeMap::new(),
        invalid_links: Vec::new(),
        other_roots: Vec::new(),
    };
    let mut item_count = 0usize;
    let mut after: Option<String> = None;
    for _ in 0..MAX_DISCOVERY_PAGES {
        let page = discovery
            .next_page(after.as_deref())
            .await
            .map_err(CanonicalError::from)?;
        for object_root in &page.roots {
            if is_item_root(object_root) {
                item_count += 1;
                if item_count > limit {
                    return Err(
                        CanonicalError::Failed("library holds too many objects".into()).into(),
                    );
                }
                let object = discovery
                    .open_object(object_root)
                    .await
                    .map_err(CanonicalError::from)?;
                if let Some((entry, facts)) = read_item(backend, &object, object_root).await? {
                    if read.heads.insert(entry.id.clone(), facts).is_some() {
                        return Err(refuse(object_root, "identifier names two objects"));
                    }
                    read.index.apply(entry);
                }
            } else if !KNOWN_ROOTS.contains(&object_root.as_str()) {
                read.other_roots.push(object_root.clone());
            }
        }
        match page.next {
            Some(next) => after = Some(next),
            None => break,
        }
    }
    check_library_aggregate(&read.index)?;
    read.invalid_links = read.index.invalid_links(&|_| false);
    Ok(read)
}

/// Read the current head [`Entry`] of one object `id` (trying its known kind or both
/// `aggregates/<id>` and `files/<id>`), or `None` when no object (or only a tombstone) exists.
/// Used during CAS rebase to re-derive a changed entity directly from its object head.
///
/// # Errors
/// [`ProfileError::Canonical`] on decode or storage failure.
pub async fn read_head_entry<B: StorageBackend>(
    backend: &B,
    id: &str,
    hint: Option<&EntryKind>,
) -> Result<Option<Entry>, ProfileError> {
    let try_aggregate = !matches!(hint, Some(EntryKind::File));
    if try_aggregate {
        let agg_root = aggregate_object_root(id)?;
        if has_object(backend, &agg_root).await? {
            let object = Object::open(backend, &agg_root)
                .await
                .map_err(CanonicalError::from)?;
            return read_aggregate_entry(backend, &object, &agg_root)
                .await
                .map(Some);
        }
    }
    let try_file = !matches!(hint, Some(EntryKind::Aggregate(_)));
    if try_file {
        if let Ok(file_id) = FileId::new(id) {
            let f_root = file_object_root(&file_id)?;
            if has_object(backend, &f_root).await? {
                let object = Object::open(backend, &f_root)
                    .await
                    .map_err(CanonicalError::from)?;
                return read_file_entry(backend, &object, &f_root).await;
            }
        }
    }
    Ok(None)
}

/// Whether `object_root` is an aggregate or file object root.
fn is_item_root(object_root: &str) -> bool {
    under(object_root, AGGREGATES_ROOT) || under(object_root, FILES_ROOT)
}

/// Whether the object root `object` lies directly in the folder `dir`.
fn under(object: &str, dir: &str) -> bool {
    object
        .strip_prefix(dir)
        .and_then(|rest| rest.strip_prefix('/'))
        .is_some_and(|id| !id.is_empty() && !id.contains('/'))
}

/// Check that a library with objects has exactly one `library` aggregate, its own.
fn check_library_aggregate(index: &LibraryIndex) -> Result<(), ProfileError> {
    let libraries: Vec<&Entry> = index
        .entries()
        .filter(|entry| entry.kind.is_type(TYPE_LIBRARY))
        .collect();
    match libraries.as_slice() {
        [] if index.is_empty() => Ok(()),
        [] => Err(ProfileError::LibraryAggregate("library_aggregate_missing")),
        [library] if library.id == index.library_id() => Ok(()),
        [_] => Err(ProfileError::LibraryAggregate("library_aggregate_mismatch")),
        _ => Err(ProfileError::LibraryAggregate("library_aggregate_repeated")),
    }
}

/// The entry and head facts of the object at `object_root`, or `None` for a tombstone.
async fn read_item<B: StorageBackend>(
    backend: &B,
    object: &Object<'_, B>,
    object_root: &str,
) -> Result<Option<(Entry, HeadFacts)>, ProfileError> {
    let facts = head_facts(object);
    let entry = match under(object_root, AGGREGATES_ROOT) {
        true => Some(read_aggregate_entry(backend, object, object_root).await?),
        false => read_file_entry(backend, object, object_root).await?,
    };
    Ok(entry.map(|entry| (entry, facts)))
}

/// The operation and creation time of the head version of `object`. Pure.
fn head_facts<B: StorageBackend>(object: &Object<'_, B>) -> HeadFacts {
    let head = object.history().pop();
    HeadFacts {
        operation_id: head
            .as_ref()
            .and_then(|version| version.message.as_deref())
            .and_then(message_operation_id),
        created: head.map(|version| version.created).unwrap_or_default(),
    }
}

/// The UUID of `object` when it is identified as `urn:uuid:<uuid>` and stored at
/// `expected_root(<uuid>)`: an object under another name or at another place is refused.
fn placed_uuid<'o, B: StorageBackend>(
    object: &'o Object<'_, B>,
    object_root: &str,
    expected_root: &dyn Fn(&str) -> Option<String>,
) -> Result<&'o str, ProfileError> {
    let uuid = object_uuid(object.id())
        .ok_or_else(|| refuse(object_root, "object identifier is not a UUID URN"))?;
    match expected_root(uuid).as_deref() == Some(object_root) {
        true => Ok(uuid),
        false => Err(refuse(
            object_root,
            "object is not at the place of its identifier",
        )),
    }
}

/// The verified bytes of the record at `record_path` in the head of `object`, as text.
async fn read_record_text<B: StorageBackend>(
    backend: &B,
    object: &Object<'_, B>,
    object_root: &str,
    record_path: &str,
) -> Result<String, ProfileError> {
    let state = object.state(object.head()).map_err(CanonicalError::from)?;
    let file = state
        .get(record_path)
        .ok_or_else(|| refuse(object_root, "object has no record"))?;
    let bytes = read_small(object, backend, file, MAX_RECORD_BYTES).await?;
    String::from_utf8(bytes).map_err(|_| refuse(object_root, "record is not UTF-8"))
}

/// The entry of the aggregate object at `object_root`, read through the `metadata` codec.
async fn read_aggregate_entry<B: StorageBackend>(
    backend: &B,
    object: &Object<'_, B>,
    object_root: &str,
) -> Result<Entry, ProfileError> {
    let (record, version) = read_aggregate_at(backend, object, object_root).await?;
    Ok(Entry::of_aggregate(&record, &version.to_string()))
}

/// The record and head version of the aggregate `object` stored at `object_root`.
async fn read_aggregate_at<B: StorageBackend>(
    backend: &B,
    object: &Object<'_, B>,
    object_root: &str,
) -> Result<(AggregateRecord, VersionNum), ProfileError> {
    let expected = |uuid: &str| aggregate_object_root(uuid).ok();
    let uuid = placed_uuid(object, object_root, &expected)?;
    let path = aggregate_record_path(uuid)?;
    let text = read_record_text(backend, object, object_root, &path).await?;
    let record = AggregateRecord::from_markdown(&text)
        .map_err(|_| refuse(object_root, "not an aggregate record"))?;
    record
        .check_object(object.id())
        .map_err(|_| refuse(object_root, "record names another object"))?;
    Ok((record, object.head().clone()))
}

/// The entry of the file object at `object_root`, or `None` when it is a tombstone.
async fn read_file_entry<B: StorageBackend>(
    backend: &B,
    object: &Object<'_, B>,
    object_root: &str,
) -> Result<Option<Entry>, ProfileError> {
    let state = object.state(object.head()).map_err(CanonicalError::from)?;
    if state.get(TOMBSTONE_RECORD).is_some() {
        return Ok(None);
    }
    let expected = |uuid: &str| {
        FileId::new(uuid)
            .ok()
            .and_then(|id| file_object_root(&id).ok())
    };
    let uuid = placed_uuid(object, object_root, &expected)?;
    let file_id = FileId::new(uuid).map_err(|_| refuse(object_root, "not a file identifier"))?;
    let path = companion_path(&file_id)?;
    let text = read_record_text(backend, object, object_root, &path).await?;
    let record = decode_record(&path, text.as_bytes())?;
    let version = object.head().to_string();
    Ok(Some(Entry::of_file(uuid, &record, &version)))
}

/// The record and head version of the aggregate `aggregate_id` in the storage root
/// `backend`, or `None` when it has no object.
///
/// # Errors
/// [`ProfileError::Canonical`] for a record that cannot be read back or a storage failure.
pub async fn read_aggregate<B: StorageBackend>(
    backend: &B,
    aggregate_id: &str,
) -> Result<Option<(AggregateRecord, VersionNum)>, ProfileError> {
    let object_root = aggregate_object_root(aggregate_id)?;
    if !has_object(backend, &object_root).await? {
        return Ok(None);
    }
    let object = Object::open(backend, &object_root)
        .await
        .map_err(CanonicalError::from)?;
    read_aggregate_at(backend, &object, &object_root)
        .await
        .map(Some)
}

/// Discover the library's `library` aggregate record and head version in `backend`, or
/// `Ok(None)` when the storage root holds no `library` aggregate yet.
///
/// Any storage root that holds an OCFL object at `snapshot/` is refused as
/// [`ProfileError::LayoutUnsupported`] without reading or changing it (API-S-039
/// **No migration**).
///
/// # Errors
/// [`ProfileError::LayoutUnsupported`] for a root with an OCFL object at `snapshot/`;
/// [`ProfileError::LibraryAggregate`] when more than one `library` aggregate exists;
/// [`ProfileError::Canonical`] on decode or storage failure.
pub async fn discover_library_aggregate<B: StorageBackend>(
    backend: &B,
) -> Result<Option<(AggregateRecord, VersionNum)>, ProfileError> {
    if has_object(backend, SNAPSHOT_ROOT).await? {
        return Err(ProfileError::LayoutUnsupported);
    }
    let first_page = backend
        .list("", None, 1)
        .await
        .map_err(|e| CanonicalError::Unavailable(e.to_string()))?;
    if first_page.keys.is_empty() {
        return Ok(None);
    }
    let mut discovery = match StorageRoot::discover(backend).await {
        Ok(d) => d,
        Err(filesquid_ocfl::ReadError::Storage(
            filesquid_ocfl::storage::StorageError::NotFound { .. },
        )) => return Ok(None),
        Err(err) => return Err(CanonicalError::from(err).into()),
    };
    let mut found: Option<(AggregateRecord, VersionNum)> = None;
    let mut after: Option<String> = None;
    for _ in 0..MAX_DISCOVERY_PAGES {
        let page = discovery
            .next_page(after.as_deref())
            .await
            .map_err(CanonicalError::from)?;
        for object_root in &page.roots {
            if !under(object_root, AGGREGATES_ROOT) {
                continue;
            }
            let object = discovery
                .open_object(object_root)
                .await
                .map_err(CanonicalError::from)?;
            let (record, head) = read_aggregate_at(backend, &object, object_root).await?;
            if record.kind() == TYPE_LIBRARY {
                if found.is_some() {
                    return Err(ProfileError::LibraryAggregate("library_aggregate_repeated"));
                }
                found = Some((record, head));
            }
        }
        match page.next {
            Some(next) => after = Some(next),
            None => break,
        }
    }
    Ok(found)
}

/// Discover the UUID of the library held in `backend` from its `library` aggregate object,
/// or `Ok(None)` when the root holds no `library` aggregate yet.
///
/// # Errors
/// As [`discover_library_aggregate`].
pub async fn discover_library_id<B: StorageBackend>(
    backend: &B,
) -> Result<Option<String>, ProfileError> {
    Ok(discover_library_aggregate(backend)
        .await?
        .map(|(record, _)| record.identifier().to_string()))
}
