//! The per-library SQLite catalog index (Tasks DE-0.2, DE-1.7): the desktop's native storage
//! behind the `filesquid_api::library::LibraryCatalog` port
//! ([ADR 005](../../../../../../resources/architecture/005-sqlite-local-postgres-hosted.md),
//! [ADR 030](../../../../../../resources/architecture/030-filesquid-api-and-transports.md),
//! [ADR 041](../../../../../../resources/architecture/041-owner-folder-libraries-and-home-collections.md)).
//!
//! Every library lives in a folder the owner chose; the catalog directory keeps only each
//! library's rebuildable index. A library is served once the host attaches its folder
//! ([`SqliteCatalog::attach`]): its index is opened, created or rebuilt from the folder's
//! collection snapshot when it is missing, was built from another copy of the folder or is
//! behind the snapshot head, and a folder without a snapshot gets its library entity. A
//! library command never creates a library: that is the library routes' create in a chosen
//! folder (API-S-025), so a `CreateLibrary` commit is refused. Imports register each file in
//! its home collection at its collection logical path ([`SqliteCatalog::register_file`]), and
//! the navigation and listing routes read the folders and files of a collection from the
//! index ([`SqliteCatalog::subfolders`], [`SqliteCatalog::scope_entries`]).
//!
//! `filesquid-api` decides what a library command or query means ([`LibraryService`]); this
//! module only stores it. Each library has its own SQLite file, `<root>/<library-id>.sqlite`
//! (the identifier is a canonical UUID v4, so it never names another path), opened in WAL
//! mode with foreign keys on and an owner-only file mode. A commit runs in one transaction of
//! that file: the stored receipt of its operation ID is answered first (looked up in every
//! library), then the create or revision rule, every change, the new revision, the receipt,
//! the removal of the operation's pending intent and its journal entry (into the file's
//! journal outbox). A commit with no change stores nothing but the removal of its pending
//! intent: no receipt, no journal entry and no new revision; an index refresh
//! ([`SqliteCatalog::index_files`], [`SqliteCatalog::index_folders`]) that changes nothing
//! likewise publishes no version and stores no journal entry. The outbox is then forwarded
//! to the host's activity journal store; what the store refuses is forwarded later, so
//! nothing is dropped.
//!
//! The catalog is an index, never the only copy of accepted data: committed state is
//! canonical in the library's OCFL objects in its folder, and the catalog is rebuilt from
//! them (DE-0.3, DE-1.7). Copying a live catalog file is not a supported backup; [`SqliteCatalog::backup`]
//! writes a consistent copy with SQLite's `VACUUM INTO`. No method answers a filesystem path
//! or SQL to the API, and no error it returns names a path.
//!
//! [`LibraryService`]: filesquid_api::library::LibraryService

mod apply_aggregate;
mod attach;
mod canonical;
mod history;
mod home;
mod index_db;
mod intent;
mod outbox;
mod placement;
mod provenance;
mod purge;
mod reconcile;
mod register;
mod rows;
mod schema;
mod write;

pub use attach::{AttachReport, LibraryFolder, DEFAULT_LIBRARY_NAME, ENTITY_RENAME_OPERATION};
pub use canonical::{LAYOUT_UNSUPPORTED_DETAIL, WORK_DIR_SUFFIX};
pub use intent::{intent_entry, ObjectExpectation, PendingIntent, INTENT_RECORDED_OPERATION};
pub use provenance::{CatalogRoots, HostRoots, LibraryBackfill, MAX_BACKFILL_RUNS};
pub use purge::PurgeStep;
pub use reconcile::RECONCILE_OPERATION;
pub use register::{RegisterFile, Registration, REGISTER_OPERATION};

use filesquid_api::canonical::aggregate::library_aggregate_id;
use filesquid_api::canonical::hierarchy::LibraryIndex;
use filesquid_api::canonical::profile::ItemRecord;
use filesquid_api::canonical::refusal::{Attempt, Guard};
use filesquid_api::canonical::{operation_kind, OperationRecord};
use filesquid_api::history::ProvenanceContext;
use filesquid_api::journal::{JournalEntry, JournalStore, Level, Outcome};
use filesquid_api::journal_writer::JournalSender;
use filesquid_api::library::mint_uuid_v4;
use filesquid_api::library::{
    CatalogCommit, CatalogError, CommitReceipt, FileEntry, FileListing, Keyed, LibraryCatalog,
    LibraryRecord, LibraryState, PageKey,
};
use filesquid_api::operation::OperationId;
use filesquid_core::{
    Collection, CollectionId, File, FileId, Folder, FolderId, LibraryId, RepositoryId,
    VirtualCollection, VirtualCollectionId,
};
use filesquid_metadata::aggregate::{AggregateRecord, TYPE_FOLDER};
use filesquid_metadata::store::ocfl::CommitOptions;
use rows::sql;
use rusqlite::Connection;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

/// Directory of the library catalogs inside a host's data directory.
pub const CATALOG_DIR: &str = "libraries";

/// File extension of a library's catalog file (`<library-id>.sqlite`).
pub const CATALOG_FILE_EXTENSION: &str = "sqlite";

/// Version of the catalog schema this host writes (`PRAGMA user_version`). A file with a
/// newer version is refused rather than misread.
pub const CATALOG_SCHEMA_VERSION: i64 = 6;

/// Most library catalogs one catalog directory may hold; opening more fails (AGENTS.md §22).
pub const MAX_LIBRARIES: usize = 256;

/// `tracing` target of the catalog's stdout diagnostics.
const LOG_TARGET: &str = "filesquid::catalog";

/// A [`CatalogError::Failed`] with `detail` (stdout only; never a path).
pub(crate) fn failed(detail: impl Into<String>) -> CatalogError {
    CatalogError::Failed(detail.into())
}

