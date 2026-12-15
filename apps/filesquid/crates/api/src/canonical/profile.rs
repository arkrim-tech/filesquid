//! Writing a library in the aggregate layout and keeping its snapshot derived (API-S-039;
//! [ADR 042](../../../../../../resources/architecture/042-aggregate-objects-and-parent-links.md)
//! Decisions 7, 8, 11 as amended 2026-12-12, 12 and 13).
//!
//! A [`Profile`] is one library's storage as the host wires it. It is generic over the
//! host's storage backend, so the API does no storage I/O of its own; every method here
//! performs storage I/O through that backend and none takes a filesystem path.
//!
//! - **One version per changed object.** [`Profile::commit_item`] writes one version of one
//!   file's or aggregate's record, through the `metadata` module's `ocfl` store and codec,
//!   after the hierarchy rules and entity limit passed. A move, a rename, a hide, a delete,
//!   a restore, a placement and a change of a virtual collection's members are all such a
//!   write, and none writes a version of a parent or a descendant.
//! - **Objects first, current-state snapshot last.** [`Profile::sync_snapshot`] then brings
//!   the derived snapshot under `extensions/filesquid-snapshot/` up to date using conditional
//!   stored-file writes, rewriting only changed shards. It is not an OCFL object and has no
//!   versions, receipts or PROV-O records.
//! - **Resumable.** A host that stopped between the object versions and the shard writes (or
//!   part-way through a multi-shard update) leaves pending work. [`Profile::pending`] finds
//!   it and [`Profile::resume`] finishes writing the remaining shards and marks the manifest
//!   `complete`.
//! - **Rebuildable.** [`Profile::rebuild_snapshot`] discovers object roots in bounded pages
//!   (OCFL-S-004) and rebuilds the snapshot from the file and aggregate objects alone. Where
//!   the stored snapshot differs, the objects win.
//! - **No migration.** [`Profile::check_layout`] refuses any storage root holding an OCFL
//!   object at `snapshot/` without reading or changing it.
//!
//! Records are stored as owner-readable content, as a streamed original and its record are
//! ([`super::commit_staged_original`]): the encrypted profile's transform waits for its
//! cipher (API-S-026).

use super::aggregate::{
    aggregate_object_id, aggregate_object_root, aggregate_record_path, library_aggregate_id,
    object_uuid,
};
use super::derived::{
    parse_shard_prefix, shard_key_for_prefix, shard_prefix, DerivedEntity, SnapshotBounds,
    SnapshotManifest, SnapshotState,
};
use super::hierarchy::{Entry, EntryKind, LibraryIndex};
use super::layout::{file_object_id, file_object_root, SNAPSHOT_ROOT};
use super::objects::{read_aggregate, read_objects_with_limit, HeadFacts, ObjectsRead};
use super::original::{companion_path, original_path_of};
use super::refusal::{Guard, ProfileError};
use super::snapshot_store::{
    cas_try_write_manifest, cas_update_shard, cas_write_manifest, cas_write_rebuilt_shard,
    delete_if_present, ensure_description_file, ensure_manifest_etag, list_shard_keys,
    mark_manifest_stale, parse_key, put_manifest_if_match, read_complete_snapshot,
    read_manifest_status, read_readable_entities, snapshot_matches, ManifestRead,
    ShardWriteOutcome,
};
use super::store::has_object;
use super::CanonicalError;
use filesquid_core::{FileId, LibraryId};
use filesquid_metadata::aggregate::{AggregateRecord, Creation, TYPE_LIBRARY};
use filesquid_metadata::file_record::FileRecord;
use filesquid_metadata::file_ref::FileRef;
use filesquid_metadata::store::ocfl::{CommitOptions, OcflStore};
use filesquid_metadata::store::StoreError;
use filesquid_ocfl::change::ChangeError;
use filesquid_ocfl::storage::StorageBackend;
use filesquid_ocfl::write::{Clock, CommitReceipt, VersionReservations};
use filesquid_ocfl::VersionNum;
use std::collections::{BTreeMap, BTreeSet};

/// Most operations one [`Profile::resume`] brings in individually (`AGENTS.md` §22).
/// When more are pending, they are brought in together as one update that names none.
pub const MAX_RESUMED_OPERATIONS: usize = 64;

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

