//! Aggregate-layout [`LibraryCatalog`] backed by [`crate::canonical::profile::Profile`]
//! (Task API-F2.37; API-S-039, ADR 042).
//!
//! Every library command commits real OCFL file and aggregate objects under `aggregates/` and
//! `files/`, writes no OCFL object at `snapshot/`, maintains the current-state derived
//! snapshot under `extensions/filesquid-snapshot/`, and enforces per-object expected
//! revisions (`"0"` for create, object head version `"vN"` for edits, library aggregate head
//! for library-level commands).

use super::catalog::{
    CatalogCommit, CatalogError, CommitReceipt, FileEntry, FileListing, FileScope, Keyed,
    LibraryCatalog, LibraryRecord, LibraryState, PageKey,
};
use super::expiry::{ObjectPurger, PendingPurge};
use super::policy::{Deletion, DeletionCause, ExpiryMode, FileState};
use super::profile_apply::{apply_changes, delete_file_object, FixedClock, JournalSink};
use crate::canonical::hierarchy::{DeletionPreview, Entry, EntryKind, LibraryIndex};
use crate::canonical::profile::{ItemRecord, Profile, Rebuild};
use crate::canonical::refusal::{Attempt, Guard, ProfileError};
use crate::canonical::store::create_storage_root;
use crate::canonical::{aggregate, derived};
use crate::history::ProvenanceContext;
use crate::journal::{now_ms, parse_rfc3339_ms};
use crate::journal_writer::JournalSender;
use crate::operation::OperationId;
use crate::registry::Clock;
use filesquid_core::{
    Collection, CollectionId, File, FileId, Folder, FolderId, Library, LibraryId, RepositoryId,
    VirtualCollection, VirtualCollectionId,
};
use filesquid_metadata::aggregate::{
    AggregateRecord, TYPE_COLLECTION, TYPE_FOLDER, TYPE_LIBRARY, TYPE_VIRTUAL_COLLECTION,
};
use filesquid_metadata::file_record::FileRecord;
use filesquid_metadata::store::ocfl::CommitOptions;
use filesquid_ocfl::storage::{complete_immediately, StorageBackend};
use filesquid_ocfl::write::VersionReservations;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// Aggregate-layout [`LibraryCatalog`] and [`ObjectPurger`] over a host's storage backend.
pub struct ProfileCatalog<B, R, S> {
    pub(super) storage: Arc<B>,
    pub(super) reservations: Arc<R>,
    pub(super) staging: Arc<S>,
    pub(super) journal: JournalSender,
    pub(super) journal_store: Option<Arc<dyn crate::journal::JournalStore>>,
    pub(super) next_prov_id: std::sync::atomic::AtomicI64,
    pub(super) provenance: Option<ProvenanceContext>,
    pub(super) clock: Clock,
    pub(super) state: Mutex<CatalogState>,
}

/// In-memory index and receipts mirrored from the canonical OCFL objects.
#[derive(Default)]
pub(super) struct CatalogState {
    pub(super) library_id: Option<LibraryId>,
    pub(super) repository_id: Option<RepositoryId>,
    pub(super) index: Option<LibraryIndex>,
    pub(super) receipts: HashMap<String, CommitReceipt>,
    pub(super) pending_purges: Vec<PendingPurge>,
}