/// The journal error code of a catalog failure. Pure.
fn error_code(err: &CatalogError) -> &'static str {
    match err {
        CatalogError::Conflict => "conflict",
        CatalogError::Unavailable(_) => "unavailable",
        CatalogError::Failed(_) => "internal",
    }
}

/// Where a commit can be stopped as a crash would stop it: just before the snapshot version
/// is published, and just after. The host runs with no probe ([`NoProbe`]); crash-injection
/// tests return an error from one stop, which ends the commit there with nothing more
/// written, and then reopen the catalog files as a restarted process would.
pub trait CommitProbe: Send + Sync {
    /// Called once the intent is durable, before any OCFL byte of the object versions is
    /// written.
    ///
    /// # Errors
    /// An error stops the commit here.
    fn before_snapshot(&self, operation_id: &str) -> Result<(), CatalogError> {
        let _ = operation_id;
        Ok(())
    }

    /// Called after the OCFL object versions are committed, before the derived snapshot
    /// shards under `extensions/filesquid-snapshot/` are rewritten (Task DE-1.10, DE-S-010).
    ///
    /// # Errors
    /// An error stops the commit here, leaving the intent pending for resume at next open.
    fn between_objects_and_snapshot(&self, operation_id: &str) -> Result<(), CatalogError> {
        let _ = operation_id;
        Ok(())
    }

    /// Called once the derived snapshot is updated, before the catalog transaction commits.
    ///
    /// # Errors
    /// An error stops the commit here.
    fn after_snapshot(&self, operation_id: &str) -> Result<(), CatalogError> {
        let _ = operation_id;
        Ok(())
    }
}

/// The host's probe: it never stops a commit.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoProbe;

impl CommitProbe for NoProbe {}

/// One attached library: its catalog file, its canonical OCFL storage in the owner's folder
/// and the identity of that folder.
struct OpenLibrary {
    id: LibraryId,
    conn: Connection,
    canonical: canonical::CanonicalRoot,
    identity: String,
}

/// The library catalogs of one catalog directory, one SQLite file per library. One mutex
/// serialises every read and commit, so a commit's receipt check across libraries and its
/// transaction see the same state.
pub struct SqliteCatalog {
    root: PathBuf,
    journal: Arc<dyn JournalStore>,
    probe: Arc<dyn CommitProbe>,
    provenance: Option<ProvenanceContext>,
    failures: Option<JournalSender>,
    libraries: Mutex<BTreeMap<String, OpenLibrary>>,
    /// Where expired files' object work stops as a crash would (crash-recovery tests only;
    /// `None` in every host).
    purge_stop: Mutex<Option<PurgeStep>>,
}

impl std::fmt::Debug for SqliteCatalog {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SqliteCatalog").finish_non_exhaustive()
    }
}

impl SqliteCatalog {
    /// Open the catalog directory `root` (created owner-only if missing) serving no library
    /// yet: each library is served once the host attaches the folder the owner chose for it
    /// ([`Self::attach`]). Journal entries a crash left in the outboxes of the catalog files
    /// already in `root` are forwarded to `journal`, the host's activity journal store, now
    /// (a file that cannot be opened keeps them for its library's attach). A retired in-app
    /// OCFL root (`<library-id>.ocfl/`) in `root` is never opened. Filesystem and database
    /// I/O.
    ///
    /// # Errors
    /// [`CatalogError::Unavailable`] when the directory cannot be created or read;
    /// [`CatalogError::Failed`] when it holds more than [`MAX_LIBRARIES`] catalogs.
    pub fn open(root: &Path, journal: Arc<dyn JournalStore>) -> Result<Self, CatalogError> {
        Self::open_with_probe(root, journal, Arc::new(NoProbe))
    }

    /// [`Self::open`] with a probe that can stop commits as a crash would (crash-injection
    /// tests). Filesystem and database I/O.
    ///
    /// # Errors
    /// As [`Self::open`].
    pub fn open_with_probe(
        root: &Path,
        journal: Arc<dyn JournalStore>,
        probe: Arc<dyn CommitProbe>,
    ) -> Result<Self, CatalogError> {
        create_root(root)?;
        let catalog = Self {
            root: root.to_path_buf(),
            journal,
            probe,
            provenance: None,
            failures: None,
            libraries: Mutex::new(BTreeMap::new()),
            purge_stop: Mutex::new(None),
        };
        catalog.forward_existing()?;
        Ok(catalog)
    }

    /// The same catalog recording the PROV-O history of every commit it publishes (Task
    /// DE-0.10): each snapshot version names `context`'s installation as its OCFL `user` and
    /// carries the operation's PROV-O record and journal entries, whose IDs the host journal
    /// allocates before the commit. Without it, versions still name their operation and kind,
    /// and the outbox still stores the `ocfl.commit` entry linked to each version.
    #[must_use]
    pub fn with_provenance(mut self, context: ProvenanceContext) -> Self {
        self.provenance = Some(context);
        self
    }

    /// The same catalog journaling the refusals that come before any library is open (an
    /// unknown library, a poisoned lock), which have no outbox to hold them, through
    /// `failures`: the host's bounded journal queue, whose producers wait and whose entries
    /// are never dropped. Without it, such a refusal is appended straight to the journal
    /// store, and one the store refuses is reported on stdout only.
    #[must_use]
    pub fn with_failure_journal(mut self, failures: JournalSender) -> Self {
        self.failures = Some(failures);
        self
    }

