//! Registering imported, uploaded and copied files in their home collection in the aggregate
//! layout (Task DE-1.10; DE-S-009, DE-S-010, DE-S-018, DE-S-019, API-S-011, API-S-039,
//! [ADR 042](../../../../../../resources/architecture/042-aggregate-objects-and-parent-links.md)).
//!
//! Registering a file at `<folders>/<name>` under `collection_id`:
//! 1. Resolves the first free path in `collection_id` (numbering duplicates beside a taken
//!    path per ADR 041 Decision 12).
//! 2. Ensures one `folder` aggregate object exists for each folder segment along the path
//!    under `collection_id`.
//! 3. Writes one new version of the file's own OCFL object (`files/<file-id>`) recording its
//!    `parent_id` (the leaf folder or `collection_id`) and `name`, leaving its original bytes
//!    and import facts untouched.
//! 4. Syncs the derived snapshot shards under `extensions/filesquid-snapshot/`.
//! 5. Updates the SQLite v6 index tables and journal outbox in one transaction.

use super::apply_aggregate::load_or_init_file_record;
use super::attach::StoreRefusalSink;
use super::canonical::CanonicalRoot;
use super::history::{plan_commit, History};
use super::index_db;
use super::rows::sql;
use super::{failed, outbox, placement, rows, write, SqliteCatalog};
use filesquid_api::canonical::collection_path::{free_path, ItemKind};
use filesquid_api::canonical::hierarchy::LibraryIndex;
use filesquid_api::canonical::profile::ItemRecord;
use filesquid_api::canonical::refusal::{Attempt, Guard};
use filesquid_api::canonical::{operation_kind, OperationRecord};
use filesquid_api::files::{ScopeAfter, ScopeEntry, ScopePage};
use filesquid_api::journal::{JournalEntry, Level, Outcome};
use filesquid_api::library::{mint_uuid_v4, CatalogError};
use filesquid_core::{CollectionId, FileId, LibraryId};
use filesquid_metadata::aggregate::{AggregateRecord, TYPE_FOLDER};
use filesquid_metadata::store::ocfl::CommitOptions;
use rusqlite::Connection;
use std::collections::BTreeSet;

/// Journal operation of registering imported files in their home collection.
pub const REGISTER_OPERATION: &str = filesquid_api::home::REGISTER_OPERATION;

/// One file to register.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegisterFile {
    /// The file, whose object `urn:uuid:<file-id>` the import committed.
    pub file_id: FileId,
    /// Its home collection, a collection of the library.
    pub collection_id: CollectionId,
    /// Its collection logical path: the manifest entry's path beneath the destination folder.
    pub path: String,
}

/// What became of a registration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Registration {
    /// Registered at `path`: the one asked for, or the first free numbered path beside it.
    Registered {
        /// The collection logical path it got.
        path: String,
    },
    /// The file was registered before (a resumed import); nothing changed.
    AlreadyRegistered {
        /// Its collection logical path.
        path: String,
    },
    /// Refused with the error code, changing nothing.
    Refused(&'static str),
}

impl SqliteCatalog {
    /// Register `request`'s file in `library_id` in the aggregate layout, creating any
    /// missing folder aggregates, committing one version of the file's record with its
    /// `parent_id`, syncing the derived snapshot, and updating the SQLite index and outbox.
    /// Database, filesystem and journal I/O.
    pub fn register_file(
        &self,
        library_id: &LibraryId,
        request: &RegisterFile,
        journal: JournalEntry,
    ) -> Result<Registration, CatalogError> {
        let journal = journal
            .target(request.file_id.as_str())
            .target(request.collection_id.as_str());
        let refused = |err| self.journal_refused_refresh(library_id, &journal, err);
        let mut libraries = self.lock().map_err(refused)?;
        let library = super::open_library_mut(&mut libraries, library_id).map_err(refused)?;
        if let (Some(path), _) = placement::placement_of(&library.conn, &request.file_id)? {
            return Ok(Registration::AlreadyRegistered { path });
        }
        let live_col = rows::collection(&library.conn, library_id, &request.collection_id)?
            .is_some()
            && !index_db::is_aggregate_deleted(&library.conn, request.collection_id.as_str())?
                .unwrap_or(false);
        if !live_col {
            let entry = refused_entry(journal, "collection_not_found");
            super::journal_alone(&mut library.conn, &entry)?;
            self.forward_logged(&library.conn);
            return Ok(Registration::Refused("collection_not_found"));
        }
        let mut taken = |p: &str| placement::taken(&library.conn, &request.collection_id, p);
        let path = match free_path(&request.path, ItemKind::File, &mut taken)? {
            Ok(path) => path,
            Err(err) => {
                let code = err.error_code();
                let entry = refused_entry(journal, code);
                super::journal_alone(&mut library.conn, &entry)?;
                self.forward_logged(&library.conn);
                return Ok(Registration::Refused(code));
            }
        };
        let history = self.history();
        let placed = commit_file_placement(
            &mut library.conn,
            &library.canonical,
            library_id,
            &request.file_id,
            &request.collection_id,
            &path,
            &journal,
            history.as_ref(),
            self.journal.as_ref(),
        );
        if let Err(err) = &placed {
            super::journal_failed_refresh(&mut library.conn, library_id, &journal, err);
        }
        self.forward_logged(&library.conn);
        placed?;
        Ok(Registration::Registered { path })
    }