impl<B, R, S> ProfileCatalog<B, R, S>
where
    B: StorageBackend + 'static,
    R: VersionReservations + 'static,
    S: StorageBackend + 'static,
{
    /// Create a new aggregate-layout catalog over `storage`, `reservations`, and `staging`.
    pub fn new(
        storage: Arc<B>,
        reservations: Arc<R>,
        staging: Arc<S>,
        journal: JournalSender,
    ) -> Self {
        Self {
            storage,
            reservations,
            staging,
            journal,
            journal_store: None,
            next_prov_id: std::sync::atomic::AtomicI64::new(1),
            provenance: None,
            clock: Arc::new(now_ms),
            state: Mutex::new(CatalogState::default()),
        }
    }

    /// Configure a [`JournalStore`](crate::journal::JournalStore) for allocating PROV-O
    /// commit journal IDs via `allocate_ids(CommitRecorder::JOURNAL_IDS)`.
    #[must_use]
    pub fn with_journal_store(mut self, store: Arc<dyn crate::journal::JournalStore>) -> Self {
        self.journal_store = Some(store);
        self
    }

    /// Allocate one unique journal ID for a PROV-O commit recorder.
    pub(super) fn allocate_prov_journal_id(&self) -> Result<i64, CatalogError> {
        if let Some(store) = self.journal_store.as_ref() {
            let ids = store
                .allocate_ids(crate::history::CommitRecorder::JOURNAL_IDS)
                .map_err(|e| CatalogError::Unavailable(e.to_string()))?;
            return ids
                .into_iter()
                .next()
                .ok_or_else(|| CatalogError::Unavailable("no journal ID allocated".into()));
        }
        Ok(self
            .next_prov_id
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed))
    }

    /// Configure PROV-O provenance recording (one `provenance/vN.jsonld` per committed
    /// object version, API-S-028).
    #[must_use]
    pub fn with_provenance(mut self, context: ProvenanceContext) -> Self {
        self.provenance = Some(context);
        self
    }

    /// Use `clock` (Unix milliseconds, UTC) for commit timestamps.
    #[must_use]
    pub fn with_clock(mut self, clock: Clock) -> Self {
        self.clock = clock;
        self
    }

    /// Lock the in-memory catalog mirror.
    pub(super) fn lock(&self) -> MutexGuard<'_, CatalogState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Build a [`Profile`] for `library_id` at `now_ms`.
    pub(super) fn profile(
        &self,
        library_id: &LibraryId,
        now_ms: i64,
    ) -> Profile<'_, B, R, S, FixedClock> {
        Profile {
            storage: self.storage.as_ref(),
            reservations: self.reservations.as_ref(),
            staging: self.staging.as_ref(),
            staging_prefix: format!("profile/{}", library_id.as_str()),
            holder: "filesquid-api".to_string(),
            clock: FixedClock(now_ms),
            library_id: library_id.clone(),
            bounds: derived::SnapshotBounds::default(),
        }
    }

    /// Rebuild the derived snapshot and the in-memory catalog index from the storage root's
    /// file and aggregate objects alone (API-S-025, API-S-039).
    ///
    /// # Errors
    /// [`ProfileError`] on layout refusal or storage/decode failure.
    pub fn rebuild_from_storage(
        &self,
        library_id: &LibraryId,
        repository_id: RepositoryId,
        actor: &str,
        operation_id: &str,
    ) -> Result<Rebuild, ProfileError> {
        let now = (self.clock)();
        let profile = self.profile(library_id, now);
        let sink = JournalSink(&self.journal);
        let elsewhere = |_: &str| false;
        let guard = Guard {
            attempt: Attempt {
                operation: "library.rebuild",
                operation_id,
                actor,
            },
            journal: &sink,
            elsewhere: &elsewhere,
        };
        let mut state = self.lock();
        let rebuilt = drive_profile(profile.rebuild_snapshot(&guard))?;
        state.library_id = Some(library_id.clone());
        state.repository_id = Some(repository_id);
        state.index = Some(rebuilt.index.clone());
        Ok(rebuilt)
    }

    /// Create a `folder` aggregate object under `parent_id` (a collection or folder UUID)
    /// and sync the derived snapshot. Returns the new folder's UUID.
    ///
    /// # Errors
    /// [`ProfileError`] on hierarchy refusal or storage failure.
    pub fn create_folder(
        &self,
        library_id: &LibraryId,
        parent_id: &str,
        title: &str,
        actor: &str,
        operation_id: &str,
    ) -> Result<String, ProfileError> {
        let now = (self.clock)();
        let folder_id =
            super::mint_uuid_v4().map_err(|_| ProfileError::Record("id_generation_failed"))?;
        let mut record = AggregateRecord::new(&folder_id, TYPE_FOLDER, title)
            .map_err(|_| ProfileError::Record("aggregate_record_refused"))?;
        record
            .item_mut()
            .set_parent_id(Some(parent_id))
            .map_err(|_| ProfileError::Record("aggregate_record_refused"))?;
        let profile = self.profile(library_id, now);
        let sink = JournalSink(&self.journal);
        let elsewhere = |_: &str| false;
        let guard = Guard {
            attempt: Attempt {
                operation: "library.folder.create",
                operation_id,
                actor,
            },
            journal: &sink,
            elsewhere: &elsewhere,
        };
        let mut state = self.lock();
        let index = state
            .index
            .as_mut()
            .ok_or(ProfileError::Record("library_not_found"))?;
        let options = CommitOptions {
            user: None,
            message: Some(operation_id.to_string()),
            bound: None,
        };
        let _ = drive_profile(profile.write_item(
            index,
            &ItemRecord::Aggregate(record),
            &options,
            &guard,
        ))?;
        Ok(folder_id)
    }

    /// Record a committed file object into the in-memory index and sync the derived snapshot.
    ///
    /// # Errors
    /// [`ProfileError`] on storage failure.
    pub fn sync_file_object(
        &self,
        library_id: &LibraryId,
        file_id: &str,
        record: &FileRecord,
        version: &str,
        actor: &str,
        operation_id: &str,
    ) -> Result<(), ProfileError> {
        let now = (self.clock)();
        let profile = self.profile(library_id, now);
        let sink = JournalSink(&self.journal);
        let elsewhere = |_: &str| false;
        let guard = Guard {
            attempt: Attempt {
                operation: "library.file.register",
                operation_id,
                actor,
            },
            journal: &sink,
            elsewhere: &elsewhere,
        };
        let mut state = self.lock();
        let index = state
            .index
            .as_mut()
            .ok_or(ProfileError::Record("library_not_found"))?;
        let changed = index.apply(Entry::of_file(file_id, record, version));
        let _ = drive_profile(profile.sync_snapshot(index, &changed, &guard))?;
        Ok(())
    }

    /// Ensure the OCFL storage root declaration exists before creating a library.
    pub(super) fn ensure_declared(&self) -> Result<(), CatalogError> {
        let name = filesquid_ocfl::Declaration::storage_root(filesquid_ocfl::SpecVersion::V1_1)
            .file_name();
        let key = filesquid_ocfl::storage::StorageKey::new(&name)
            .map_err(|_| CatalogError::Failed("invalid declaration key".into()))?;
        let exists = drive(self.storage.exists(&key))?
            .map_err(|e| CatalogError::Unavailable(e.to_string()))?;
        if !exists {
            drive(create_storage_root(self.storage.as_ref()))?
                .map_err(|e| CatalogError::Failed(e.code().to_string()))?;
        }
        Ok(())
    }
}