    /// Store `files` in `library_id`'s catalog as file objects in the aggregate layout,
    /// syncing the derived snapshot and storing `journal` in the same transaction. A refresh
    /// that changes nothing publishes no version and stores no journal entry. Database and
    /// filesystem I/O.
    pub fn index_files(
        &self,
        library_id: &LibraryId,
        files: &[(File, i64)],
        journal: JournalEntry,
    ) -> Result<(), CatalogError> {
        let refused = |err| self.journal_refused_refresh(library_id, &journal, err);
        let mut libraries = self.lock().map_err(refused)?;
        let library = open_library_mut(&mut libraries, library_id).map_err(refused)?;
        let res = self.index_files_in(library, library_id, files, &journal);
        if let Err(err) = &res {
            journal_failed_refresh(&mut library.conn, library_id, &journal, err);
        }
        self.forward_logged(&library.conn);
        res
    }

    /// Commit one refreshed item into OCFL and collect its published journal entries.
    #[allow(clippy::too_many_arguments)]
    fn commit_refresh_item(
        &self,
        library: &OpenLibrary,
        index: &mut LibraryIndex,
        item: &ItemRecord,
        op_id: &str,
        journal: &JournalEntry,
        guard: &Guard<'_>,
        entries: &mut Vec<JournalEntry>,
    ) -> Result<bool, CatalogError> {
        let op_rec = OperationRecord {
            operation_id: op_id.to_string(),
            kind: Some(operation_kind(&journal.operation).as_str().to_string()),
            revision: apply_aggregate::next_version_label(index, item.id()),
            created_id: None,
            deletion: None,
        };
        let plan = history::plan_commit(self.history().as_ref(), &op_rec, journal);
        let meta = plan.meta();
        let options = CommitOptions {
            user: meta.user,
            message: meta.message,
            bound: plan.bound(),
        };
        let receipt =
            library
                .canonical
                .commit_item(index, item, &options, guard, journal.time_ms)?;
        if let Some(ref r) = receipt {
            entries.extend(plan.published(r));
        }
        Ok(receipt.is_some())
    }

    /// Sync the derived snapshot and commit SQLite index + outbox for a refresh.
    #[allow(clippy::too_many_arguments)]
    fn finish_refresh(
        &self,
        library: &mut OpenLibrary,
        library_id: &LibraryId,
        index: &LibraryIndex,
        changed: &BTreeSet<String>,
        op_id: &str,
        entries: &[JournalEntry],
        guard: &Guard<'_>,
        now_ms: i64,
    ) -> Result<(), CatalogError> {
        self.probe.between_objects_and_snapshot(op_id)?;
        library
            .canonical
            .sync_snapshot(index, changed, guard, now_ms)?;
        let tx = library.conn.transaction().map_err(sql)?;
        write::sync_index_tables(&tx, library_id, index)?;
        for entry in entries {
            outbox::push(&tx, entry)?;
        }
        tx.commit().map_err(sql)
    }

    /// Commit `files` into `library`'s OCFL storage, sync derived snapshot, and update SQLite.
    fn index_files_in(
        &self,
        library: &mut OpenLibrary,
        library_id: &LibraryId,
        files: &[(File, i64)],
        journal: &JournalEntry,
    ) -> Result<(), CatalogError> {
        for (file, _) in files {
            apply_aggregate::same_library(library_id, file.library_id())?;
        }
        let mut index = index_db::load_library_index(&library.conn, library_id)?;
        let op_id = op_id_of(journal)?;
        let sink = attach::StoreRefusalSink(self.journal.as_ref());
        let elsewhere = |_: &str| false;
        let guard = Guard {
            attempt: Attempt {
                operation: &journal.operation,
                operation_id: &op_id,
                actor: &journal.actor,
            },
            journal: &sink,
            elsewhere: &elsewhere,
        };
        let mut changed = BTreeSet::new();
        let mut entries = Vec::new();
        for (file, order) in files {
            let parent = file.home_collection_id().as_str();
            let order_key = (*order >= 0).then(|| format!("{order:020}"));
            let already = index
                .get(file.id().as_str())
                .is_some_and(|e| e.parent_id.as_deref() == Some(parent) && e.order == order_key);
            if already {
                continue;
            }
            let mut rec =
                apply_aggregate::load_or_init_file_record(&library.canonical, &index, file.id())?;
            rec.item_mut()
                .set_parent_id(Some(parent))
                .map_err(|_| failed("invalid parent_id"))?;
            rec.item_mut()
                .set_order_key(order_key.as_deref())
                .map_err(|_| failed("invalid order_key"))?;
            let item = ItemRecord::File {
                id: file.id().as_str().to_string(),
                record: rec,
            };
            self.commit_refresh_item(
                library,
                &mut index,
                &item,
                &op_id,
                journal,
                &guard,
                &mut entries,
            )?;
            changed.insert(file.id().as_str().to_string());
        }
        if changed.is_empty() {
            return Ok(());
        }
        self.finish_refresh(
            library,
            library_id,
            &index,
            &changed,
            &op_id,
            &entries,
            &guard,
            journal.time_ms,
        )
    }

    /// Remove the pending intent of `operation_id` from `library_id`'s catalog. Database I/O.
    pub fn clear_intent(
        &self,
        library_id: &LibraryId,
        operation_id: &OperationId,
    ) -> Result<(), CatalogError> {
        let libraries = self.lock()?;
        intent::discard(
            &open_library(&libraries, library_id)?.conn,
            operation_id.as_str(),
        )
    }

    /// Store `folders` as `folder` aggregate objects in `library_id`'s catalog with
    /// `journal` in the same transaction. Database and filesystem I/O.
    pub fn index_folders(
        &self,
        library_id: &LibraryId,
        folders: &[Folder],
        journal: JournalEntry,
    ) -> Result<(), CatalogError> {
        let refused = |err| self.journal_refused_refresh(library_id, &journal, err);
        let mut libraries = self.lock().map_err(refused)?;
        let library = open_library_mut(&mut libraries, library_id).map_err(refused)?;
        let res = self.index_folders_in(library, library_id, folders, &journal);
        if let Err(err) = &res {
            journal_failed_refresh(&mut library.conn, library_id, &journal, err);
        }
        self.forward_logged(&library.conn);
        res
    }