/// The complete derived snapshot read from `extensions/filesquid-snapshot/`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DerivedSnapshot {
    /// The snapshot manifest (`snapshot.json`).
    pub manifest: SnapshotManifest,
    /// Every decoded entity in the snapshot, keyed by its UUID.
    pub entities: BTreeMap<String, DerivedEntity>,
}

/// Outcome of bringing the derived snapshot up to date for one command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SnapshotSync {
    /// Number of shard files written (0 when every changed shard already matched or the
    /// snapshot is stale).
    pub shards_written: usize,
    /// Whether a shard exceeded its size bound and the manifest was marked `stale`.
    pub stale: bool,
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

/// What a rebuild of the snapshot found and did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rebuild {
    /// The library as its objects record it.
    pub index: LibraryIndex,
    /// Number of shard files written by the rebuild.
    pub shards_written: usize,
    /// Whether the stored snapshot and the objects disagreed.
    pub disagreed: bool,
    /// Whether a shard exceeded its bound and the manifest was marked `stale`.
    pub stale: bool,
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
    /// Named bounds enforced on derived snapshot reads and writes (default: SRS constants).
    pub bounds: SnapshotBounds,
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

    /// Whether the storage root is in a layout this profile reads: any storage root holding
    /// an OCFL object at `snapshot/` (with or without a library aggregate) is refused.
    async fn layout(&self) -> Result<(), ProfileError> {
        if has_object(self.storage, SNAPSHOT_ROOT).await? {
            return Err(ProfileError::LayoutUnsupported);
        }
        Ok(())
    }

    /// Refuse any storage root holding an OCFL object at `snapshot/` (API-S-039
    /// **No migration**). The root is left as it is and is not read, converted or repaired;
    /// the refusal is journaled once through `guard`.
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
    /// record `creation`, then the current-state snapshot derived from it. Answers the new
    /// library's index.
    ///
    /// # Errors
    /// [`ProfileError::LayoutUnsupported`] for a root with an OCFL object at `snapshot/` and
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
        self.sync_snapshot(&index, &changed, guard).await?;
        Ok(index)
    }

    /// Check `item` against the entity limit and hierarchy rules, before anything is staged.
    /// A refusal is journaled once through `guard`. An item whose parent is the one the index
    /// already records is not checked against the parent rules again, so a change of state
    /// alone is never refused for its place.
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
        if existing.is_none() && index.len() >= self.bounds.effective().max_entities {
            return Err(guard.refuse(ProfileError::EntityLimit, &[id]));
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
        self.sync_snapshot(index, &changed, guard).await?;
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

    /// Permanently delete a deleted non-library aggregate `aggregate_id` from storage,
    /// remove it from `index`, and update the derived snapshot (API-S-039 **Aggregates do
    /// not expire**). Refused as [`ProfileError::AggregateNotEmpty`] while any unexpired,
    /// non-permanently-deleted file or aggregate names `aggregate_id` as its parent.
    ///
    /// # Errors
    /// [`ProfileError::LayoutUnsupported`], [`ProfileError::TypeReserved`] for the library
    /// aggregate, [`ProfileError::Record`] when absent or not deleted,
    /// [`ProfileError::AggregateNotEmpty`] when live children exist, or storage failure.
    pub async fn delete_aggregate_permanently(
        &self,
        index: &mut LibraryIndex,
        aggregate_id: &str,
        guard: &Guard<'_>,
    ) -> Result<(), ProfileError> {
        self.check_layout(guard).await?;
        let Some(entry) = index.get(aggregate_id) else {
            return Err(guard.refuse(ProfileError::Record("object_not_found"), &[aggregate_id]));
        };
        if !matches!(entry.kind, EntryKind::Aggregate(_)) || entry.kind.is_type(TYPE_LIBRARY) {
            return Err(guard.refuse(ProfileError::TypeReserved, &[aggregate_id]));
        }
        if index.effective_deleted(aggregate_id).is_none() {
            return Err(guard.refuse(ProfileError::Record("not_deleted"), &[aggregate_id]));
        }
        if index.has_live_children(aggregate_id) {
            return Err(guard.refuse(ProfileError::AggregateNotEmpty, &[aggregate_id]));
        }
        let root = aggregate_object_root(aggregate_id)?;
        remove_object_keys(self.storage, &root).await?;
        let changed = index.remove(aggregate_id);
        self.sync_snapshot(index, &changed, guard).await?;
        Ok(())
    }

    /// Every file and aggregate of the library, read from its objects alone in bounded pages.
    ///
    /// # Errors
    /// As [`read_objects_with_limit`].
    pub async fn read_objects(&self) -> Result<ObjectsRead, ProfileError> {
        read_objects_with_limit(
            self.storage,
            self.library(),
            self.bounds.effective().max_entities,
        )
        .await
    }

    /// Bring the derived snapshot under `extensions/filesquid-snapshot/` up to date with
    /// the objects `changed` names, as `index` now records them: the last step of a command,
    /// after its object versions and under their operation ID.
    ///
    /// Rewrites only the shards whose content changed, using conditional writes with up to
    /// `bounds.max_cas_attempts` rebase retries. An update of more than one shard sets the
    /// manifest to `updating` with the operation ID first and to `complete` after every shard
    /// is written; a single-shard update needs no `updating` mark. A shard that would exceed
    /// its bound is not written and refuses nothing: the manifest is marked `stale`,
    /// journaled once.
    ///
    /// # Errors
    /// [`ProfileError::Canonical`] on conflict after the last CAS attempt, invalid ID, or
    /// storage failure.
    pub async fn sync_snapshot(
        &self,
        index: &LibraryIndex,
        changed: &BTreeSet<String>,
        guard: &Guard<'_>,
    ) -> Result<SnapshotSync, ProfileError> {
        if changed.is_empty() {
            return Ok(SnapshotSync {
                shards_written: 0,
                stale: false,
            });
        }
        ensure_description_file(self.storage, self.bounds).await?;
        let op_id = guard.attempt.operation_id;
        let Some(plan) = self.check_sync_manifest(op_id).await? else {
            return Ok(SnapshotSync {
                shards_written: 0,
                stale: true,
            });
        };
        let grouped = group_by_shard(changed)?;
        let multi = grouped.len() > 1;
        if multi {
            self.mark_updating(op_id).await?;
        }
        let batch = self.write_shard_batch(index, &grouped, guard).await?;
        if batch.stale {
            return Ok(SnapshotSync {
                shards_written: batch.written,
                stale: true,
            });
        }
        if batch.corrupt {
            let rebuilt = self.rebuild_snapshot(guard).await?;
            return Ok(SnapshotSync {
                shards_written: rebuilt.shards_written,
                stale: rebuilt.stale,
            });
        }
        if batch.written > 0 || multi || plan.was_absent_or_invalid || plan.was_updating {
            self.mark_complete(
                index,
                op_id,
                batch.entity_delta,
                batch.shard_delta,
                plan.was_updating,
            )
            .await?;
        }
        Ok(SnapshotSync {
            shards_written: batch.written,
            stale: false,
        })
    }

    /// Inspect the stored manifest before syncing `op_id`. Returns `Ok(None)` when already
    /// `stale`, `Err(Conflict)` when busy under another operation or `rebuilding`.
    async fn check_sync_manifest(&self, op_id: &str) -> Result<Option<SyncPlan>, ProfileError> {
        let status = read_manifest_status(self.storage, self.library(), self.bounds).await?;
        match status {
            ManifestRead::Absent | ManifestRead::Invalid => Ok(Some(SyncPlan {
                was_absent_or_invalid: true,
                was_updating: false,
            })),
            ManifestRead::Valid(m, _) => match m.state {
                SnapshotState::Stale => Ok(None),
                SnapshotState::Rebuilding => Err(CanonicalError::Conflict.into()),
                SnapshotState::Updating if m.operation_id.as_deref() != Some(op_id) => {
                    Err(CanonicalError::Conflict.into())
                }
                SnapshotState::Updating => Ok(Some(SyncPlan {
                    was_absent_or_invalid: false,
                    was_updating: true,
                })),
                SnapshotState::Complete => Ok(Some(SyncPlan {
                    was_absent_or_invalid: false,
                    was_updating: false,
                })),
            },
        }
    }

    /// Conditionally mark the manifest `updating` with `operation_id`, refusing if another
    /// operation owns `updating`, or if the manifest is `rebuilding` or `stale`.
    async fn mark_updating(&self, operation_id: &str) -> Result<(), ProfileError> {
        let lib = self.library();
        let op = operation_id.to_string();
        let _ = cas_try_write_manifest(self.storage, lib, self.bounds, |cur| {
            if manifest_busy_for(cur, operation_id) {
                return None;
            }
            let (entities, shards) = cur.map_or((0, 0), |m| (m.entities, m.shards));
            Some(SnapshotManifest::new(
                lib,
                entities,
                shards,
                SnapshotState::Updating,
                Some(op.clone()),
            ))
        })
        .await?;
        Ok(())
    }

    /// Conditionally write the `complete` manifest after shard updates finish, refusing if
    /// another operation owns `updating`, or if the manifest is `rebuilding` or `stale`.
    async fn mark_complete(
        &self,
        index: &LibraryIndex,
        operation_id: &str,
        entity_delta: isize,
        shard_delta: isize,
        exact_counts: bool,
    ) -> Result<(), ProfileError> {
        let lib = self.library();
        let exact_entities = index.len();
        let exact_shards = distinct_shard_count(index)?;
        let _ = cas_try_write_manifest(self.storage, lib, self.bounds, |cur| {
            if manifest_busy_for(cur, operation_id) {
                return None;
            }
            let (entities, shards) = match (cur, exact_counts) {
                (Some(m), false) => (
                    m.entities.saturating_add_signed(entity_delta),
                    m.shards.saturating_add_signed(shard_delta),
                ),
                _ => (exact_entities, exact_shards),
            };
            Some(SnapshotManifest::new(
                lib,
                entities,
                shards,
                SnapshotState::Complete,
                None,
            ))
        })
        .await?;
        Ok(())
    }

    /// Conditionally update every shard in `grouped`, stopping early on overflow or corruption.
    async fn write_shard_batch(
        &self,
        index: &LibraryIndex,
        grouped: &BTreeMap<String, Vec<String>>,
        guard: &Guard<'_>,
    ) -> Result<ShardBatch, ProfileError> {
        let mut batch = ShardBatch::default();
        for (prefix, ids) in grouped {
            match cas_update_shard(
                self.storage,
                self.library(),
                prefix,
                ids,
                index,
                self.bounds,
            )
            .await?
            {
                ShardWriteOutcome::Applied {
                    written,
                    entity_delta,
                    shard_delta,
                } => {
                    batch.written += usize::from(written);
                    batch.entity_delta += entity_delta;
                    batch.shard_delta += shard_delta;
                }
                ShardWriteOutcome::Overflow => {
                    mark_manifest_stale(self.storage, self.library(), self.bounds).await?;
                    guard.record_stale(self.library());
                    batch.stale = true;
                    return Ok(batch);
                }
                ShardWriteOutcome::Corrupt => {
                    batch.corrupt = true;
                    return Ok(batch);
                }
            }
        }
        Ok(batch)
    }

    /// Read the complete derived snapshot, or `Ok(None)` when absent, not `complete` (an
    /// `updating` snapshot that is not being resumed included), unreadable, oversized, of
    /// another library, or of another schema.
    ///
    /// # Errors
    /// [`ProfileError::Canonical`] on storage failure.
    pub async fn read_derived(&self) -> Result<Option<DerivedSnapshot>, ProfileError> {
        let Some((manifest, entities)) =
            read_complete_snapshot(self.storage, self.library(), self.bounds).await?
        else {
            return Ok(None);
        };
        Ok(Some(DerivedSnapshot { manifest, entities }))
    }

    /// Read the manifest status and (when the manifest is not invalid) the readable shard
    /// entities into a `LibraryIndex` with virtual-collection member lists populated from
    /// `objects` so `resume` re-derives `member_count` accurately.
    async fn read_shown_state(
        &self,
        objects: &ObjectsRead,
    ) -> Result<(ManifestRead, BTreeMap<String, DerivedEntity>, LibraryIndex), ProfileError> {
        let status = read_manifest_status(self.storage, self.library(), self.bounds).await?;
        let entities = match &status {
            ManifestRead::Invalid => BTreeMap::new(),
            ManifestRead::Absent | ManifestRead::Valid(_, _) => {
                read_readable_entities(self.storage, self.library(), self.bounds).await?
            }
        };
        let mut shown = LibraryIndex::new(self.library());
        for entity in entities.values() {
            let mut entry = entity.entry();
            if let Some(obj) = objects.index.get(&entry.id) {
                entry.members = obj.members.clone();
            }
            shown.apply(entry);
        }
        Ok((status, entities, shown))
    }

    /// The operations whose object versions the snapshot does not show yet, oldest first:
    /// what a host that stopped between an object version and the snapshot (or part-way
    /// through a multi-shard update, or before updating manifest counts) left behind.
    ///
    /// # Errors
    /// [`ProfileError::LayoutUnsupported`] for a root with an OCFL object at `snapshot/`;
    /// as [`read_objects`](Self::read_objects) otherwise.
    pub async fn pending(&self) -> Result<Vec<PendingOperation>, ProfileError> {
        self.layout().await?;
        let objects = self.read_objects().await?;
        let (status, entities, shown) = self.read_shown_state(&objects).await?;
        let mut ops = pending_operations(&objects, &entities, &shown);
        append_manifest_repair(&mut ops, &status, &shown)?;
        Ok(ops)
    }

    /// Finish every pending operation under the operation ID its object versions carry.
    /// Answers the operations resumed; empty when the snapshot is current, so a second
    /// resume changes nothing. More than [`MAX_RESUMED_OPERATIONS`] pending operations are
    /// brought in together as one update.
    ///
    /// # Errors
    /// As [`pending`](Self::pending) and [`sync_snapshot`](Self::sync_snapshot).
    pub async fn resume(&self, guard: &Guard<'_>) -> Result<Vec<PendingOperation>, ProfileError> {
        self.layout().await?;
        let objects = self.read_objects().await?;
        let (status, entities, mut shown) = self.read_shown_state(&objects).await?;
        let mut ops = bounded(pending_operations(&objects, &entities, &shown));
        append_manifest_repair(&mut ops, &status, &shown)?;
        for operation in &ops {
            let changed = catch_up(&mut shown, &objects.index, &operation.objects);
            let op_guard = guard_with_op(guard, operation.operation_id.as_deref());
            if changed.is_empty() {
                self.mark_complete(&shown, op_guard.attempt.operation_id, 0, 0, true)
                    .await?;
            } else {
                let sync = self.sync_snapshot(&shown, &changed, &op_guard).await?;
                if sync.stale {
                    break;
                }
                self.mark_complete(&shown, op_guard.attempt.operation_id, 0, 0, true)
                    .await?;
            }
        }
        Ok(ops)
    }

    /// Rebuild the derived snapshot from the file and aggregate objects alone using bounded
    /// paged discovery (OCFL-S-004). Where the stored snapshot differs (missing, not
    /// `complete`, altered, oversized, wrong library/schema, or extra shards), the objects
    /// win: sets the manifest to `rebuilding`, writes every changed shard, removes empty
    /// shards, sets the manifest to `complete` last, and journals the rebuild once through
    /// `guard`. Nothing inside any OCFL object is deleted or rewritten.
    ///
    /// # Errors
    /// [`ProfileError::LayoutUnsupported`] for a root with an OCFL object at `snapshot/`,
    /// journaled once; as [`read_objects`](Self::read_objects) or storage failures otherwise.
    pub async fn rebuild_snapshot(&self, guard: &Guard<'_>) -> Result<Rebuild, ProfileError> {
        self.check_layout(guard).await?;
        let index = self.read_objects().await?.index;
        let wanted = match index.snapshot_shards(self.bounds)? {
            Ok(shards) => shards,
            Err(_) => {
                ensure_description_file(self.storage, self.bounds).await?;
                mark_manifest_stale(self.storage, self.library(), self.bounds).await?;
                guard.record_stale(self.library());
                return Ok(Rebuild {
                    index,
                    shards_written: 0,
                    disagreed: true,
                    stale: true,
                });
            }
        };
        if snapshot_matches(
            self.storage,
            self.library(),
            index.len(),
            &wanted,
            self.bounds,
        )
        .await?
        {
            return Ok(Rebuild {
                index,
                shards_written: 0,
                disagreed: false,
                stale: false,
            });
        }
        let shards_written = self.write_rebuilt_snapshot(&index, &wanted).await?;
        guard.record_rebuild(self.library());
        Ok(Rebuild {
            index,
            shards_written,
            disagreed: true,
            stale: false,
        })
    }

    /// Write `rebuilding`, all changed shards in `wanted`, remove obsolete shards while
    /// holding the `rebuilding` manifest ETag, and write `complete` with `IfMatch`.
    async fn write_rebuilt_snapshot(
        &self,
        index: &LibraryIndex,
        wanted: &BTreeMap<String, Vec<u8>>,
    ) -> Result<usize, ProfileError> {
        let lib = self.library();
        ensure_description_file(self.storage, self.bounds).await?;
        let (_, rebuilding_etag) = cas_write_manifest(self.storage, lib, self.bounds, |cur| {
            let (e, s) = cur.map_or((0, 0), |m| (m.entities, m.shards));
            SnapshotManifest::new(lib, e, s, SnapshotState::Rebuilding, None)
        })
        .await?;
        let Some(existing_keys) = list_shard_keys(self.storage).await? else {
            return Err(CanonicalError::Failed(
                "snapshot shards directory holds too many keys".into(),
            )
            .into());
        };
        let mut existing_prefixes = BTreeSet::new();
        for key in &existing_keys {
            match parse_shard_prefix(key.as_str()) {
                Some(prefix) => {
                    existing_prefixes.insert(prefix.to_string());
                }
                None => {
                    ensure_manifest_etag(self.storage, &rebuilding_etag).await?;
                    delete_if_present(self.storage, key).await?;
                }
            }
        }
        let mut shards_written = 0usize;
        for (prefix, bytes) in wanted {
            let known_absent = !existing_prefixes.contains(prefix);
            if cas_write_rebuilt_shard(self.storage, prefix, bytes, known_absent, self.bounds)
                .await?
            {
                shards_written += 1;
            }
        }
        for old in existing_prefixes
            .iter()
            .filter(|p| !wanted.contains_key(*p))
        {
            ensure_manifest_etag(self.storage, &rebuilding_etag).await?;
            let key = parse_key(&shard_key_for_prefix(old))?;
            delete_if_present(self.storage, &key).await?;
        }
        let complete = SnapshotManifest::new(
            lib,
            index.len(),
            wanted.len(),
            SnapshotState::Complete,
            None,
        );
        put_manifest_if_match(self.storage, &complete, rebuilding_etag).await?;
        Ok(shards_written)
    }
}

