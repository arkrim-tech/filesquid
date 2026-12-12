//! Writing a library in the aggregate layout and keeping its snapshot derived (API-S-039;
//! [ADR 042](../../../../../../resources/architecture/042-aggregate-objects-and-parent-links.md)
//! Decisions 7, 8, 11, 12 and 13).
//!
//! A [`Profile`] is one library's storage as the host wires it. It is generic over the
//! host's storage backend, so the API does no storage I/O of its own; every method here
//! performs storage I/O through that backend and none takes a filesystem path.
//!
//! - **One version per changed object.** [`Profile::commit_item`] writes one version of one
//!   file's or aggregate's record, through the `metadata` module's `ocfl` store and codec,
//!   after the hierarchy rules passed. A move, a rename, a hide, a delete, a restore, a
//!   placement and a change of a virtual collection's members are all such a write, and none
//!   writes a version of a parent or a descendant.
//! - **Objects first, the snapshot last.** [`Profile::sync_snapshot`] then brings the
//!   snapshot up to date under the same operation ID. A snapshot version binds no PROV-O
//!   record: each change already has its record on the object it changed.
//! - **Resumable.** A host that stopped between the two leaves object versions the snapshot
//!   does not show yet. [`Profile::pending`] finds them by comparing each object's head
//!   version with the one its snapshot entity names, and [`Profile::resume`] writes the
//!   missing snapshot version under the operation ID the object versions carry.
//! - **Rebuildable.** [`Profile::rebuild_snapshot`] derives the snapshot from the file and
//!   aggregate objects alone. Where the stored snapshot differs, the objects win.
//! - **No migration.** [`Profile::check_layout`] refuses a storage root in the snapshot-only
//!   layout of a development build without reading it.
//!
//! Records are stored as owner-readable content, as a streamed original and its record are
//! ([`super::commit_staged_original`]): the encrypted profile's transform waits for its
//! cipher (API-S-026).

use super::aggregate::{
    aggregate_object_id, aggregate_object_root, aggregate_record_path, derived_snapshot_id,
    library_aggregate_id, object_uuid, AGGREGATES_ROOT,
};
use super::derived::{difference, is_entity_path};
use super::hierarchy::{Entry, EntryKind, LibraryIndex};
use super::layout::{file_object_id, file_object_root, SNAPSHOT_ROOT};
use super::objects::{read_aggregate, read_objects, HeadFacts, ObjectsRead};
use super::original::{companion_path, original_path_of};
use super::refusal::{Guard, ProfileError, SnapshotStamp};
use super::store::{
    commit_snapshot, commit_staged_snapshot, has_object, read_small, SnapshotDelta,
    MAX_ENTITY_BYTES, MAX_SNAPSHOT_ENTITIES,
};
use super::{CanonicalError, OwnerReadable};
use crate::journal::format_rfc3339_ms;
use filesquid_core::{FileId, LibraryId};
use filesquid_metadata::aggregate::{AggregateRecord, Creation, TYPE_LIBRARY};
use filesquid_metadata::file_record::FileRecord;
use filesquid_metadata::file_ref::FileRef;
use filesquid_metadata::store::ocfl::{CommitOptions, OcflStore, MAX_RECORD_BYTES};
use filesquid_metadata::store::StoreError;
use filesquid_ocfl::change::{ChangeError, ChangeModel, StagingArea, VersionMeta};
use filesquid_ocfl::inventory::User;
use filesquid_ocfl::read::{LogicalFile, Object, ReadError};
use filesquid_ocfl::storage::{StorageBackend, StorageKey, MAX_LIST_PAGE};
use filesquid_ocfl::write::{Clock, CommitReceipt, VersionReservations};
use filesquid_ocfl::VersionNum;
use std::collections::{BTreeMap, BTreeSet};

/// Most operations one [`Profile::resume`] writes a snapshot version for (AGENTS.md §22).
/// When more are pending, they are brought in together in one version that names none.
pub const MAX_RESUMED_OPERATIONS: usize = 64;

/// Most entity files one snapshot version stages one by one (AGENTS.md §22). The engine's
/// change model reads the head inventory and rewrites its staging index for every file
/// staged that way, so a larger change is staged as the whole derived state at once.
pub const MAX_STAGED_ENTITIES: usize = 256;