    /// Validate and build every changed folder's [`AggregateRecord`] before any OCFL commit.
    fn prepare_folder_records(
        canonical: &canonical::CanonicalRoot,
        index: &LibraryIndex,
        folders: &[Folder],
    ) -> Result<Vec<(String, AggregateRecord)>, CatalogError> {
        let mut prepared = Vec::new();
        for folder in folders {
            let parent = folder.parent_id().map(|p| p.as_str());
            let order_key =
                (folder.order_key() >= 0).then(|| format!("{:020}", folder.order_key()));
            let already = index.get(folder.id().as_str()).is_some_and(|e| {
                e.name == folder.name() && e.parent_id.as_deref() == parent && e.order == order_key
            });
            if already {
                continue;
            }
            let mut rec = match canonical.read_aggregate(folder.id().as_str())? {
                Some(mut existing) if existing.kind() == TYPE_FOLDER => {
                    existing
                        .set_title(folder.name())
                        .map_err(|_| failed("invalid folder title"))?;
                    existing
                }
                Some(_) => {
                    return Err(failed("aggregate ID belongs to a non-folder aggregate"));
                }
                None => AggregateRecord::new(folder.id().as_str(), TYPE_FOLDER, folder.name())
                    .map_err(|_| failed("invalid folder aggregate"))?,
            };
            rec.item_mut()
                .set_parent_id(parent)
                .map_err(|_| failed("invalid folder parent_id"))?;
            rec.item_mut()
                .set_order_key(order_key.as_deref())
                .map_err(|_| failed("invalid folder order_key"))?;
            prepared.push((folder.id().as_str().to_string(), rec));
        }
        Ok(prepared)
    }

    /// Commit `folders` into `library`'s OCFL storage, sync derived snapshot, and update SQLite.
    fn index_folders_in(
        &self,
        library: &mut OpenLibrary,
        library_id: &LibraryId,
        folders: &[Folder],
        journal: &JournalEntry,
    ) -> Result<(), CatalogError> {
        for folder in folders {
            apply_aggregate::same_library(library_id, folder.library_id())?;
        }
        let mut index = index_db::load_library_index(&library.conn, library_id)?;
        let prepared = Self::prepare_folder_records(&library.canonical, &index, folders)?;
        if prepared.is_empty() {
            return Ok(());
        }
        let op_id = op_id_of(journal)?;
        let sink = attach::StoreRefusalSink(self.journal.as_ref());
        let elsewhere = |_: &str| false;
        let guard = Guard {
            attempt: Attempt {
                operation: &journal.operation,
                operation_id: &op_id,
                actor: &journal.actor,
            },
            journal: &sink,
            elsewhere: &elsewhere,
        };
        let mut changed = BTreeSet::new();
        let mut entries = Vec::new();
        for (id, rec) in prepared {
            let item = ItemRecord::Aggregate(rec);
            self.commit_refresh_item(
                library,
                &mut index,
                &item,
                &op_id,
                journal,
                &guard,
                &mut entries,
            )?;
            changed.insert(id);
        }
        self.finish_refresh(
            library,
            library_id,
            &index,
            &changed,
            &op_id,
            &entries,
            &guard,
            journal.time_ms,
        )
    }

    /// Record `intent` in its library's catalog before canonical work starts; the commit of
    /// its operation ID removes it. An intent whose operation is already committed (its
    /// receipt is stored) is not stored, so no later commit is needed to clear it.
    /// Database I/O.
    ///
    /// # Errors
    /// [`CatalogError::Failed`] for an unknown library or a database failure.
    pub fn record_intent(&self, intent: &PendingIntent) -> Result<(), CatalogError> {
        let libraries = self.lock()?;
        let library = open_library(&libraries, &intent.library_id)?;
        let committed = rows::receipt(
            &library.conn,
            &intent.library_id,
            intent.operation_id.as_str(),
        )?;
        if committed.is_some() {
            return Ok(());
        }
        intent::record(&library.conn, intent)
    }

    /// The oldest `limit` pending intents of `library_id` (work a crash left to reconcile).
    /// Database I/O.
    ///
    /// # Errors
    /// [`CatalogError::Failed`] for an unknown library or a database failure.
    pub fn pending_intents(
        &self,
        library_id: &LibraryId,
        limit: usize,
    ) -> Result<Vec<PendingIntent>, CatalogError> {
        let libraries = self.lock()?;
        intent::list(
            &open_library(&libraries, library_id)?.conn,
            library_id,
            limit,
        )
    }

    /// Number of journal entries of `library_id` not yet in the host journal. Database I/O.
    ///
    /// # Errors
    /// [`CatalogError::Failed`] for an unknown library or a database failure.
    pub fn outbox_len(&self, library_id: &LibraryId) -> Result<u64, CatalogError> {
        let libraries = self.lock()?;
        outbox::len(&open_library(&libraries, library_id)?.conn)
    }