/// Manifest preconditions observed at the start of `sync_snapshot`.
struct SyncPlan {
    was_absent_or_invalid: bool,
    was_updating: bool,
}

/// Accumulated result of updating a batch of shards.
#[derive(Default)]
struct ShardBatch {
    written: usize,
    entity_delta: isize,
    shard_delta: isize,
    stale: bool,
    corrupt: bool,
}

/// Group changed entity IDs by their 3-hex-digit shard prefix. Pure.
fn group_by_shard(
    changed: &BTreeSet<String>,
) -> Result<BTreeMap<String, Vec<String>>, ProfileError> {
    let mut grouped: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for id in changed {
        grouped
            .entry(shard_prefix(id)?)
            .or_default()
            .push(id.clone());
    }
    Ok(grouped)
}

/// Number of distinct shards occupied by `index`. Pure.
fn distinct_shard_count(index: &LibraryIndex) -> Result<usize, ProfileError> {
    let mut prefixes = BTreeSet::new();
    for entry in index.entries() {
        prefixes.insert(shard_prefix(&entry.id)?);
    }
    Ok(prefixes.len())
}

/// Derive a [`Guard`] using `operation_id` when present, else `guard`'s own operation ID. Pure.
fn guard_with_op<'a>(guard: &Guard<'a>, operation_id: Option<&'a str>) -> Guard<'a> {
    let mut next = *guard;
    if let Some(op_id) = operation_id {
        next.attempt.operation_id = op_id;
    }
    next
}