    /// Whether `path` is taken in `collection_id`, by a file of any state or as a folder.
    /// Database I/O.
    pub fn path_taken(
        &self,
        collection_id: &CollectionId,
        path: &str,
    ) -> Result<bool, CatalogError> {
        let taken = self.in_collection(collection_id, |_, conn| {
            placement::taken(conn, collection_id, path)
        })?;
        Ok(taken.unwrap_or(false))
    }

    /// The folders directly below `parent` in `collection_id` that ordinary files imply, by
    /// name in code-point order, after `after`, at most `limit`. Database I/O.
    pub fn subfolders(
        &self,
        collection_id: &CollectionId,
        parent: &str,
        after: Option<&str>,
        limit: usize,
    ) -> Result<Vec<String>, CatalogError> {
        let names = self.in_collection(collection_id, |_, conn| {
            placement::subfolders(conn, collection_id, parent, after, limit)
        })?;
        Ok(names.unwrap_or_default())
    }

    /// Whether ordinary files of `collection_id` imply the folder `path`. Database I/O.
    pub fn folder_exists(
        &self,
        collection_id: &CollectionId,
        path: &str,
    ) -> Result<bool, CatalogError> {
        let exists = self.in_collection(collection_id, |_, conn| {
            placement::folder_exists(conn, collection_id, path)
        })?;
        Ok(exists.unwrap_or(false))
    }

    /// One page of the folder `folder` of `collection_id`: its subfolders, then its ordinary
    /// files, at most `limit` entries after `after`. Database I/O.
    pub fn scope_entries(
        &self,
        collection_id: &CollectionId,
        folder: &str,
        after: Option<&ScopeAfter>,
        limit: usize,
    ) -> Result<Option<ScopePage>, CatalogError> {
        self.in_collection(collection_id, |library_id, conn| {
            let entries: Vec<ScopeEntry> =
                placement::entries(conn, collection_id, folder, after, limit)?;
            Ok(ScopePage {
                library_id: library_id.as_str().to_string(),
                entries,
            })
        })
    }

    /// `read` over the attached library that holds `collection_id`, or `None`. Database I/O.
    fn in_collection<T>(
        &self,
        collection_id: &CollectionId,
        read: impl Fn(&LibraryId, &Connection) -> Result<T, CatalogError>,
    ) -> Result<Option<T>, CatalogError> {
        let libraries = self.lock()?;
        for library in libraries.values() {
            if rows::collection(&library.conn, &library.id, collection_id)?.is_some() {
                return read(&library.id, &library.conn).map(Some);
            }
        }
        Ok(None)
    }
}

/// Ensure folder aggregates exist for the folder segments of `path` under `collection_id`,
/// commit one new version of `file_id`'s record with its `parent_id` and `name`, sync the
/// derived snapshot, and update the SQLite index and outbox in one transaction.
#[allow(clippy::too_many_arguments)]
pub(crate) fn commit_file_placement(
    conn: &mut Connection,
    canonical: &CanonicalRoot,
    library_id: &LibraryId,
    file_id: &FileId,
    collection_id: &CollectionId,
    path: &str,
    journal: &JournalEntry,
    history: Option<&History<'_>>,
    journal_store: &dyn filesquid_api::journal::JournalStore,
) -> Result<(), CatalogError> {
    let mut index = index_db::load_library_index(conn, library_id)?;
    let op_id = match &journal.operation_id {
        Some(named) => named.clone(),
        None => mint_uuid_v4()
            .map_err(|_| CatalogError::Unavailable("random source unavailable".into()))?,
    };
    let sink = StoreRefusalSink(journal_store);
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
    let (dir_part, file_name) = match path.rsplit_once('/') {
        Some((dir, name)) => (Some(dir), name),
        None => (None, path),
    };
    let parent_id = ensure_folder_chain(
        canonical,
        &mut index,
        collection_id.as_str(),
        dir_part,
        &op_id,
        &guard,
        journal.time_ms,
        &mut changed,
    )?;
    let entries = commit_placed_file(
        canonical,
        &mut index,
        file_id,
        &parent_id,
        file_name,
        &op_id,
        journal,
        history,
        &guard,
        &mut changed,
    )?;
    canonical.sync_snapshot(&index, &changed, &guard, journal.time_ms)?;
    let tx = conn.transaction().map_err(sql)?;
    write::sync_index_tables(&tx, library_id, &index)?;
    for entry in &entries {
        outbox::push(&tx, entry)?;
    }
    tx.commit().map_err(sql)
}