    /// Write a consistent copy of `library_id`'s catalog to `dest` with SQLite's
    /// `VACUUM INTO` (the supported backup; a live-file copy is not) and journal it as
    /// `library.catalog.backup`. `dest` must not exist or be empty; it is created owner-only.
    /// Filesystem and database I/O.
    ///
    /// # Errors
    /// [`CatalogError::Failed`] for an unknown library, a non-empty destination or a failed
    /// copy (journaled as `failed`; a destination this call created is removed).
    pub fn backup(&self, library_id: &LibraryId, dest: &Path) -> Result<(), CatalogError> {
        let mut libraries = self.lock()?;
        let library = open_library_mut(&mut libraries, library_id)?;
        let result = vacuum_into(&library.conn, dest);
        let entry = match &result {
            Ok(()) => JournalEntry::new("library.catalog.backup", Outcome::Succeeded),
            Err(err) => JournalEntry::new("library.catalog.backup", Outcome::Failed)
                .error_code(error_code(err)),
        };
        journal_alone(&mut library.conn, &entry.target(library_id.as_str()))?;
        self.forward_logged(&library.conn);
        result
    }

    /// The name of the attached library `library_id`, from its index: the name its snapshot's
    /// library entity carries and its navigation node shows (API-S-038). Database I/O.
    ///
    /// # Errors
    /// [`CatalogError::Failed`] for a library that is not attached, an index without a
    /// library row or a database failure.
    pub fn library_name(&self, library_id: &LibraryId) -> Result<String, CatalogError> {
        let libraries = self.lock()?;
        let library = open_library(&libraries, library_id)?;
        rows::library(&library.conn)?
            .map(|(record, _, _)| record.name)
            .ok_or_else(|| failed("unknown library"))
    }

    /// Rename the attached library `library_id` to `name` in its `library` aggregate object,
    /// derived snapshot and SQLite index, journaled as [`ENTITY_RENAME_OPERATION`]. A rename
    /// to the name the library already has publishes no version and journals nothing.
    pub fn rename_library(
        &self,
        library_id: &LibraryId,
        name: &str,
        actor: &str,
    ) -> Result<(), CatalogError> {
        let journal = JournalEntry::new(ENTITY_RENAME_OPERATION, Outcome::Succeeded)
            .actor(actor)
            .target(library_id.as_str());
        let refused = |err| self.journal_refused_refresh(library_id, &journal, err);
        let mut libraries = self.lock().map_err(refused)?;
        let library = open_library_mut(&mut libraries, library_id).map_err(refused)?;
        let res = self.rename_library_in(library, library_id, name, &journal);
        if let Err(err) = &res {
            journal_failed_refresh(&mut library.conn, library_id, &journal, err);
        }
        self.forward_logged(&library.conn);
        res
    }

    /// Commit the renamed `library` aggregate, sync derived snapshot, and update SQLite.
    fn rename_library_in(
        &self,
        library: &mut OpenLibrary,
        library_id: &LibraryId,
        name: &str,
        journal: &JournalEntry,
    ) -> Result<(), CatalogError> {
        let lib_uuid = library_aggregate_id(library_id);
        let Some(mut rec) = library.canonical.read_aggregate(lib_uuid)? else {
            return Err(failed("library aggregate missing"));
        };
        if rec.title() == name {
            return Ok(());
        }
        rec.set_title(name)
            .map_err(|_| failed("invalid library name"))?;
        let mut index = index_db::load_library_index(&library.conn, library_id)?;
        let op_id = op_id_of(journal)?;
        let sink = attach::StoreRefusalSink(self.journal.as_ref());
        let elsewhere = |_: &str| false;
        let guard = Guard {
            attempt: Attempt {
                operation: &journal.operation,
                operation_id: &op_id,
                actor: &journal.actor,
            },
            journal: &sink,
            elsewhere: &elsewhere,
        };
        let op_rec = OperationRecord {
            operation_id: op_id.clone(),
            kind: Some(operation_kind(&journal.operation).as_str().to_string()),
            revision: "v1".to_string(),
            created_id: None,
            deletion: None,
        };
        let plan = history::plan_commit(self.history().as_ref(), &op_rec, journal);
        let meta = plan.meta();
        let options = CommitOptions {
            user: meta.user,
            message: meta.message,
            bound: plan.bound(),
        };
        let receipt = library.canonical.commit_item(
            &mut index,
            &ItemRecord::Aggregate(rec),
            &options,
            &guard,
            journal.time_ms,
        )?;
        let mut changed = BTreeSet::new();
        changed.insert(lib_uuid.to_string());
        library
            .canonical
            .sync_snapshot(&index, &changed, &guard, journal.time_ms)?;
        let entries = match &receipt {
            Some(r) => plan.published(r),
            None => plan.unpublished(),
        };
        let tx = library.conn.transaction().map_err(sql)?;
        write::sync_index_tables(&tx, library_id, &index)?;
        for entry in &entries {
            outbox::push(&tx, entry)?;
        }
        tx.commit().map_err(sql)
    }

    /// Journal the `failed` entry of an index refresh of `library_id` that was refused before
    /// its library was open (no outbox to hold it), and answer `err`: through the host's
    /// bounded failure queue ([`Self::with_failure_journal`]; it blocks while the queue is
    /// full and never drops), or, without one, straight to the journal store, logging to
    /// stdout an entry the store refuses. Journal-queue or journal-store I/O.
    fn journal_refused_refresh(
        &self,
        library_id: &LibraryId,
        journal: &JournalEntry,
        err: CatalogError,
    ) -> CatalogError {
        let entry = failed_refresh(library_id, journal, &err);
        if let Some(failures) = &self.failures {
            failures.send(entry);
            return err;
        }
        if let Err(store) = self.journal.append(&[entry]) {
            tracing::warn!(
                target: LOG_TARGET,
                operation = %journal.operation,
                error = ?store,
                "the refusal of an index refresh could not be journaled"
            );
        }
        err
    }