impl<B, R, S> LibraryCatalog for ProfileCatalog<B, R, S>
where
    B: StorageBackend + 'static,
    R: VersionReservations + 'static,
    S: StorageBackend + 'static,
{
    fn aggregate_mode(&self) -> bool {
        true
    }

    fn receipt(&self, operation_id: &OperationId) -> Result<Option<CommitReceipt>, CatalogError> {
        Ok(self.lock().receipts.get(operation_id.as_str()).cloned())
    }

    fn library(&self, library_id: &LibraryId) -> Result<Option<LibraryState>, CatalogError> {
        let state = self.lock();
        let (Some(idx), Some(repo)) = (&state.index, &state.repository_id) else {
            return Ok(None);
        };
        let Some(entry) = idx.get(aggregate::library_aggregate_id(library_id)) else {
            return Ok(None);
        };
        let library = Library::new(library_id.clone(), repo.clone());
        Ok(Some(LibraryState {
            record: LibraryRecord {
                library,
                name: entry.name.clone(),
            },
            revision: entry.version.clone(),
            retention_days: entry.retention_days,
        }))
    }

    fn libraries(
        &self,
        repository_id: &RepositoryId,
        after: Option<&PageKey>,
        limit: usize,
    ) -> Result<Vec<Keyed<LibraryRecord>>, CatalogError> {
        let state = self.lock();
        let (Some(lib_id), Some(repo), Some(idx)) =
            (&state.library_id, &state.repository_id, &state.index)
        else {
            return Ok(Vec::new());
        };
        if repo != repository_id {
            return Ok(Vec::new());
        }
        let Some(entry) = idx.get(aggregate::library_aggregate_id(lib_id)) else {
            return Ok(Vec::new());
        };
        let key = PageKey {
            order: 0,
            id: lib_id.as_str().to_string(),
        };
        if after.is_some_and(|a| &key <= a) || limit == 0 {
            return Ok(Vec::new());
        }
        Ok(vec![Keyed {
            key,
            item: LibraryRecord {
                library: Library::new(lib_id.clone(), repo.clone()),
                name: entry.name.clone(),
            },
        }])
    }

    fn collection(&self, collection_id: &CollectionId) -> Result<Option<Collection>, CatalogError> {
        let state = self.lock();
        let (Some(lib_id), Some(idx)) = (&state.library_id, &state.index) else {
            return Ok(None);
        };
        let Some(entry) = idx.get(collection_id.as_str()) else {
            return Ok(None);
        };
        if !entry.kind.is_type(TYPE_COLLECTION) {
            return Ok(None);
        }
        Collection::new(collection_id.clone(), lib_id.clone(), entry.name.clone())
            .map(Some)
            .map_err(|e| CatalogError::Failed(e.to_string()))
    }

    fn collections(
        &self,
        library_id: &LibraryId,
        after: Option<&PageKey>,
        limit: usize,
    ) -> Result<Vec<Keyed<Collection>>, CatalogError> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let state = self.lock();
        let Some(idx) = state
            .index
            .as_ref()
            .filter(|i| i.library_id() == library_id.as_str())
        else {
            return Ok(Vec::new());
        };
        let mut out = Vec::new();
        for entry in idx
            .entries()
            .filter(|e| e.kind.is_type(TYPE_COLLECTION) && idx.effective_deleted(&e.id).is_none())
        {
            let Ok(cid) = CollectionId::new(&entry.id) else {
                continue;
            };
            let key = PageKey {
                order: 0,
                id: entry.id.clone(),
            };
            if after.is_some_and(|a| &key <= a) {
                continue;
            }
            let item = Collection::new(cid, library_id.clone(), entry.name.clone())
                .map_err(|e| CatalogError::Failed(e.to_string()))?;
            out.push(Keyed { key, item });
            if out.len() == limit {
                break;
            }
        }
        Ok(out)
    }

    fn virtual_collection(
        &self,
        virtual_collection_id: &VirtualCollectionId,
    ) -> Result<Option<VirtualCollection>, CatalogError> {
        let state = self.lock();
        let (Some(lib_id), Some(idx)) = (&state.library_id, &state.index) else {
            return Ok(None);
        };
        let Some(entry) = idx.get(virtual_collection_id.as_str()) else {
            return Ok(None);
        };
        if !entry.kind.is_type(TYPE_VIRTUAL_COLLECTION) {
            return Ok(None);
        }
        VirtualCollection::new(
            virtual_collection_id.clone(),
            lib_id.clone(),
            entry.name.clone(),
        )
        .map(Some)
        .map_err(|e| CatalogError::Failed(e.to_string()))
    }

    fn virtual_collections(
        &self,
        library_id: &LibraryId,
        after: Option<&PageKey>,
        limit: usize,
    ) -> Result<Vec<Keyed<VirtualCollection>>, CatalogError> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let state = self.lock();
        let Some(idx) = state
            .index
            .as_ref()
            .filter(|i| i.library_id() == library_id.as_str())
        else {
            return Ok(Vec::new());
        };
        let mut out = Vec::new();
        for entry in idx
            .entries()
            .filter(|e| e.kind.is_type(TYPE_VIRTUAL_COLLECTION))
        {
            let Ok(vid) = VirtualCollectionId::new(&entry.id) else {
                continue;
            };
            let key = PageKey {
                order: 0,
                id: entry.id.clone(),
            };
            if after.is_some_and(|a| &key <= a) {
                continue;
            }
            let item = VirtualCollection::new(vid, library_id.clone(), entry.name.clone())
                .map_err(|e| CatalogError::Failed(e.to_string()))?;
            out.push(Keyed { key, item });
            if out.len() == limit {
                break;
            }
        }
        Ok(out)
    }

    fn is_virtual_member(
        &self,
        virtual_collection_id: &VirtualCollectionId,
        file_id: &FileId,
    ) -> Result<bool, CatalogError> {
        let state = self.lock();
        let Some(idx) = &state.index else {
            return Ok(false);
        };
        Ok(idx
            .listed_members(virtual_collection_id.as_str())
            .contains(&file_id.as_str()))
    }

    fn last_member_order(
        &self,
        virtual_collection_id: &VirtualCollectionId,
    ) -> Result<Option<i64>, CatalogError> {
        let state = self.lock();
        let Some(idx) = &state.index else {
            return Ok(None);
        };
        let len = idx.listed_members(virtual_collection_id.as_str()).len();
        Ok(len.checked_sub(1).map(|n| n as i64))
    }

    fn folder(&self, folder_id: &FolderId) -> Result<Option<Folder>, CatalogError> {
        let state = self.lock();
        let (Some(lib_id), Some(idx)) = (&state.library_id, &state.index) else {
            return Ok(None);
        };
        let Some(entry) = idx.get(folder_id.as_str()) else {
            return Ok(None);
        };
        if !entry.kind.is_type(TYPE_FOLDER) {
            return Ok(None);
        }
        Ok(Folder::new(folder_id.clone(), lib_id.clone(), entry.name.clone()).ok())
    }

    fn file(&self, file_id: &FileId) -> Result<Option<FileEntry>, CatalogError> {
        let state = self.lock();
        let (Some(lib_id), Some(idx)) = (&state.library_id, &state.index) else {
            return Ok(None);
        };
        Ok(file_entry_of(idx, lib_id, file_id.as_str()))
    }

    fn files(
        &self,
        listing: &FileListing,
        after: Option<&PageKey>,
        limit: usize,
    ) -> Result<Vec<Keyed<FileEntry>>, CatalogError> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let state = self.lock();
        let Some(idx) = state
            .index
            .as_ref()
            .filter(|i| i.library_id() == listing.library_id.as_str())
        else {
            return Ok(Vec::new());
        };
        let mut out = Vec::new();
        let mut push_if_match = |order: i64, id: &str| -> bool {
            if !matches_scope(idx, &listing.scope, id) {
                return false;
            }
            if after.is_some_and(|a| (order, id) <= (a.order, a.id.as_str())) {
                return false;
            }
            let Some(fe) = file_entry_of(idx, &listing.library_id, id) else {
                return false;
            };
            if !listing.visibility.admits(&fe.state) {
                return false;
            }
            out.push(Keyed {
                key: PageKey {
                    order,
                    id: id.to_string(),
                },
                item: fe,
            });
            out.len() == limit
        };
        match &listing.scope {
            FileScope::VirtualCollection {
                virtual_collection_id,
            } => {
                if let Some(vc) = idx.get(virtual_collection_id.as_str()) {
                    for (i, id) in vc.members.iter().enumerate() {
                        if push_if_match(i as i64, id) {
                            break;
                        }
                    }
                }
            }
            _ => {
                for entry in idx.entries().filter(|e| matches!(e.kind, EntryKind::File)) {
                    if push_if_match(0, &entry.id) {
                        break;
                    }
                }
            }
        }
        Ok(out)
    }

    fn object_revision(
        &self,
        library_id: &LibraryId,
        object_id: &str,
    ) -> Result<Option<String>, CatalogError> {
        let state = self.lock();
        let Some(idx) = state
            .index
            .as_ref()
            .filter(|i| i.library_id() == library_id.as_str())
        else {
            return Ok(None);
        };
        Ok(idx.get(object_id).map(|e| e.version.clone()))
    }

    fn deletion_preview(
        &self,
        library_id: &LibraryId,
        aggregate_id: &str,
    ) -> Result<Option<DeletionPreview>, CatalogError> {
        let state = self.lock();
        let Some(idx) = state
            .index
            .as_ref()
            .filter(|i| i.library_id() == library_id.as_str())
        else {
            return Ok(None);
        };
        Ok(idx.deletion_preview(aggregate_id))
    }

    fn is_aggregate_deleted(
        &self,
        library_id: &LibraryId,
        aggregate_id: &str,
    ) -> Result<Option<bool>, CatalogError> {
        let state = self.lock();
        let Some(idx) = state
            .index
            .as_ref()
            .filter(|i| i.library_id() == library_id.as_str())
        else {
            return Ok(None);
        };
        Ok(idx
            .get(aggregate_id)
            .filter(|e| matches!(e.kind, EntryKind::Aggregate(_)) && !e.kind.is_type(TYPE_LIBRARY))
            .map(|_| idx.effective_deleted(aggregate_id).is_some()))
    }

    fn has_live_children(
        &self,
        library_id: &LibraryId,
        aggregate_id: &str,
    ) -> Result<bool, CatalogError> {
        let state = self.lock();
        let Some(idx) = state
            .index
            .as_ref()
            .filter(|i| i.library_id() == library_id.as_str())
        else {
            return Ok(false);
        };
        Ok(idx.has_live_children(aggregate_id))
    }

    fn commit(&self, commit: CatalogCommit) -> Result<CommitReceipt, CatalogError> {
        apply_changes(self, commit)
    }
}