/// The message of a snapshot version that belongs to no single operation.
pub const SNAPSHOT_MESSAGE: &str = "Derive the collection snapshot";

/// The record of one file or aggregate, to be written as one version of its object.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ItemRecord {
    /// A file's record.
    File {
        /// The file's UUID.
        id: String,
        /// Its whole record.
        record: FileRecord,
    },
    /// An aggregate's whole record.
    Aggregate(AggregateRecord),
}

impl ItemRecord {
    /// The UUID of the object the record belongs to.
    pub fn id(&self) -> &str {
        match self {
            Self::File { id, .. } => id,
            Self::Aggregate(record) => record.identifier(),
        }
    }

    /// Whether the record is a file's, or an aggregate's and of which type.
    pub fn kind(&self) -> EntryKind {
        match self {
            Self::File { .. } => EntryKind::File,
            Self::Aggregate(record) => EntryKind::Aggregate(record.kind().to_string()),
        }
    }

    /// The parent the record names.
    pub fn parent_id(&self) -> Option<&str> {
        match self {
            Self::File { record, .. } => record.item().parent_id(),
            Self::Aggregate(record) => record.item().parent_id(),
        }
    }

    /// The index entry of this record at the object version `version`.
    pub fn entry(&self, version: &str) -> Entry {
        match self {
            Self::File { id, record } => Entry::of_file(id, record, version),
            Self::Aggregate(record) => Entry::of_aggregate(record, version),
        }
    }
}

/// The entity files at the head of a stored snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DerivedSnapshot {
    /// The snapshot version read.
    pub version: VersionNum,
    /// Each entity file: logical path to verified bytes.
    pub files: BTreeMap<String, Vec<u8>>,
}

/// Object versions the snapshot does not show yet, all written by one operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingOperation {
    /// The operation ID the object versions carry; `None` when they name none, or when an
    /// object the snapshot still shows is gone.
    pub operation_id: Option<String>,
    /// The UUIDs of the objects whose snapshot entity is behind, ordered.
    pub objects: Vec<String>,
}

/// What an entity file of the stored snapshot larger than its read bound reads as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TooLarge {
    /// The read is refused, with a fixed reason.
    Refused,
    /// The file is not read and stands for no bytes, which no derived entity equals: a
    /// rebuild replaces or removes it.
    Unread,
}

/// What a rebuild of the snapshot found and did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rebuild {
    /// The library as its objects record it.
    pub index: LibraryIndex,
    /// The snapshot version the rebuild wrote; `None` when the snapshot already agreed.
    pub receipt: Option<CommitReceipt>,
    /// Whether the stored snapshot and the objects disagreed.
    pub disagreed: bool,
}

/// One library's storage in the aggregate layout, as the host wires it. The reservations
/// MUST be shared by every writer of the storage root, and neither they nor the staging area
/// may live inside it.
pub struct Profile<'a, B, R, S, C> {
    /// The library's OCFL storage root.
    pub storage: &'a B,
    /// Version reservations shared by every writer of the storage root.
    pub reservations: &'a R,
    /// Where change sets are staged, outside the storage root.
    pub staging: &'a S,
    /// Key prefix of this profile's staging areas on `staging`.
    pub staging_prefix: String,
    /// The writer name recorded on reservations.
    pub holder: String,
    /// Clock for each version's `created` value.
    pub clock: C,
    /// The library this storage root holds.
    pub library_id: LibraryId,
}

/// The `metadata` store of one kind of object of a library.
type RecordStore<'a, B, R, S, C> = OcflStore<'a, B, R, S, C, fn(&str) -> String>;

/// An object root no store accepts: what an identifier outside the layout maps to.
const NO_ROOT: &str = "..";

/// The object root of the aggregate identified as `object_id`. Pure.
fn aggregate_root_of(object_id: &str) -> String {
    let root = object_uuid(object_id).and_then(|uuid| aggregate_object_root(uuid).ok());
    root.unwrap_or_else(|| NO_ROOT.to_string())
}

/// The object root of the file identified as `object_id`. Pure.
fn file_root_of(object_id: &str) -> String {
    let root = object_uuid(object_id)
        .and_then(|uuid| FileId::new(uuid).ok())
        .and_then(|id| file_object_root(&id).ok());
    root.unwrap_or_else(|| NO_ROOT.to_string())
}