    /// Forward the outbox of every catalog file already in the catalog directory (at open),
    /// at most [`MAX_LIBRARIES`]. Filesystem, database and journal-store I/O.
    fn forward_existing(&self) -> Result<(), CatalogError> {
        let ids = library_ids(&self.root)?;
        if ids.len() > MAX_LIBRARIES {
            return Err(failed(format!(
                "catalog directory holds more than {MAX_LIBRARIES} libraries"
            )));
        }
        for id in ids.values() {
            match schema::open_catalog_db(&schema::file_path(&self.root, id)?) {
                Ok(conn) => self.forward_logged(&conn),
                Err(err) => tracing::warn!(
                    target: LOG_TARGET,
                    operation = "library.catalog.journal_forward",
                    error_code = error_code(&err),
                    "a catalog's journal outbox waits for its library to be attached"
                ),
            }
        }
        Ok(())
    }

    /// Forward `conn`'s outbox to the host journal.
    fn forward_logged(&self, conn: &Connection) {
        if let Err(err) = outbox::forward(conn, self.journal.as_ref()) {
            tracing::warn!(
                target: LOG_TARGET,
                operation = "library.catalog.journal_forward",
                error_code = error_code(&err),
                "journal outbox kept for the next forward"
            );
        }
    }

    /// The canonical side of a commit to `root`, with this catalog's probe.
    fn canonical<'a>(&'a self, root: &'a canonical::CanonicalRoot) -> write::Canonical<'a> {
        write::Canonical {
            root,
            probe: self.probe.as_ref(),
            history: self.history(),
            journal: self.journal.as_ref(),
        }
    }

    /// Who records this catalog's commits, when the host configured provenance.
    fn history(&self) -> Option<history::History<'_>> {
        self.provenance.as_ref().map(|context| history::History {
            context,
            journal: self.journal.as_ref(),
        })
    }

    /// Lock the open libraries, mapping a poisoned lock to a store failure.
    fn lock(&self) -> Result<MutexGuard<'_, BTreeMap<String, OpenLibrary>>, CatalogError> {
        self.libraries
            .lock()
            .map_err(|_| failed("library catalog lock poisoned"))
    }

    /// The first `Some` that `read` answers over the open libraries, for lookups by an
    /// identifier that does not name its library. Bounded by [`MAX_LIBRARIES`]. Database I/O.
    fn find<T>(
        &self,
        read: impl Fn(&LibraryId, &Connection) -> Result<Option<T>, CatalogError>,
    ) -> Result<Option<T>, CatalogError> {
        let libraries = self.lock()?;
        find_in(&libraries, read)
    }
}

/// The first `Some` that `read` answers over `libraries`. Database I/O.
fn find_in<T>(
    libraries: &BTreeMap<String, OpenLibrary>,
    read: impl Fn(&LibraryId, &Connection) -> Result<Option<T>, CatalogError>,
) -> Result<Option<T>, CatalogError> {
    for library in libraries.values() {
        if let Some(found) = read(&library.id, &library.conn)? {
            return Ok(Some(found));
        }
    }
    Ok(None)
}

/// The open library `library_id`.
fn open_library<'a>(
    libraries: &'a BTreeMap<String, OpenLibrary>,
    library_id: &LibraryId,
) -> Result<&'a OpenLibrary, CatalogError> {
    libraries
        .get(library_id.as_str())
        .ok_or_else(|| failed("unknown library"))
}

/// The open library `library_id`, mutably (for a transaction).
fn open_library_mut<'a>(
    libraries: &'a mut BTreeMap<String, OpenLibrary>,
    library_id: &LibraryId,
) -> Result<&'a mut OpenLibrary, CatalogError> {
    libraries
        .get_mut(library_id.as_str())
        .ok_or_else(|| failed("unknown library"))
}

/// Extract the operation ID from `journal`, or mint a fresh UUID v4.
fn op_id_of(journal: &JournalEntry) -> Result<String, CatalogError> {
    match &journal.operation_id {
        Some(named) => Ok(named.clone()),
        None => mint_uuid_v4()
            .map_err(|_| CatalogError::Unavailable("random source unavailable".into())),
    }
}

/// The `failed` journal entry of the index refresh `journal` of `library_id` that stopped
/// with `err`: same operation, actor and time, targeting the library, with the error's code.
/// Pure.
fn failed_refresh(
    library_id: &LibraryId,
    journal: &JournalEntry,
    err: &CatalogError,
) -> JournalEntry {
    let level = match err {
        CatalogError::Conflict => Level::Warn,
        CatalogError::Unavailable(_) | CatalogError::Failed(_) => Level::Error,
    };
    JournalEntry::new(journal.operation.clone(), Outcome::Failed)
        .actor(journal.actor.clone())
        .at_ms(journal.time_ms)
        .level(level)
        .error_code(error_code(err))
        .target(library_id.as_str())
}

/// Push the `failed` entry of the index refresh `journal` of `library_id` into `conn`'s outbox; when even
/// that fails, log it to stdout (the refresh's own error is still returned). Database I/O.
fn journal_failed_refresh(
    conn: &mut Connection,
    library_id: &LibraryId,
    journal: &JournalEntry,
    err: &CatalogError,
) {
    if let Err(store) = journal_alone(conn, &failed_refresh(library_id, journal, err)) {
        tracing::warn!(
            target: LOG_TARGET,
            operation = %journal.operation,
            error_code = error_code(&store),
            "the failure of an index refresh could not be journaled"
        );
    }
}

/// Push `entry` into `conn`'s outbox in a transaction of its own. Database I/O.
fn journal_alone(conn: &mut Connection, entry: &JournalEntry) -> Result<(), CatalogError> {
    let tx = conn.transaction().map_err(sql)?;
    outbox::push(&tx, entry)?;
    tx.commit().map_err(sql)
}