impl<B, R, S> ObjectPurger for ProfileCatalog<B, R, S>
where
    B: StorageBackend + 'static,
    R: VersionReservations + 'static,
    S: StorageBackend + 'static,
{
    fn pending_purges(
        &self,
        _library_id: &LibraryId,
        limit: usize,
    ) -> Result<Vec<PendingPurge>, CatalogError> {
        let state = self.lock();
        Ok(state.pending_purges.iter().take(limit).cloned().collect())
    }

    fn purge_object(
        &self,
        _library_id: &LibraryId,
        purge: &PendingPurge,
        actor: &str,
    ) -> Result<(), CatalogError> {
        match purge.mode {
            ExpiryMode::DeleteAllVersionHistory => {
                delete_file_object(self.storage.as_ref(), &purge.file_id)?;
            }
            ExpiryMode::KeepVersionHistory => {
                super::profile_apply::tombstone_file_object(self, purge, actor)?;
            }
        }
        let mut state = self.lock();
        state
            .pending_purges
            .retain(|p| !(p.file_id == purge.file_id && p.operation_id == purge.operation_id));
        Ok(())
    }
}

/// Build a [`FileEntry`] from the derived state in `idx`. Pure.
fn file_entry_of(idx: &LibraryIndex, library_id: &LibraryId, file_id: &str) -> Option<FileEntry> {
    let entry = idx.get(file_id)?;
    if !matches!(entry.kind, EntryKind::File) {
        return None;
    }
    let fid = FileId::new(file_id).ok()?;
    let home_id = idx.home_collection(file_id)?;
    let home_cid = CollectionId::new(home_id).ok()?;
    let home_deleted = idx.effective_deleted(home_id).is_some();
    let removed_home_title = home_deleted
        .then(|| idx.get(home_id).map(|h| h.name.clone()))
        .flatten();
    let deletion = idx.effective_deleted(file_id).and_then(|d| {
        let deleted_at_ms = parse_rfc3339_ms(&d.deleted_at)?;
        let purge_after_ms = parse_rfc3339_ms(&d.purge_after)?;
        let cause = match entry.deleted.is_some() {
            true => DeletionCause::OneByOne,
            false => DeletionCause::WithCollection,
        };
        Some(Deletion {
            deleted_at_ms,
            purge_after_ms,
            cause,
        })
    });
    Some(FileEntry {
        file: File::new(fid, library_id.clone(), home_cid),
        state: FileState {
            hidden: entry.hidden,
            deletion,
        },
        removed_home_title,
    })
}

/// Whether `file_id` belongs to `scope` in `idx`. Pure.
fn matches_scope(idx: &LibraryIndex, scope: &FileScope, file_id: &str) -> bool {
    match scope {
        FileScope::Library => true,
        FileScope::Collection { collection_id } => {
            idx.home_collection(file_id) == Some(collection_id.as_str())
        }
        FileScope::VirtualCollection {
            virtual_collection_id,
        } => idx
            .listed_members(virtual_collection_id.as_str())
            .contains(&file_id),
    }
}

/// Drive a synchronous-completing storage future, mapping errors to [`CatalogError`].
pub(super) fn drive<F: std::future::Future>(future: F) -> Result<F::Output, CatalogError> {
    complete_immediately(future).map_err(|_| CatalogError::Failed("storage future yielded".into()))
}

/// Drive a synchronous-completing profile future.
pub(super) fn drive_profile<T, F: std::future::Future<Output = Result<T, ProfileError>>>(
    future: F,
) -> Result<T, ProfileError> {
    complete_immediately(future).map_err(|_| ProfileError::Record("storage_future_yielded"))?
}