/// Commit one new version of `file_id`'s record under `parent_id` with `file_name`.
#[allow(clippy::too_many_arguments)]
fn commit_placed_file(
    canonical: &CanonicalRoot,
    index: &mut LibraryIndex,
    file_id: &FileId,
    parent_id: &str,
    file_name: &str,
    op_id: &str,
    journal: &JournalEntry,
    history: Option<&History<'_>>,
    guard: &Guard<'_>,
    changed: &mut BTreeSet<String>,
) -> Result<Vec<JournalEntry>, CatalogError> {
    let mut rec = load_or_init_file_record(canonical, index, file_id)?;
    rec.set_display_name(file_name)
        .map_err(|_| failed("invalid file name"))?;
    rec.item_mut()
        .set_parent_id(Some(parent_id))
        .map_err(|_| failed("invalid parent_id"))?;
    let op_rec = OperationRecord {
        operation_id: op_id.to_string(),
        kind: Some(operation_kind(&journal.operation).as_str().to_string()),
        revision: super::apply_aggregate::next_version_label(index, file_id.as_str()),
        created_id: None,
        deletion: None,
    };
    let plan = plan_commit(history, &op_rec, journal);
    let meta = plan.meta();
    let options = CommitOptions {
        user: meta.user,
        message: meta.message,
        bound: plan.bound(),
    };
    let item = ItemRecord::File {
        id: file_id.as_str().to_string(),
        record: rec,
    };
    let receipt = canonical.commit_item(index, &item, &options, guard, journal.time_ms)?;
    changed.insert(file_id.as_str().to_string());
    Ok(match &receipt {
        Some(r) => plan.published(r),
        None => plan.unpublished(),
    })
}

/// Find a live (not effectively deleted) folder named `segment` under `parent`. Pure.
fn find_live_folder(index: &LibraryIndex, parent: &str, segment: &str) -> Option<String> {
    index
        .ordered_children(Some(parent))
        .into_iter()
        .find(|e| {
            e.kind.is_type(TYPE_FOLDER)
                && e.name == segment
                && index.effective_deleted(&e.id).is_none()
        })
        .map(|e| e.id.clone())
}

/// Ensure each folder segment in `dir_part` exists as a live `folder` aggregate object under
/// `collection_id`, creating any missing ones and returning the leaf parent UUID.
#[allow(clippy::too_many_arguments)]
fn ensure_folder_chain(
    canonical: &CanonicalRoot,
    index: &mut LibraryIndex,
    collection_id: &str,
    dir_part: Option<&str>,
    op_id: &str,
    guard: &Guard<'_>,
    now_ms: i64,
    changed: &mut BTreeSet<String>,
) -> Result<String, CatalogError> {
    let mut parent = collection_id.to_string();
    let Some(dir) = dir_part else {
        return Ok(parent);
    };
    let mut refreshed = false;
    for segment in dir.split('/').filter(|s| !s.is_empty()) {
        if let Some(found) = find_live_folder(index, &parent, segment) {
            parent = found;
            continue;
        }
        if !refreshed {
            refreshed = true;
            let live = canonical.read_objects()?;
            for entry in live.index.entries() {
                if entry.kind.is_type(TYPE_FOLDER) && index.get(&entry.id).is_none() {
                    changed.extend(index.apply(entry.clone()));
                }
            }
            if let Some(found) = find_live_folder(index, &parent, segment) {
                parent = found;
                continue;
            }
        }
        let folder_id = mint_uuid_v4()
            .map_err(|_| CatalogError::Unavailable("random source unavailable".into()))?;
        let mut agg = AggregateRecord::new(&folder_id, TYPE_FOLDER, segment)
            .map_err(|_| failed("invalid folder aggregate"))?;
        agg.item_mut()
            .set_parent_id(Some(&parent))
            .map_err(|_| failed("invalid folder parent_id"))?;
        let options = CommitOptions {
            user: None,
            message: Some(op_id.to_string()),
            bound: None,
        };
        let _ =
            canonical.commit_item(index, &ItemRecord::Aggregate(agg), &options, guard, now_ms)?;
        changed.insert(folder_id.clone());
        parent = folder_id;
    }
    Ok(parent)
}

/// The `failed` entry of a registration journaled as `journal` that was refused with `code`.
/// Pure.
pub(super) fn refused_entry(journal: JournalEntry, code: &str) -> JournalEntry {
    let mut entry = journal.level(Level::Warn).error_code(code);
    entry.outcome = Outcome::Failed;
    entry
}