/// Create the catalog directory `root` if missing and make it owner-only (0700) on Unix.
/// Filesystem I/O; the error names no path.
fn create_root(root: &Path) -> Result<(), CatalogError> {
    let unavailable =
        |e: std::io::Error| CatalogError::Unavailable(format!("catalog directory: {e}"));
    std::fs::create_dir_all(root).map_err(unavailable)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(root, std::fs::Permissions::from_mode(0o700))
            .map_err(unavailable)?;
    }
    Ok(())
}

/// Reconcile the catalog in `conn` with the file and aggregate objects of `canonical`
/// after a provenance backfill commit. Filesystem and database I/O.
fn reconcile_library(
    conn: &mut Connection,
    canonical: &canonical::CanonicalRoot,
    id: &LibraryId,
) -> Result<Option<u64>, CatalogError> {
    let read = canonical.read_objects()?;
    if read.index.is_empty() || reconcile::index_matches(conn, &read)? {
        return Ok(None);
    }
    let repo = rows::library(conn)?
        .map(|(rec, _, _)| rec.library.repository_id().clone())
        .unwrap_or_else(|| RepositoryId::new("desktop").expect("repo"));
    let after = reconcile::load_object_versions(conn)?;
    let (operations, replay) = canonical.read_operations_and_journal(&read.index, &after)?;
    let unregistered = reconcile::reconcile(conn, id, &repo, &read, &operations, &replay)?;
    Ok(Some(unregistered))
}

/// Whether the catalog file named after `id` holds the row of another library (a renamed or
/// copied file); it is then never served or changed under the wrong identifier, and a
/// warning is logged. Database I/O.
fn names_other_library(conn: &Connection, id: &LibraryId) -> Result<bool, CatalogError> {
    let Some((record, _, _)) = rows::library(conn)? else {
        return Ok(false);
    };
    if record.library.id() == id {
        return Ok(false);
    }
    tracing::warn!(
        target: LOG_TARGET,
        operation = "library.catalog.open",
        error_code = "conflict",
        "a catalog file names another library; it is not served"
    );
    Ok(true)
}

/// The libraries that have a catalog file in `root`, by identifier. Other names, a retired
/// in-app OCFL root among them, are ignored. Filesystem I/O.
fn library_ids(root: &Path) -> Result<BTreeMap<String, LibraryId>, CatalogError> {
    let unavailable =
        |e: std::io::Error| CatalogError::Unavailable(format!("read catalog directory: {e}"));
    let mut ids = BTreeMap::new();
    for entry in std::fs::read_dir(root).map_err(unavailable)? {
        let name = entry.map_err(unavailable)?.file_name();
        let name = name.to_string_lossy();
        if let Some(id) = schema::library_of(&name) {
            ids.insert(id.as_str().to_string(), id);
        }
    }
    Ok(ids)
}

/// Remove a catalog file this process created and SQLite's `-wal` and `-shm` files beside
/// it. A failure is logged to stdout (it leaves an empty catalog, which open ignores).
/// Filesystem I/O.
fn remove_catalog_file(path: &Path) {
    for suffix in ["", "-wal", "-shm"] {
        let mut name = path.as_os_str().to_owned();
        name.push(suffix);
        match std::fs::remove_file(&name) {
            Ok(()) => {}
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => tracing::warn!(
                target: LOG_TARGET,
                operation = "library.catalog.remove",
                error_kind = ?err.kind(),
                "an uncommitted catalog file could not be removed"
            ),
        }
    }
}

/// Copy `conn`'s database consistently to `dest` (`VACUUM INTO`), which must not exist or be
/// empty, through its resolved folders (the connection refuses a linked folder,
/// [`crate::owner_only::resolve_folders`]). A destination this call created is removed when
/// the copy fails. Filesystem and database I/O.
fn vacuum_into(conn: &Connection, dest: &Path) -> Result<(), CatalogError> {
    let existing = std::fs::metadata(dest).map(|m| m.len()).ok();
    if existing.is_some_and(|len| len > 0) {
        return Err(failed("backup destination is not empty"));
    }
    let dest = crate::owner_only::resolve_folders(dest)
        .map_err(|e| CatalogError::Unavailable(format!("resolve backup folder: {e}")))?;
    let dest_text = dest
        .to_str()
        .ok_or_else(|| failed("backup destination is not valid UTF-8"))?;
    crate::owner_only::create_owner_only(&dest)
        .map_err(|e| CatalogError::Unavailable(format!("create backup file: {e}")))?;
    let copied = conn
        .execute("VACUUM INTO ?1", rusqlite::params![dest_text])
        .map(drop)
        .map_err(sql);
    if copied.is_err() && existing.is_none() {
        remove_catalog_file(&dest);
    }
    copied
}

impl LibraryCatalog for SqliteCatalog {
    fn receipt(&self, operation_id: &OperationId) -> Result<Option<CommitReceipt>, CatalogError> {
        self.find(|id, conn| rows::receipt(conn, id, operation_id.as_str()))
    }

    fn library(&self, library_id: &LibraryId) -> Result<Option<LibraryState>, CatalogError> {
        let libraries = self.lock()?;
        let Some(library) = libraries.get(library_id.as_str()) else {
            return Ok(None);
        };
        let Some((record, revision, _)) = rows::library(&library.conn)? else {
            return Ok(None);
        };
        Ok(Some(LibraryState {
            record,
            revision: revision.to_string(),
            retention_days: rows::retention_days(&library.conn)?,
        }))
    }