/// A `metadata` store failure as a profile failure. The detail is a fixed code: a store
/// message can quote a stored value. Pure.
fn store_error(error: StoreError) -> ProfileError {
    match error {
        StoreError::Conflict { .. } => ProfileError::Record("conflict"),
        StoreError::Record(_) => ProfileError::Record("file_record_refused"),
        StoreError::Aggregate(_) => ProfileError::Record("aggregate_record_refused"),
        StoreError::Backend(source) => match source.downcast::<ChangeError>() {
            Ok(change) => CanonicalError::from(*change).into(),
            Err(_) => CanonicalError::Unavailable("storage unavailable".into()).into(),
        },
        _ => CanonicalError::InvalidIdentifier("not an object of this library".into()).into(),
    }
}

/// A file reference the `metadata` store refused, as a profile failure. Pure.
fn reference_refused<E>(_: E) -> ProfileError {
    CanonicalError::InvalidIdentifier("not a record reference".into()).into()
}

impl<'a, B, R, S, C> Profile<'a, B, R, S, C>
where
    B: StorageBackend,
    R: VersionReservations,
    S: StorageBackend,
    C: Clock + Clone,
{
    /// The library's identifier as text.
    fn library(&self) -> &str {
        library_aggregate_id(&self.library_id)
    }

    /// The `metadata` store over this library whose objects lie where `object_root` says.
    fn store(&self, object_root: fn(&str) -> String) -> RecordStore<'a, B, R, S, C> {
        OcflStore {
            storage: self.storage,
            reservations: self.reservations,
            staging: self.staging,
            staging_prefix: format!("{}/objects", self.staging_prefix.trim_end_matches('/')),
            holder: self.holder.clone(),
            clock: self.clock.clone(),
            object_root,
        }
    }

    /// Whether the storage root is in a layout this profile reads: a root without a snapshot
    /// object, or one with at least one aggregate object. The snapshot is not opened.
    async fn layout(&self) -> Result<(), ProfileError> {
        if !has_object(self.storage, SNAPSHOT_ROOT).await? {
            return Ok(());
        }
        let prefix = format!("{AGGREGATES_ROOT}/");
        let page = self
            .storage
            .list(&prefix, None, 1)
            .await
            .map_err(|e| CanonicalError::from(ReadError::Storage(e)))?;
        match page.keys.is_empty() {
            true => Err(ProfileError::LayoutUnsupported),
            false => Ok(()),
        }
    }

    /// Refuse a storage root in the snapshot-only layout: a snapshot object and no library
    /// aggregate (API-S-039 **No migration**). The root is left as it is and is not read,
    /// converted or repaired; the refusal is journaled once through `guard`.
    ///
    /// # Errors
    /// [`ProfileError::LayoutUnsupported`], answered as `conflict` with the code
    /// `library_layout_unsupported`; [`ProfileError::Canonical`] for a storage failure.
    pub async fn check_layout(&self, guard: &Guard<'_>) -> Result<(), ProfileError> {
        match self.layout().await {
            Err(ProfileError::LayoutUnsupported) => {
                Err(guard.refuse(ProfileError::LayoutUnsupported, &[self.library()]))
            }
            other => other,
        }
    }

    /// Create the library: its one `library` aggregate, titled `title` with the creation
    /// record `creation`, then the snapshot derived from it. Answers the new library's index.
    ///
    /// # Errors
    /// [`ProfileError::LayoutUnsupported`] for a snapshot-only root and
    /// [`ProfileError::LibraryExists`] when the root already holds its library aggregate,
    /// both journaled once and with nothing staged; [`ProfileError::Record`] for a title or
    /// creation record the codec refuses; a commit failure otherwise.
    pub async fn create_library(
        &self,
        title: &str,
        creation: Creation,
        options: &CommitOptions<'_>,
        guard: &Guard<'_>,
    ) -> Result<LibraryIndex, ProfileError> {
        self.check_layout(guard).await?;
        let library = self.library();
        if has_object(self.storage, &aggregate_object_root(library)?).await? {
            return Err(guard.refuse(ProfileError::LibraryExists, &[library]));
        }
        let record = AggregateRecord::library(library, title, creation)
            .map_err(|_| ProfileError::Record("aggregate_record_refused"))?;
        let receipt = self
            .commit_aggregate(&record, options)
            .await?
            .ok_or(ProfileError::LibraryExists)?;
        let mut index = LibraryIndex::new(library);
        let version = receipt.version.to_string();
        let changed = index.apply(Entry::of_aggregate(&record, &version));
        let stamp = guard.stamp(options.user.clone());
        self.sync_snapshot(&index, &changed, &stamp).await?;
        Ok(index)
    }

    /// Check `item` against the hierarchy rules, before anything is staged. A refusal is
    /// journaled once through `guard`. An item whose parent is the one the index already
    /// records is not checked against the parent rules again, so a change of state alone is
    /// never refused for its place.
    fn check_item(
        &self,
        index: &LibraryIndex,
        item: &ItemRecord,
        guard: &Guard<'_>,
    ) -> Result<(), ProfileError> {
        let (id, kind) = (item.id(), item.kind());
        let existing = index.get(id);
        let new_library = kind.is_type(TYPE_LIBRARY) && existing.is_none();
        let other_kind = existing.is_some_and(|entry| entry.kind != kind);
        if new_library || other_kind {
            return Err(guard.refuse(ProfileError::TypeReserved, &[id]));
        }
        if matches!(item, ItemRecord::File { .. }) && existing.is_none() {
            return Err(guard.refuse(ProfileError::Record("object_not_found"), &[id]));
        }
        let parent = item.parent_id();
        if existing.is_some_and(|entry| entry.parent_id.as_deref() == parent) {
            return Ok(());
        }
        guard.checked_parent(index, id, &kind, parent)
    }

    /// Write `item` as exactly one new version of its own object, with the caller's commit
    /// options (the version `user`, the operation message and the bound PROV-O record), after
    /// the hierarchy rules passed against `index`. No version of a parent or a descendant is
    /// written and no bytes are rewritten. `None` when the record is unchanged. A file's
    /// record is written to an existing file object only: an upload, an import or a copy
    /// creates the object ([`super::commit_file_original`]) after
    /// [`Guard::checked_parent`].
    ///
    /// # Errors
    /// [`ProfileError::LayoutUnsupported`] for a snapshot-only storage root,
    /// [`ProfileError::Parent`] and [`ProfileError::TypeReserved`], each journaled once with
    /// nothing staged; [`ProfileError::Record`] for a record the codec refuses or that
    /// another writer changed first; a commit failure otherwise.
    pub async fn commit_item(
        &self,
        index: &LibraryIndex,
        item: &ItemRecord,
        options: &CommitOptions<'_>,
        guard: &Guard<'_>,
    ) -> Result<Option<CommitReceipt>, ProfileError> {
        self.check_layout(guard).await?;
        self.check_item(index, item, guard)?;
        match item {
            ItemRecord::Aggregate(record) => self.commit_aggregate(record, options).await,
            ItemRecord::File { id, record } => self.commit_file(id, record, options).await,
        }
    }

    /// Commit the aggregate `record` as one version of its object, through the codec.
    async fn commit_aggregate(
        &self,
        record: &AggregateRecord,
        options: &CommitOptions<'_>,
    ) -> Result<Option<CommitReceipt>, ProfileError> {
        let id = record.identifier();
        let path = aggregate_record_path(id)?;
        let reference = FileRef::new(&aggregate_object_id(id), &path)
            .and_then(|reference| reference.with_record_path(&path))
            .map_err(reference_refused)?;
        let store = self.store(aggregate_root_of);
        store
            .commit_aggregate_record_with(&reference, record, options)
            .await
            .map_err(store_error)
    }

    /// Commit the file `record` as one version of the file object of `id`, through the codec.
    async fn commit_file(
        &self,
        id: &str,
        record: &FileRecord,
        options: &CommitOptions<'_>,
    ) -> Result<Option<CommitReceipt>, ProfileError> {
        let file_id = FileId::new(id).map_err(reference_refused)?;
        let original = original_path_of(&file_id, record)?;
        let companion = companion_path(&file_id)?;
        let reference = FileRef::new(&file_object_id(&file_id), &original)
            .and_then(|reference| reference.with_record_path(&companion))
            .map_err(reference_refused)?;
        let store = self.store(file_root_of);
        store
            .commit_file_record_with(&reference, record, options)
            .await
            .map_err(store_error)
    }

    /// Write `item` and bring the index and the snapshot up to date: the object version
    /// first ([`commit_item`](Self::commit_item)), then the snapshot version last, under the
    /// operation ID of `guard`. `None`, with nothing written, when the record is unchanged.
    ///
    /// # Errors
    /// As [`commit_item`](Self::commit_item) and [`sync_snapshot`](Self::sync_snapshot). When
    /// the snapshot fails after the object version was committed, the change is not lost:
    /// the operation is pending and [`resume`](Self::resume) finishes it.
    pub async fn write_item(
        &self,
        index: &mut LibraryIndex,
        item: &ItemRecord,
        options: &CommitOptions<'_>,
        guard: &Guard<'_>,
    ) -> Result<Option<CommitReceipt>, ProfileError> {
        let Some(receipt) = self.commit_item(index, item, options, guard).await? else {
            return Ok(None);
        };
        let changed = index.apply(item.entry(&receipt.version.to_string()));
        let stamp = guard.stamp(options.user.clone());
        self.sync_snapshot(index, &changed, &stamp).await?;
        Ok(Some(receipt))
    }

    /// The record and head version of the aggregate `aggregate_id`, or `None` when it has no
    /// object.
    ///
    /// # Errors
    /// As [`read_aggregate`].
    pub async fn read_aggregate(
        &self,
        aggregate_id: &str,
    ) -> Result<Option<(AggregateRecord, VersionNum)>, ProfileError> {
        read_aggregate(self.storage, aggregate_id).await
    }

    /// Every file and aggregate of the library, read from its objects alone.
    ///
    /// # Errors
    /// As [`read_objects`].
    pub async fn read_objects(&self) -> Result<ObjectsRead, ProfileError> {
        read_objects(self.storage, self.library()).await
    }

    /// The change model of the snapshot object, staging under this profile's prefix.
    fn snapshot_model(&self) -> Result<ChangeModel<'a, B, R, S>, ProfileError> {
        let prefix = format!("{}/snapshot", self.staging_prefix.trim_end_matches('/'));
        let area = StagingArea::new(self.staging, &prefix).map_err(CanonicalError::from)?;
        Ok(ChangeModel::new(
            self.storage,
            self.reservations,
            &self.holder,
            SNAPSHOT_ROOT,
            derived_snapshot_id(&self.library_id),
            area,
        ))
    }

    /// The version metadata of a snapshot version published for `stamp`, created now.
    fn snapshot_meta(&self, stamp: &SnapshotStamp<'_>) -> Result<VersionMeta, ProfileError> {
        let now = self
            .clock
            .now_millis()
            .and_then(|ms| i64::try_from(ms).ok());
        let created = now
            .map(format_rfc3339_ms)
            .ok_or_else(|| CanonicalError::Unavailable("clock".into()))?;
        let message = match stamp.operation_id {
            Some(id) => super::message::snapshot_message(id),
            None => SNAPSHOT_MESSAGE.to_string(),
        };
        let meta = VersionMeta::new(created).with_message(message);
        Ok(match &stamp.user {
            Some(user) => meta.with_user(user.clone()),
            None => meta,
        })
    }

    /// Commit `delta` as one snapshot version for `stamp`, with no bound PROV-O record;
    /// `None` when it changes nothing.
    async fn commit_delta(
        &self,
        delta: &SnapshotDelta,
        stamp: &SnapshotStamp<'_>,
    ) -> Result<Option<CommitReceipt>, ProfileError> {
        let model = self.snapshot_model()?;
        let meta = self.snapshot_meta(stamp)?;
        Ok(commit_snapshot(&model, &OwnerReadable, delta, meta).await?)
    }

    /// Bring the snapshot up to date with the objects `changed` names, as `index` now records
    /// them, in one snapshot version for `stamp`: the last step of a command, after its
    /// object versions and under their operation ID. `None` when the snapshot already shows
    /// them. A change of more than [`MAX_STAGED_ENTITIES`] objects is committed as the whole
    /// state `index` derives, so `index` MUST hold every object of the library.
    ///
    /// # Errors
    /// [`ProfileError::Canonical`] when an entity cannot be encoded or the commit fails;
    /// nothing is published.
    pub async fn sync_snapshot(
        &self,
        index: &LibraryIndex,
        changed: &BTreeSet<String>,
        stamp: &SnapshotStamp<'_>,
    ) -> Result<Option<CommitReceipt>, ProfileError> {
        if changed.len() > MAX_STAGED_ENTITIES {
            return self.commit_state(&index.snapshot_files()?, stamp).await;
        }
        let delta = index.delta_for(changed)?;
        self.commit_delta(&delta, stamp).await
    }

    /// The staging prefix of the whole snapshot state a large change is staged from.
    fn tree_prefix(&self) -> String {
        format!(
            "{}/snapshot-tree",
            self.staging_prefix.trim_end_matches('/')
        )
    }

    /// Delete every key the staging backend holds under the snapshot tree prefix: what an
    /// earlier, interrupted commit left, or what this one staged. Bounded by
    /// [`MAX_SNAPSHOT_ENTITIES`] keys.
    async fn clear_tree(&self) -> Result<(), ProfileError> {
        let storage = |e| CanonicalError::from(ReadError::Storage(e));
        let prefix = format!("{}/", self.tree_prefix());
        for _ in 0..=MAX_SNAPSHOT_ENTITIES / MAX_LIST_PAGE {
            let page = self.staging.list(&prefix, None, MAX_LIST_PAGE).await;
            let page = page.map_err(storage)?;
            if page.keys.is_empty() {
                return Ok(());
            }
            for key in &page.keys {
                self.staging.delete(key).await.map_err(storage)?;
            }
        }
        Err(CanonicalError::Failed("snapshot tree holds too many keys".into()).into())
    }

    /// The files at the head of the snapshot object that are no entity file, each verified:
    /// what a commit of the whole derived state carries over unchanged.
    async fn kept_files(&self) -> Result<BTreeMap<String, Vec<u8>>, ProfileError> {
        let mut kept = BTreeMap::new();
        if !has_object(self.storage, SNAPSHOT_ROOT).await? {
            return Ok(kept);
        }
        let object = Object::open(self.storage, SNAPSHOT_ROOT)
            .await
            .map_err(CanonicalError::from)?;
        let state = object.state(object.head()).map_err(CanonicalError::from)?;
        for file in state.files().filter(|file| !is_entity_path(&file.path)) {
            let bytes = read_small(&object, self.storage, file, MAX_RECORD_BYTES).await?;
            kept.insert(file.path.clone(), bytes);
        }
        Ok(kept)
    }

    /// Commit `wanted`, every entity file the objects derive, as the whole derived state of
    /// the snapshot in one version for `stamp`, with no bound PROV-O record; `None` when the
    /// snapshot already holds it. The files are written to the staging backend and staged
    /// together, so the cost grows with the number of files and not with its square, as
    /// staging them one by one does. A file of the snapshot object that is no entity file is
    /// carried over unchanged.
    async fn commit_state(
        &self,
        wanted: &BTreeMap<String, Vec<u8>>,
        stamp: &SnapshotStamp<'_>,
    ) -> Result<Option<CommitReceipt>, ProfileError> {
        let storage = |e| CanonicalError::from(ReadError::Storage(e));
        let kept = self.kept_files().await?;
        let model = self.snapshot_model()?;
        model.reset().await.map_err(CanonicalError::from)?;
        self.clear_tree().await?;
        let tree = self.tree_prefix();
        for (path, bytes) in wanted.iter().chain(&kept) {
            let key = StorageKey::new(&format!("{tree}/{path}")).map_err(storage)?;
            self.staging.put(&key, bytes).await.map_err(storage)?;
        }
        let staged = model.stage_tree(self.staging, &tree).await;
        staged.map_err(CanonicalError::from)?;
        let meta = self.snapshot_meta(stamp)?;
        let receipt = commit_staged_snapshot(&model, meta).await?;
        self.clear_tree().await?;
        Ok(receipt)
    }

    /// The entity files at the head of the stored snapshot, each verified against its
    /// digest, or `None` when the root holds no snapshot object. The files are not decoded.
    ///
    /// # Errors
    /// [`ProfileError::Canonical`] for more than [`MAX_SNAPSHOT_ENTITIES`] entity files, one
    /// larger than [`MAX_ENTITY_BYTES`] or that does not match its digest, or a storage
    /// failure.
    pub async fn read_derived(&self) -> Result<Option<DerivedSnapshot>, ProfileError> {
        self.stored_entities(TooLarge::Refused).await
    }

    /// [`read_derived`](Self::read_derived), with `too_large` saying what an entity file over
    /// [`MAX_ENTITY_BYTES`] reads as.
    async fn stored_entities(
        &self,
        too_large: TooLarge,
    ) -> Result<Option<DerivedSnapshot>, ProfileError> {
        if !has_object(self.storage, SNAPSHOT_ROOT).await? {
            return Ok(None);
        }
        let object = Object::open(self.storage, SNAPSHOT_ROOT)
            .await
            .map_err(CanonicalError::from)?;
        let version = object.head().clone();
        let state = object.state(&version).map_err(CanonicalError::from)?;
        let entities = || state.files().filter(|file| is_entity_path(&file.path));
        if entities().count() > MAX_SNAPSHOT_ENTITIES {
            let reason = "snapshot holds too many entities";
            return Err(CanonicalError::Failed(reason.into()).into());
        }
        let mut files = BTreeMap::new();
        for file in entities() {
            let unread = too_large == TooLarge::Unread && self.over_bound(&object, file).await?;
            let bytes = match unread {
                true => Vec::new(),
                false => read_small(&object, self.storage, file, MAX_ENTITY_BYTES).await?,
            };
            files.insert(file.path.clone(), bytes);
        }
        Ok(Some(DerivedSnapshot { version, files }))
    }

    /// Whether the stored content of `file` of `object` is larger than [`MAX_ENTITY_BYTES`].
    /// Reads the content's size, never its bytes.
    async fn over_bound(
        &self,
        object: &Object<'_, B>,
        file: &LogicalFile,
    ) -> Result<bool, ProfileError> {
        let key = object.content_key(file).map_err(CanonicalError::from)?;
        let meta = self.storage.head(&key).await;
        let meta = meta.map_err(|e| CanonicalError::from(ReadError::Storage(e)))?;
        Ok(meta.size > MAX_ENTITY_BYTES)
    }

    /// The operations whose object versions the snapshot does not show yet, oldest first:
    /// what a host that stopped between an object version and the snapshot left behind.
    /// Reads every object's head.
    ///
    /// # Errors
    /// [`ProfileError::LayoutUnsupported`] for a snapshot-only root; as
    /// [`read_objects`](Self::read_objects) and [`read_derived`](Self::read_derived); a
    /// stored snapshot that cannot be decoded, which a rebuild replaces.
    pub async fn pending(&self) -> Result<Vec<PendingOperation>, ProfileError> {
        self.layout().await?;
        let objects = self.read_objects().await?;
        let shown = self.shown().await?;
        Ok(pending_operations(&objects, &shown))
    }

    /// The index the stored snapshot stands for; empty when there is no snapshot.
    async fn shown(&self) -> Result<LibraryIndex, ProfileError> {
        let stored = self.read_derived().await?;
        let files = stored.map(|snapshot| snapshot.files).unwrap_or_default();
        Ok(LibraryIndex::from_snapshot(self.library(), &files)?)
    }

    /// Finish every pending operation: one snapshot version each, under the operation ID its
    /// object versions carry, published by `user`. Answers the versions written; none when
    /// the snapshot is current, so a second resume does nothing. More than
    /// [`MAX_RESUMED_OPERATIONS`] pending operations are brought in together in one version.
    ///
    /// # Errors
    /// As [`pending`](Self::pending) and [`sync_snapshot`](Self::sync_snapshot).
    pub async fn resume(&self, user: Option<User>) -> Result<Vec<CommitReceipt>, ProfileError> {
        self.layout().await?;
        let objects = self.read_objects().await?;
        let mut shown = self.shown().await?;
        let pending = bounded(pending_operations(&objects, &shown));
        let mut receipts = Vec::new();
        for operation in &pending {
            let changed = catch_up(&mut shown, &objects.index, &operation.objects);
            let stamp = SnapshotStamp {
                operation_id: operation.operation_id.as_deref(),
                user: user.clone(),
            };
            receipts.extend(self.sync_snapshot(&shown, &changed, &stamp).await?);
        }
        Ok(receipts)
    }

    /// Rebuild the snapshot from the file and aggregate objects alone. Where the stored
    /// snapshot differs from what the objects derive (an entity that is missing, altered,
    /// larger than its read bound or of no object, or no snapshot at all), the objects win:
    /// one snapshot version brings it back, and the rebuild is journaled once through
    /// `guard`. A snapshot that already agrees is left as it is and nothing is journaled. An
    /// entity over the read bound is replaced without being read.
    ///
    /// # Errors
    /// [`ProfileError::LayoutUnsupported`] for a snapshot-only root, journaled once; as
    /// [`read_objects`](Self::read_objects), [`read_derived`](Self::read_derived) and the
    /// snapshot commit otherwise.
    pub async fn rebuild_snapshot(&self, guard: &Guard<'_>) -> Result<Rebuild, ProfileError> {
        self.check_layout(guard).await?;
        let index = self.read_objects().await?.index;
        let wanted = index.snapshot_files()?;
        let stored = self.stored_entities(TooLarge::Unread).await?;
        let stored = stored.map(|snapshot| snapshot.files).unwrap_or_default();
        let delta = difference(&wanted, &stored);
        if delta.is_empty() {
            return Ok(Rebuild {
                index,
                receipt: None,
                disagreed: false,
            });
        }
        let stamp = guard.stamp(None);
        let receipt = match delta.puts.len() + delta.removes.len() > MAX_STAGED_ENTITIES {
            true => self.commit_state(&wanted, &stamp).await?,
            false => self.commit_delta(&delta, &stamp).await?,
        };
        guard.record_rebuild(self.library());
        Ok(Rebuild {
            index,
            receipt,
            disagreed: true,
        })
    }
}