/// Whether `cur` forbids `operation_id` from transitioning the manifest. Pure.
fn manifest_busy_for(cur: Option<&SnapshotManifest>, operation_id: &str) -> bool {
    cur.is_some_and(|m| {
        matches!(m.state, SnapshotState::Rebuilding | SnapshotState::Stale)
            || (m.state == SnapshotState::Updating
                && m.operation_id.as_deref() != Some(operation_id))
    })
}

/// Order pending operations so a stranded `updating` manifest owner always finishes first
/// (or inherits into a collapsed batch), and append a manifest-only repair when all shard
/// entities match but the manifest is `updating` or has stale entity/shard counts. Pure.
fn append_manifest_repair(
    ops: &mut Vec<PendingOperation>,
    status: &ManifestRead,
    shown: &LibraryIndex,
) -> Result<(), ProfileError> {
    let ManifestRead::Valid(m, _) = status else {
        return Ok(());
    };
    if m.state == SnapshotState::Updating {
        if let Some(owner) = m.operation_id.as_deref() {
            if let Some(pos) = ops
                .iter()
                .position(|op| op.operation_id.as_deref() == Some(owner))
            {
                let owned = ops.remove(pos);
                ops.insert(0, owned);
            } else if ops.len() == 1 && ops[0].operation_id.is_none() {
                ops[0].operation_id = Some(owner.to_string());
            } else {
                ops.insert(
                    0,
                    PendingOperation {
                        operation_id: Some(owner.to_string()),
                        objects: Vec::new(),
                    },
                );
            }
            return Ok(());
        }
    }
    if ops.is_empty() {
        let counts_mismatch = m.entities != shown.len() || m.shards != distinct_shard_count(shown)?;
        if counts_mismatch {
            ops.push(PendingOperation {
                operation_id: m.operation_id.clone(),
                objects: Vec::new(),
            });
        }
    }
    Ok(())
}