    fn libraries(
        &self,
        repository_id: &RepositoryId,
        after: Option<&PageKey>,
        limit: usize,
    ) -> Result<Vec<Keyed<LibraryRecord>>, CatalogError> {
        let libraries = self.lock()?;
        let mut items = Vec::new();
        for library in libraries.values() {
            let Some((record, _, order)) = rows::library(&library.conn)? else {
                continue;
            };
            if record.library.repository_id() == repository_id {
                let id = library.id.as_str().to_string();
                items.push(Keyed {
                    key: PageKey { order, id },
                    item: record,
                });
            }
        }
        items.retain(|k| after.is_none_or(|a| k.key > *a));
        items.sort_by(|a, b| a.key.cmp(&b.key));
        items.truncate(limit);
        Ok(items)
    }

    fn collection(&self, collection_id: &CollectionId) -> Result<Option<Collection>, CatalogError> {
        self.find(|id, conn| rows::collection(conn, id, collection_id))
    }

    fn collections(
        &self,
        library_id: &LibraryId,
        after: Option<&PageKey>,
        limit: usize,
    ) -> Result<Vec<Keyed<Collection>>, CatalogError> {
        let libraries = self.lock()?;
        match libraries.get(library_id.as_str()) {
            Some(library) => rows::collections(&library.conn, library_id, after, limit),
            None => Ok(Vec::new()),
        }
    }

    fn virtual_collection(
        &self,
        virtual_collection_id: &VirtualCollectionId,
    ) -> Result<Option<VirtualCollection>, CatalogError> {
        self.find(|id, conn| rows::virtual_collection(conn, id, virtual_collection_id))
    }

    fn virtual_collections(
        &self,
        library_id: &LibraryId,
        after: Option<&PageKey>,
        limit: usize,
    ) -> Result<Vec<Keyed<VirtualCollection>>, CatalogError> {
        let libraries = self.lock()?;
        match libraries.get(library_id.as_str()) {
            Some(library) => rows::virtual_collections(&library.conn, library_id, after, limit),
            None => Ok(Vec::new()),
        }
    }

    fn is_virtual_member(
        &self,
        virtual_collection_id: &VirtualCollectionId,
        file_id: &FileId,
    ) -> Result<bool, CatalogError> {
        let found = self.find(|_, conn| rows::is_member(conn, virtual_collection_id, file_id))?;
        Ok(found.is_some())
    }

    fn last_member_order(
        &self,
        virtual_collection_id: &VirtualCollectionId,
    ) -> Result<Option<i64>, CatalogError> {
        self.find(|_, conn| rows::last_member_order(conn, virtual_collection_id))
    }

    fn folder(&self, folder_id: &FolderId) -> Result<Option<Folder>, CatalogError> {
        self.find(|id, conn| rows::folder(conn, id, folder_id))
    }

    fn file(&self, file_id: &FileId) -> Result<Option<FileEntry>, CatalogError> {
        self.find(|id, conn| rows::file(conn, id, file_id))
    }

    fn files(
        &self,
        listing: &FileListing,
        after: Option<&PageKey>,
        limit: usize,
    ) -> Result<Vec<Keyed<FileEntry>>, CatalogError> {
        let libraries = self.lock()?;
        match libraries.get(listing.library_id.as_str()) {
            Some(library) => rows::files(&library.conn, listing, after, limit),
            None => Ok(Vec::new()),
        }
    }

    /// Answer a stored receipt of the operation ID from any library first, then check that the
    /// library is attached, and apply the commit in one transaction of its file. A commit that
    /// creates a library is refused: a library is created only in a folder the owner chose,
    /// by the library routes (ADR 041 Decision 1).
    fn commit(&self, commit: CatalogCommit) -> Result<CommitReceipt, CatalogError> {
        let mut libraries = self.lock()?;
        let op = commit.operation_id.as_str();
        if let Some(done) = find_in(&libraries, |id, conn| rows::receipt(conn, id, op))? {
            return Ok(done);
        }
        if write::creates_library(&commit)? {
            return Err(failed(
                "library_needs_folder: a library is created in a folder the owner chose",
            ));
        }
        if !libraries.contains_key(commit.library_id.as_str()) {
            return Err(CatalogError::Conflict);
        }
        let library = open_library_mut(&mut libraries, &commit.library_id)?;
        let canonical = self.canonical(&library.canonical);
        let receipt = write::apply_commit(&mut library.conn, &commit, &canonical)
            .map_err(|stopped| stopped.error)?;
        self.forward_logged(&library.conn);
        Ok(receipt)
    }

    fn aggregate_mode(&self) -> bool {
        true
    }

    fn object_revision(
        &self,
        library_id: &LibraryId,
        object_id: &str,
    ) -> Result<Option<String>, CatalogError> {
        let libraries = self.lock()?;
        match libraries.get(library_id.as_str()) {
            Some(library) => index_db::object_revision(&library.conn, object_id),
            None => Ok(None),
        }
    }

    fn deletion_preview(
        &self,
        library_id: &LibraryId,
        aggregate_id: &str,
    ) -> Result<Option<filesquid_api::canonical::hierarchy::DeletionPreview>, CatalogError> {
        let libraries = self.lock()?;
        match libraries.get(library_id.as_str()) {
            Some(library) => index_db::deletion_preview(&library.conn, library_id, aggregate_id),
            None => Ok(None),
        }
    }

    fn is_aggregate_deleted(
        &self,
        library_id: &LibraryId,
        aggregate_id: &str,
    ) -> Result<Option<bool>, CatalogError> {
        let libraries = self.lock()?;
        match libraries.get(library_id.as_str()) {
            Some(library) => index_db::is_aggregate_deleted(&library.conn, aggregate_id),
            None => Ok(None),
        }
    }

    fn has_live_children(
        &self,
        library_id: &LibraryId,
        aggregate_id: &str,
    ) -> Result<bool, CatalogError> {
        let libraries = self.lock()?;
        match libraries.get(library_id.as_str()) {
            Some(library) => index_db::has_live_children(&library.conn, aggregate_id),
            None => Ok(false),
        }
    }
}