/// The operations whose objects `shown` (the stored snapshot) is behind on: an object whose
/// head version is not the one its entity names, an object with no entity, and an entity
/// whose object is gone. Grouped by the operation ID of the head version and ordered by the
/// earliest such version, then by operation ID. Pure.
fn pending_operations(objects: &ObjectsRead, shown: &LibraryIndex) -> Vec<PendingOperation> {
    let behind = |entry: &&Entry| shown.get(&entry.id).map(|e| &e.version) != Some(&entry.version);
    let mut groups: BTreeMap<Option<String>, (String, Vec<String>)> = BTreeMap::new();
    for entry in objects.index.entries().filter(behind) {
        let facts = objects.heads.get(&entry.id);
        let key = facts.and_then(|facts: &HeadFacts| facts.operation_id.clone());
        let created = facts.map(|facts| facts.created.clone()).unwrap_or_default();
        let group = groups
            .entry(key)
            .or_insert_with(|| (created.clone(), Vec::new()));
        group.0 = created.min(group.0.clone());
        group.1.push(entry.id.clone());
    }
    let gone = shown
        .entries()
        .filter(|e| objects.index.get(&e.id).is_none());
    let gone: Vec<String> = gone.map(|entry| entry.id.clone()).collect();
    if !gone.is_empty() {
        groups.entry(None).or_default().1.extend(gone);
    }
    let mut ordered: Vec<(String, PendingOperation)> = groups
        .into_iter()
        .map(|(operation_id, (created, objects))| {
            (
                created,
                PendingOperation {
                    operation_id,
                    objects,
                },
            )
        })
        .collect();
    ordered.sort_by(|a, b| (&a.0, &a.1.operation_id).cmp(&(&b.0, &b.1.operation_id)));
    ordered
        .into_iter()
        .map(|(_, operation)| operation)
        .collect()
}

/// `pending` itself when it holds at most [`MAX_RESUMED_OPERATIONS`] operations, else all of
/// its objects as one operation that names no operation ID. Pure.
fn bounded(pending: Vec<PendingOperation>) -> Vec<PendingOperation> {
    if pending.len() <= MAX_RESUMED_OPERATIONS {
        return pending;
    }
    let objects = pending.into_iter().flat_map(|operation| operation.objects);
    vec![PendingOperation {
        operation_id: None,
        objects: objects.collect(),
    }]
}

/// Bring `shown` up to the objects `ids` name as `objects` records them (taking out those it
/// no longer holds) and answer the identifiers whose snapshot entity changed. Pure.
fn catch_up(shown: &mut LibraryIndex, objects: &LibraryIndex, ids: &[String]) -> BTreeSet<String> {
    let mut changed = BTreeSet::new();
    for id in ids {
        match objects.get(id) {
            Some(entry) => changed.extend(shown.apply(entry.clone())),
            None => changed.extend(shown.remove(id)),
        }
    }
    changed
}
