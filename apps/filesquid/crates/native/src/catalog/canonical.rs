//! A library's canonical OCFL storage root in the aggregate layout (Task DE-1.10; DE-S-009,
//! DE-S-010, DE-S-018, API-S-039,
//! [ADR 042](../../../../../../resources/architecture/042-aggregate-objects-and-parent-links.md)).
//!
//! The folder the owner chose holds the OCFL 1.1 storage root with one object per file
//! (`files/<id>`) and one aggregate object per grouping (`aggregates/<id>`, including the
//! `library` aggregate at `aggregates/<library-id>`), plus the current-state derived
//! snapshot under `extensions/filesquid-snapshot/`. A storage root holding an OCFL object at
//! `snapshot/` is refused as `library_layout_unsupported` before anything is written or
//! migrated. `<catalog dir>/<library-id>.work/` holds only staging areas outside the root.

use super::{failed, schema};
use crate::locations::HostRoot;
use filesquid_api::canonical::aggregate::aggregate_object_root;
use filesquid_api::canonical::derived::SnapshotBounds;
use filesquid_api::canonical::hierarchy::{EntryKind, LibraryIndex};
use filesquid_api::canonical::objects::ObjectsRead;
use filesquid_api::canonical::original::{companion_path, decode_record, original_path_of};
use filesquid_api::canonical::profile::{
    DerivedSnapshot, ItemRecord, PendingOperation, Profile, Rebuild, SnapshotSync,
};
use filesquid_api::canonical::refusal::{Guard, ProfileError};
use filesquid_api::canonical::{
    create_storage_root, file_object_id, file_object_root, parse_operation_message,
    read_object_journal, OperationRecord, OwnerReadable, SNAPSHOT_ROOT,
};
use filesquid_api::history::backfill::{Backfill, BackfillError, BackfillReport};
use filesquid_api::journal::JournalEntry;
use filesquid_api::library::CatalogError;
use filesquid_core::{FileId, LibraryId};
use filesquid_metadata::aggregate::{AggregateRecord, Creation};
use filesquid_metadata::file_record::FileRecord;
use filesquid_metadata::file_ref::FileRef;
use filesquid_metadata::store::ocfl::{CommitOptions, OcflStore};
use filesquid_ocfl::read::{version_history, StorageRoot};
use filesquid_ocfl::storage::{complete_immediately, FsBackend, StorageBackend, StorageKey};
use filesquid_ocfl::write::{Clock, CommitReceipt};
use filesquid_ocfl::VersionNum;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

/// Suffix of a library's working directory (staging) in the catalog directory.
pub const WORK_DIR_SUFFIX: &str = ".work";

/// The reservation holder this host writes under.
pub(crate) const HOLDER: &str = "filesquid-desktop";

/// Fixed refusal detail for a storage root in the retired snapshot-only layout.
pub const LAYOUT_UNSUPPORTED_DETAIL: &str =
    "library_layout_unsupported: this library was created by an earlier development build and must be created again";

/// Fixed clock for one commit instant.
/// Local filesystem [`OcflStore`] targeting file objects (`files/<id>`).
type LocalFileStore<'a> =
    OcflStore<'a, FsBackend, crate::HostLeases, FsBackend, FixedClock, fn(&str) -> String>;

#[derive(Clone, Copy)]
pub(crate) struct FixedClock(pub(crate) i64);

impl Clock for FixedClock {
    fn now_millis(&self) -> Option<u64> {
        u64::try_from(self.0).ok()
    }
}

/// `<root>/<library-id><suffix>` for a canonical UUID v4 identifier. Pure.
fn sibling(root: &Path, library_id: &LibraryId, suffix: &str) -> Result<PathBuf, CatalogError> {
    schema::file_name(library_id)
        .map(|_| root.join(format!("{}{suffix}", library_id.as_str())))
        .ok_or_else(|| failed("library identifier is not a UUID v4"))
}

/// A storage-layer failure as a catalog error. The detail never names a path.
fn unavailable(what: &str) -> impl Fn(filesquid_ocfl::storage::StorageError) -> CatalogError + '_ {
    move |_| CatalogError::Unavailable(format!("{what} unavailable"))
}