/// The operations whose objects `shown` (the stored snapshot) is behind on: an object whose
/// head version or derived `member_count` disagrees with its entity, an object with no entity,
/// and an entity whose object is gone. Grouped by the operation ID of the head version and
/// ordered by the earliest such version, then by operation ID. Pure.
fn pending_operations(
    objects: &ObjectsRead,
    entities: &BTreeMap<String, DerivedEntity>,
    shown: &LibraryIndex,
) -> Vec<PendingOperation> {
    let behind = |entry: &&Entry| {
        if shown.get(&entry.id).map(|e| &e.version) != Some(&entry.version) {
            return true;
        }
        matches!(
            entities.get(&entry.id),
            Some(DerivedEntity::Aggregate(agg))
                if agg.member_count != objects.index.listed_members(&entry.id).len()
        )
    };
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

/// Delete every stored key under `object_root/` in `storage`, in bounded pages. Preflights
/// all pages before deleting any key so exceeding the page cap leaves the object intact.
/// Storage I/O.
async fn remove_object_keys<B: StorageBackend>(
    storage: &B,
    object_root: &str,
) -> Result<(), ProfileError> {
    remove_object_keys_bounded(storage, object_root, 1_024, 1_000).await
}

/// Preflight-collect every key under `object_root/` up to `max_pages` of `page_size` and
/// delete them only if the entire prefix fits within the bound. Storage I/O.
async fn remove_object_keys_bounded<B: StorageBackend>(
    storage: &B,
    object_root: &str,
    max_pages: usize,
    page_size: usize,
) -> Result<(), ProfileError> {
    let prefix = format!("{}/", object_root.trim_end_matches('/'));
    let mut after: Option<filesquid_ocfl::storage::StorageKey> = None;
    let mut keys = Vec::new();
    for _ in 0..max_pages {
        let page = storage
            .list(&prefix, after.as_ref(), page_size)
            .await
            .map_err(|e| CanonicalError::Unavailable(e.to_string()))?;
        keys.extend(page.keys);
        match page.next {
            Some(next) => after = Some(next),
            None => {
                for key in &keys {
                    delete_if_present(storage, key).await?;
                }
                return Ok(());
            }
        }
    }
    Err(CanonicalError::Failed("object holds too many keys to remove".into()).into())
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

#[cfg(test)]
mod remove_object_keys_tests {
    use super::*;
    use filesquid_ocfl::storage::{MemoryBackend, StorageKey};

    #[tokio::test]
    async fn remove_object_keys_exceeding_page_cap_deletes_nothing() {
        let storage = MemoryBackend::new();
        for i in 0..5 {
            let key = StorageKey::new(&format!("aggregates/test/k{i}")).unwrap();
            storage.put(&key, b"x").await.unwrap();
        }
        let err = remove_object_keys_bounded(&storage, "aggregates/test", 2, 2)
            .await
            .unwrap_err();
        assert_eq!(err.code(), "internal");
        for i in 0..5 {
            let key = StorageKey::new(&format!("aggregates/test/k{i}")).unwrap();
            assert!(
                storage.exists(&key).await.unwrap(),
                "preflight cap failure must leave key k{i} intact"
            );
        }
    }

    #[tokio::test]
    async fn remove_object_keys_spanning_multiple_pages_deletes_all_keys() {
        let storage = MemoryBackend::new();
        for i in 0..5 {
            let key = StorageKey::new(&format!("aggregates/multi/k{i}")).unwrap();
            storage.put(&key, b"x").await.unwrap();
        }
        remove_object_keys_bounded(&storage, "aggregates/multi", 4, 2)
            .await
            .unwrap();
        for i in 0..5 {
            let key = StorageKey::new(&format!("aggregates/multi/k{i}")).unwrap();
            assert!(
                !storage.exists(&key).await.unwrap(),
                "multi-page delete must remove key k{i}"
            );
        }
    }
}