/// Map a [`ProfileError`] to a [`CatalogError`] without leaking paths. Pure.
pub(crate) fn profile_error(err: ProfileError) -> CatalogError {
    match err {
        ProfileError::LayoutUnsupported => failed(LAYOUT_UNSUPPORTED_DETAIL),
        ProfileError::Record("conflict") => CatalogError::Conflict,
        ProfileError::Canonical(c) => CatalogError::from(c),
        other => failed(format!("{}: {other:?}", other.code())),
    }
}

/// Whether `backend` holds an OCFL object at `object_root`. Filesystem I/O.
async fn has_object_at<B: StorageBackend>(
    backend: &B,
    object_root: &str,
) -> Result<bool, CatalogError> {
    for marker in ["0=ocfl_object_1.1", "inventory.json"] {
        let key = StorageKey::new(&format!("{object_root}/{marker}"))
            .map_err(unavailable("OCFL object"))?;
        if backend
            .exists(&key)
            .await
            .map_err(unavailable("OCFL object"))?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The backends of one library's canonical storage.
pub(crate) struct CanonicalRoot {
    ocfl: Arc<FsBackend>,
    staging: FsBackend,
    leases: Arc<crate::HostLeases>,
    library_id: LibraryId,
}

impl CanonicalRoot {
    /// Open `library_id`'s canonical storage in `folder`, refusing any storage root holding
    /// an OCFL object at `snapshot/` before writing or declaring anything so a snapshot-only
    /// folder is left byte-for-byte unchanged (ADR 042 Decision 13). Filesystem I/O.
    pub(crate) fn open(
        root: &Path,
        library_id: &LibraryId,
        folder: &HostRoot,
    ) -> Result<Self, CatalogError> {
        let legacy = drive(has_object_at(folder.backend.as_ref(), SNAPSHOT_ROOT))??;
        if legacy {
            return Err(failed(LAYOUT_UNSUPPORTED_DETAIL));
        }
        let work = sibling(root, library_id, WORK_DIR_SUFFIX)?;
        declare(folder.backend.as_ref())?;
        create_owner_dir(root, &work)?;
        let staging = FsBackend::new(work.join("staging"), work.join("staging-scratch"))
            .map_err(unavailable("staging"))?;
        Ok(Self {
            ocfl: folder.backend.clone(),
            staging,
            leases: folder.reservations.clone(),
            library_id: library_id.clone(),
        })
    }

    /// The storage root's backend, shared with the file routes, for the history routes.
    pub(crate) fn backend(&self) -> Arc<FsBackend> {
        self.ocfl.clone()
    }

    /// The staging backend in the catalog's work directory, outside the storage root.
    pub(crate) fn staging(&self) -> &FsBackend {
        &self.staging
    }

    /// The version reservations of the storage root.
    pub(crate) fn leases(&self) -> &crate::HostLeases {
        self.leases.as_ref()
    }

    /// Build a [`Profile`] over this root at `now_ms`. Pure.
    pub(crate) fn profile(
        &self,
        now_ms: i64,
    ) -> Profile<'_, FsBackend, crate::HostLeases, FsBackend, FixedClock> {
        Profile {
            storage: self.ocfl.as_ref(),
            reservations: self.leases.as_ref(),
            staging: &self.staging,
            staging_prefix: format!("profile/{}", self.library_id.as_str()),
            holder: HOLDER.to_string(),
            clock: FixedClock(now_ms),
            library_id: self.library_id.clone(),
            bounds: SnapshotBounds::default(),
        }
    }

    /// Discover and read every file and aggregate object in the storage root. Filesystem I/O.
    pub(crate) fn read_objects(&self) -> Result<ObjectsRead, CatalogError> {
        drive(self.profile(0).read_objects())?.map_err(profile_error)
    }

    /// Read the complete derived snapshot under `extensions/filesquid-snapshot/`, or `None`
    /// when absent, non-`complete`, stale, or invalid. Filesystem I/O.
    pub(crate) fn read_derived(&self) -> Result<Option<DerivedSnapshot>, CatalogError> {
        drive(self.profile(0).read_derived())?.map_err(profile_error)
    }

    /// Create the library's `library` aggregate object and its initial derived snapshot.
    /// Filesystem I/O.
    pub(crate) fn create_library_aggregate(
        &self,
        name: &str,
        creation: Creation,
        options: &CommitOptions<'_>,
        guard: &Guard<'_>,
        now_ms: i64,
    ) -> Result<(LibraryIndex, CommitReceipt), CatalogError> {
        let index = drive(
            self.profile(now_ms)
                .create_library(name, creation, options, guard),
        )?
        .map_err(profile_error)?;
        let receipt = self.read_aggregate_head_receipt(self.library_id.as_str())?;
        Ok((index, receipt))
    }

    /// Read the committed head [`CommitReceipt`] of aggregate `aggregate_id` from storage.
    /// Filesystem I/O.
    fn read_aggregate_head_receipt(
        &self,
        aggregate_id: &str,
    ) -> Result<CommitReceipt, CatalogError> {
        let obj_root = aggregate_object_root(aggregate_id).map_err(CatalogError::from)?;
        drive(async {
            let root = StorageRoot::open(self.ocfl.as_ref()).await.map_err(|e| {
                CatalogError::from(filesquid_api::canonical::CanonicalError::from(e))
            })?;
            let object = root.open_object(&obj_root).await.map_err(|e| {
                CatalogError::from(filesquid_api::canonical::CanonicalError::from(e))
            })?;
            let inv = object.inventory();
            let head = inv.head.clone();
            let ver = inv
                .versions
                .get(&head)
                .ok_or_else(|| failed("committed head missing from inventory"))?;
            let written = ver.state.values().flatten().cloned().collect();
            let sidecar_key = StorageKey::new(&format!(
                "{obj_root}/inventory.json.{}",
                inv.digest_algorithm.name()
            ))
            .map_err(|_| failed("invalid sidecar key"))?;
            let sidecar_bytes =
                filesquid_ocfl::storage::read_verified(self.ocfl.as_ref(), &sidecar_key, 1_024)
                    .await
                    .map_err(unavailable("inventory sidecar"))?;
            let digest = String::from_utf8_lossy(&sidecar_bytes)
                .split_whitespace()
                .next()
                .unwrap_or_default()
                .to_string();
            Ok(CommitReceipt {
                object_id: inv.id.clone(),
                version: head,
                created: ver.created.clone(),
                inventory_digest: digest,
                written,
                took_over: false,
            })
        })?
    }

    /// Commit one file or aggregate object version without syncing the derived snapshot yet,
    /// and update `index` in memory with the committed version. Filesystem I/O.
    pub(crate) fn commit_item(
        &self,
        index: &mut LibraryIndex,
        item: &ItemRecord,
        options: &CommitOptions<'_>,
        guard: &Guard<'_>,
        now_ms: i64,
    ) -> Result<Option<CommitReceipt>, CatalogError> {
        if let ItemRecord::File { id, record } = item {
            if index.get(id).is_none() {
                guard
                    .checked_parent(index, id, &EntryKind::File, record.item().parent_id())
                    .map_err(profile_error)?;
                let fid = FileId::new(id).map_err(|_| failed("invalid file ID"))?;
                let store = self.file_store(now_ms);
                let original = original_path_of(&fid, record).map_err(CatalogError::from)?;
                let companion = companion_path(&fid).map_err(CatalogError::from)?;
                let fref = FileRef::new(&file_object_id(&fid), &original)
                    .and_then(|r| r.with_record_path(&companion))
                    .map_err(|_| failed("invalid file reference"))?;
                let receipt = drive(store.commit_file_record_with(&fref, record, options))?
                    .map_err(|_| failed("commit file record failed"))?;
                if let Some(ref r) = receipt {
                    index.apply(item.entry(&r.version.to_string()));
                }
                return Ok(receipt);
            }
        }
        let receipt = drive(
            self.profile(now_ms)
                .commit_item(index, item, options, guard),
        )?
        .map_err(profile_error)?;
        if let Some(ref r) = receipt {
            index.apply(item.entry(&r.version.to_string()));
        }
        Ok(receipt)
    }

    /// Bring the derived snapshot shards up to date for `changed` UUIDs. Filesystem I/O.
    pub(crate) fn sync_snapshot(
        &self,
        index: &LibraryIndex,
        changed: &BTreeSet<String>,
        guard: &Guard<'_>,
        now_ms: i64,
    ) -> Result<SnapshotSync, CatalogError> {
        drive(self.profile(now_ms).sync_snapshot(index, changed, guard))?.map_err(profile_error)
    }

    /// Operations whose object versions are ahead of the derived snapshot. Filesystem I/O.
    pub(crate) fn pending_snapshot(&self) -> Result<Vec<PendingOperation>, CatalogError> {
        drive(self.profile(0).pending())?.map_err(profile_error)
    }

    /// Resume any pending derived snapshot updates from committed object versions.
    /// Filesystem I/O.
    pub(crate) fn resume_snapshot(
        &self,
        guard: &Guard<'_>,
        now_ms: i64,
    ) -> Result<Vec<PendingOperation>, CatalogError> {
        drive(self.profile(now_ms).resume(guard))?.map_err(profile_error)
    }

    /// Rebuild the derived snapshot from the file and aggregate objects alone. Filesystem I/O.
    pub(crate) fn rebuild_snapshot(
        &self,
        guard: &Guard<'_>,
        now_ms: i64,
    ) -> Result<Rebuild, CatalogError> {
        drive(self.profile(now_ms).rebuild_snapshot(guard))?.map_err(profile_error)
    }

    /// Permanently delete a deleted non-library aggregate with no live children. Filesystem I/O.
    pub(crate) fn delete_aggregate_permanently(
        &self,
        index: &mut LibraryIndex,
        aggregate_id: &str,
        guard: &Guard<'_>,
        now_ms: i64,
    ) -> Result<(), CatalogError> {
        drive(
            self.profile(now_ms)
                .delete_aggregate_permanently(index, aggregate_id, guard),
        )?
        .map_err(profile_error)
    }

    /// Read the head [`AggregateRecord`] of `aggregate_id`, or `None` if absent. Filesystem I/O.
    pub(crate) fn read_aggregate(
        &self,
        aggregate_id: &str,
    ) -> Result<Option<AggregateRecord>, CatalogError> {
        let root = aggregate_object_root(aggregate_id).map_err(CatalogError::from)?;
        if !drive(has_object_at(self.ocfl.as_ref(), &root))?? {
            return Ok(None);
        }
        drive(self.profile(0).read_aggregate(aggregate_id))?
            .map(|opt| opt.map(|(rec, _ver)| rec))
            .map_err(profile_error)
    }

    /// Build an [`OcflStore`] targeting file objects (`files/<id>`). Pure.
    fn file_store(&self, now_ms: i64) -> LocalFileStore<'_> {
        OcflStore {
            storage: self.ocfl.as_ref(),
            reservations: self.leases.as_ref(),
            staging: &self.staging,
            staging_prefix: format!("profile/{}/objects", self.library_id.as_str()),
            holder: HOLDER.to_string(),
            clock: FixedClock(now_ms),
            object_root: file_root_of,
        }
    }

    /// Read the head [`FileRecord`] of `file_id`, or `None` if its object does not exist.
    /// Filesystem I/O.
    pub(crate) fn read_file_record(
        &self,
        file_id: &FileId,
    ) -> Result<Option<FileRecord>, CatalogError> {
        let root = file_object_root(file_id).map_err(CatalogError::from)?;
        if !drive(has_object_at(self.ocfl.as_ref(), &root))?? {
            return Ok(None);
        }
        let companion = companion_path(file_id).map_err(CatalogError::from)?;
        let Some(bytes) = drive(read_head_file(self.ocfl.as_ref(), &root, &companion))?? else {
            return Ok(None);
        };
        decode_record(&companion, &bytes)
            .map(Some)
            .map_err(CatalogError::from)
    }

    /// Read committed [`OperationRecord`]s (from every object's version messages) and missed
    /// commit journal lines (from versions newer than `after_versions`), for reconcile at
    /// open. Filesystem I/O.
    pub(crate) fn read_operations_and_journal(
        &self,
        index: &LibraryIndex,
        after_versions: &BTreeMap<String, String>,
    ) -> Result<(Vec<OperationRecord>, Vec<JournalEntry>), CatalogError> {
        drive(scan_object_history(
            self.ocfl.as_ref(),
            index,
            after_versions,
        ))?
    }

    /// Run `backfill` once over this library's storage root, under the same version
    /// reservations as the catalog's own commits. Filesystem I/O.
    pub(crate) fn backfill(
        &self,
        backfill: &Backfill,
        cancel: &AtomicBool,
    ) -> Result<BackfillReport, BackfillError> {
        complete_immediately(backfill.run(self.ocfl.as_ref(), self.leases.as_ref(), cancel))
            .map_err(|_| BackfillError::Unavailable)?
    }
}

/// Read logical file `logical_path` from the head version of `object_root`, or `None` if
/// absent. Filesystem I/O.
async fn read_head_file<B: StorageBackend>(
    backend: &B,
    object_root: &str,
    logical_path: &str,
) -> Result<Option<Vec<u8>>, CatalogError> {
    let root = StorageRoot::open(backend)
        .await
        .map_err(|e| CatalogError::from(filesquid_api::canonical::CanonicalError::from(e)))?;
    let object = root
        .open_object(object_root)
        .await
        .map_err(|e| CatalogError::from(filesquid_api::canonical::CanonicalError::from(e)))?;
    let state = object
        .state(object.head())
        .map_err(|e| CatalogError::from(filesquid_api::canonical::CanonicalError::from(e)))?;
    let Some(content_key) = state.get(logical_path) else {
        return Ok(None);
    };
    let key = StorageKey::new(&format!("{object_root}/{}", content_key.content_path))
        .map_err(unavailable("OCFL content"))?;
    let bytes = filesquid_ocfl::storage::read_verified(
        backend,
        &key,
        filesquid_ocfl::storage::MAX_CHUNK_BYTES,
    )
    .await
    .map_err(unavailable("OCFL content"))?;
    Ok(Some(bytes))
}

/// Object root of a file identified by `object_id` (`urn:uuid:<uuid>`). Pure.
fn file_root_of(object_id: &str) -> String {
    let uuid = object_id.strip_prefix("urn:uuid:").unwrap_or(object_id);
    FileId::new(uuid)
        .ok()
        .and_then(|id| file_object_root(&id).ok())
        .unwrap_or_else(|| "..".to_string())
}

/// Maximum discovery pages scanned per reconcile (AGENTS.md §22).
const MAX_DISCOVERY_PAGES: usize = 10_000;

/// Collect all object roots (`(id, obj_root)`) from `index` plus any tombstoned file objects
/// discovered in `backend`. Filesystem I/O.
async fn collect_history_targets<B: StorageBackend>(
    backend: &B,
    index: &LibraryIndex,
) -> Result<BTreeMap<String, String>, CatalogError> {
    let mut targets = BTreeMap::new();
    for entry in index.entries() {
        let obj_root = match &entry.kind {
            EntryKind::File => {
                let fid = FileId::new(&entry.id).map_err(|_| failed("invalid file ID"))?;
                file_object_root(&fid).map_err(CatalogError::from)?
            }
            EntryKind::Aggregate(_) => {
                aggregate_object_root(&entry.id).map_err(CatalogError::from)?
            }
        };
        targets.insert(entry.id.clone(), obj_root);
    }
    let mut discovery = StorageRoot::discover(backend)
        .await
        .map_err(|e| CatalogError::from(filesquid_api::canonical::CanonicalError::from(e)))?;
    let mut cursor: Option<String> = None;
    for _ in 0..MAX_DISCOVERY_PAGES {
        let page = discovery
            .next_page(cursor.as_deref())
            .await
            .map_err(|e| CatalogError::from(filesquid_api::canonical::CanonicalError::from(e)))?;
        for obj_root in page.roots {
            if let Some(id) = obj_root.strip_prefix("files/") {
                targets.entry(id.to_string()).or_insert(obj_root);
            }
        }
        cursor = page.next;
        if cursor.is_none() {
            break;
        }
    }
    if cursor.is_some() {
        return Err(failed("object discovery exceeded page limit"));
    }
    Ok(targets)
}

/// Scan every object in `index` (and tombstoned file objects) for its operation messages and
/// missed journal entries. Filesystem I/O.
async fn scan_object_history<B: StorageBackend>(
    backend: &B,
    index: &LibraryIndex,
    after_versions: &BTreeMap<String, String>,
) -> Result<(Vec<OperationRecord>, Vec<JournalEntry>), CatalogError> {
    let root = StorageRoot::open(backend)
        .await
        .map_err(|e| CatalogError::from(filesquid_api::canonical::CanonicalError::from(e)))?;
    let targets = collect_history_targets(backend, index).await?;
    let mut operations = Vec::new();
    let mut seen_ops = BTreeSet::new();
    let mut replay = Vec::new();
    for (id, obj_root) in targets {
        let object = root
            .open_object(&obj_root)
            .await
            .map_err(|e| CatalogError::from(filesquid_api::canonical::CanonicalError::from(e)))?;
        for info in version_history(object.inventory()) {
            if let Some(msg) = info.message.as_deref() {
                if let Some(rec) = parse_operation_message(msg)
                    .map_err(|e| failed(format!("invalid operation message: {e}")))?
                {
                    if seen_ops.insert(rec.operation_id.clone()) {
                        operations.push(rec);
                    }
                }
            }
        }
        let after = match after_versions.get(&id) {
            Some(v) => {
                Some(VersionNum::parse(v).map_err(|_| failed("invalid checkpoint version"))?)
            }
            None => None,
        };
        let lines = read_object_journal(backend, &object, &OwnerReadable, after.as_ref())
            .await
            .map_err(CatalogError::from)?;
        for line in &lines {
            replay.push(journal_line(line)?);
        }
    }
    Ok((operations, replay))
}

/// Write the storage-root declaration of `ocfl` unless it already has one. Filesystem I/O.
fn declare(ocfl: &FsBackend) -> Result<(), CatalogError> {
    if is_declared(ocfl)? {
        return Ok(());
    }
    drive(create_storage_root(ocfl))?.map_err(CatalogError::from)
}

/// Whether the storage root's declaration exists in `ocfl`. Filesystem I/O.
fn is_declared(ocfl: &FsBackend) -> Result<bool, CatalogError> {
    let name =
        filesquid_ocfl::Declaration::storage_root(filesquid_ocfl::SpecVersion::V1_1).file_name();
    let key = StorageKey::new(&name).map_err(unavailable("OCFL root"))?;
    drive(ocfl.exists(&key))?.map_err(unavailable("OCFL root"))
}

/// Decode one journal line, redacted. Pure apart from stdout warning on unreadable line.
fn journal_line(line: &str) -> Result<JournalEntry, CatalogError> {
    serde_json::from_str::<JournalEntry>(line)
        .map(JournalEntry::redacted)
        .map_err(|_| {
            tracing::warn!(
                target: super::LOG_TARGET,
                operation = super::reconcile::RECONCILE_OPERATION,
                error_code = "journal_line_unreadable",
                "a commit's journal line is unreadable; the catalog is not reconciled"
            );
            failed("journal_line_unreadable: a commit's journal line is unreadable")
        })
}

/// Run a backend future that never waits (the filesystem backend's futures complete at once).
pub(crate) fn drive<F: std::future::Future>(future: F) -> Result<F::Output, CatalogError> {
    complete_immediately(future).map_err(|_| failed("a storage future did not complete"))
}

/// Create `dir` if missing and make it owner-only (0700) on Unix, refusing symlinks or
/// paths resolving outside `root`. Filesystem I/O; errors name no path.
fn create_owner_dir(root: &Path, dir: &Path) -> Result<(), CatalogError> {
    let unavailable =
        |e: std::io::Error| CatalogError::Unavailable(format!("library directory: {e}"));
    if dir
        .symlink_metadata()
        .is_ok_and(|m| m.file_type().is_symlink())
    {
        return Err(failed("a library directory is a symbolic link"));
    }
    std::fs::create_dir_all(dir).map_err(unavailable)?;
    let resolved = std::fs::canonicalize(dir).map_err(unavailable)?;
    let parent = std::fs::canonicalize(root).map_err(unavailable)?;
    if resolved.parent() != Some(parent.as_path()) {
        return Err(failed(
            "a library directory resolves outside the catalog directory",
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&resolved, std::fs::Permissions::from_mode(0o700))
            .map_err(unavailable)?;
    }
    Ok(())
}
