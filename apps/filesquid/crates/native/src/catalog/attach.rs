//! Attaching a library's folder to its SQLite catalog index in the aggregate layout
//! (Task DE-1.10; DE-S-009, DE-S-010, DE-S-018, API-S-039,
//! [ADR 042](../../../../../../resources/architecture/042-aggregate-objects-and-parent-links.md)).
//!
//! At open:
//! 1. Refuse any storage root holding a retired `snapshot/` OCFL object as
//!    `library_layout_unsupported` before opening or migrating the SQLite file, leaving the
//!    folder byte-for-byte unchanged.
//! 2. Open and migrate the SQLite catalog to schema v6 (refusing v7+).
//! 3. Read the file and aggregate objects of the storage root.
//! 4. If no `library` aggregate exists yet (a brand-new folder), create it with its initial
//!    derived snapshot and catalog row.
//! 5. Otherwise, resume any pending derived snapshot update (from a crash between object
//!    versions and shard rewrites), rebuild an absent, non-`complete`, or disagreeing derived
//!    snapshot from the objects, and rebuild a missing, foreign, or stale SQLite index from
//!    the objects in one journaled `library.reconcile` transaction.

use super::canonical::{CanonicalRoot, HOLDER};
use super::history::plan_commit;
use super::intent::{self, ObjectExpectation, PendingIntent};
use super::{
    error_code, failed, library_ids, names_other_library, outbox, reconcile, rows, schema, write,
    OpenLibrary, SqliteCatalog, LOG_TARGET, MAX_LIBRARIES,
};
use crate::locations::HostRoot;
use filesquid_api::canonical::aggregate::library_aggregate_id;
use filesquid_api::canonical::hierarchy::LibraryIndex;
use filesquid_api::canonical::objects::ObjectsRead;
use filesquid_api::canonical::refusal::{Attempt, Guard, RefusalJournal};
use filesquid_api::canonical::{operation_kind, OperationRecord};
use filesquid_api::journal::{format_rfc3339_ms, now_ms, JournalEntry, Outcome};
use filesquid_api::library::{mint_uuid_v4, CatalogError, NEW_LIBRARY_REVISION};
use filesquid_api::operation::{ExpectedRevision, OperationId};
use filesquid_core::{LibraryId, RepositoryId};
use filesquid_metadata::aggregate::Creation;
use filesquid_metadata::store::ocfl::CommitOptions;
use rusqlite::{params, Connection};
use std::collections::BTreeMap;

/// The name a library gets when its folder holds no library aggregate yet.
pub const DEFAULT_LIBRARY_NAME: &str = "Library";

/// Journal operation of creating a library's aggregate object in its folder.
pub const CREATE_OPERATION: &str = "library.create";

/// Journal operation of renaming a library's aggregate in its folder.
pub const ENTITY_RENAME_OPERATION: &str = "library.entity.rename";

/// A library folder the host attaches: where it lives and who it belongs to.
#[derive(Clone)]
pub struct LibraryFolder {
    /// The library: the one its library aggregate names, or the ID its create minted.
    pub library_id: LibraryId,
    /// The repository (this installation) a new library names.
    pub repository_id: RepositoryId,
    /// The name a new library aggregate gets.
    pub name: String,
    /// The folder's storage backend and the fenced version leases every writer shares.
    pub root: HostRoot,
    /// An opaque identity of the canonical folder (no path), so an index built from another
    /// copy of the library is rebuilt.
    pub identity: String,
}

impl std::fmt::Debug for LibraryFolder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LibraryFolder")
            .field("library_id", &self.library_id)
            .finish_non_exhaustive()
    }
}

/// What attaching a folder did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AttachReport {
    /// The folder held no library aggregate: its library aggregate was created.
    pub created: bool,
    /// The index was rebuilt from the folder's file and aggregate objects.
    pub rebuilt: bool,
    /// File objects whose parent is missing or invalid (counted when created or rebuilt).
    pub unregistered: u64,
}

/// Refusal journal sink that forwards profile refusals straight to the host's journal store.
pub(super) struct StoreRefusalSink<'a>(pub(super) &'a dyn filesquid_api::journal::JournalStore);

impl RefusalJournal for StoreRefusalSink<'_> {
    fn record(&self, entry: JournalEntry) {
        if let Err(err) = self.0.append(&[entry]) {
            tracing::warn!(
                target: LOG_TARGET,
                error = ?err,
                "a profile refusal entry could not be journaled"
            );
        }
    }
}

impl SqliteCatalog {
    /// Serve the library of `folder`: open, create or reconcile its index and derived
    /// snapshot, and forward its journal outbox. Attaching the same folder again answers an
    /// empty report. Filesystem, database and journal I/O.
    pub fn attach(&self, folder: &LibraryFolder) -> Result<AttachReport, CatalogError> {
        let mut libraries = self.lock()?;
        if let Some(open) = libraries.get(folder.library_id.as_str()) {
            return match open.identity == folder.identity {
                true => Ok(AttachReport::default()),
                false => Err(CatalogError::Conflict),
            };
        }
        if libraries.len() >= MAX_LIBRARIES || self.directory_full(&folder.library_id)? {
            return Err(failed(format!(
                "a catalog serves at most {MAX_LIBRARIES} libraries"
            )));
        }
        let (library, report) = self.open_folder(folder).inspect_err(warn_unattached)?;
        self.forward_logged(&library.conn);
        libraries.insert(folder.library_id.as_str().to_string(), library);
        Ok(report)
    }

    /// Whether a new index for `library_id` would exceed [`MAX_LIBRARIES`]. Filesystem I/O.
    fn directory_full(&self, library_id: &LibraryId) -> Result<bool, CatalogError> {
        let ids = library_ids(&self.root)?;
        Ok(!ids.contains_key(library_id.as_str()) && ids.len() >= MAX_LIBRARIES)
    }

    /// Open `folder`'s canonical storage (refusing `snapshot/` before migrating SQLite), open
    /// the SQLite catalog, and create or reconcile the index and derived snapshot.
    /// Filesystem and database I/O.
    fn open_folder(
        &self,
        folder: &LibraryFolder,
    ) -> Result<(OpenLibrary, AttachReport), CatalogError> {
        let id = &folder.library_id;
        // Refuses legacy snapshot-only roots BEFORE opening or migrating the SQLite file.
        let canonical = CanonicalRoot::open(&self.root, id, &folder.root)?;
        let mut conn = schema::open_catalog_db(&schema::file_path(&self.root, id)?)?;
        if names_other_library(&conn, id)? {
            return Err(failed("a catalog file names another library"));
        }
        let read = canonical.read_objects()?;
        let foreign = rows::folder_identity(&conn)?.as_deref() != Some(folder.identity.as_str());
        let report = if read.index.is_empty() {
            if foreign {
                reconcile::clear_index(&mut conn)?;
            }
            self.create_entity(&mut conn, &canonical, folder)?
        } else {
            self.reconcile_existing(&mut conn, &canonical, folder, &read, foreign)?
        };
        write::set_folder_identity(&conn, &folder.identity)?;
        let library = OpenLibrary {
            id: id.clone(),
            conn,
            canonical,
            identity: folder.identity.clone(),
        };
        Ok((library, report))
    }

    /// Reconcile an existing library folder: resume or rebuild the derived snapshot if
    /// absent/incomplete/disagreeing, and rebuild the SQLite index from objects if missing,
    /// foreign, or stale. Filesystem and database I/O.
    fn reconcile_existing(
        &self,
        conn: &mut Connection,
        canonical: &CanonicalRoot,
        folder: &LibraryFolder,
        read: &ObjectsRead,
        foreign: bool,
    ) -> Result<AttachReport, CatalogError> {
        let now = now_ms();
        let op_id = mint_uuid_v4().unwrap_or_else(|_| "reconcile".to_string());
        let sink = StoreRefusalSink(self.journal.as_ref());
        let elsewhere = |_: &str| false;
        let guard = Guard {
            attempt: Attempt {
                operation: reconcile::RECONCILE_OPERATION,
                operation_id: &op_id,
                actor: HOLDER,
            },
            journal: &sink,
            elsewhere: &elsewhere,
        };
        ensure_derived_snapshot(canonical, &read.index, &guard, now)?;

        let stale =
            foreign || rows::library(conn)?.is_none() || !reconcile::index_matches(conn, read)?;
        if !stale {
            return Ok(AttachReport::default());
        }
        let after = if foreign {
            BTreeMap::new()
        } else {
            reconcile::object_versions(conn)?
        };
        let (operations, replay) = canonical.read_operations_and_journal(&read.index, &after)?;
        let unregistered = reconcile::reconcile(
            conn,
            &folder.library_id,
            &folder.repository_id,
            read,
            &operations,
            &replay,
        )?;
        Ok(AttachReport {
            created: false,
            rebuilt: true,
            unregistered,
        })
    }

    /// Create the `library` aggregate object and initial derived snapshot for a brand-new
    /// folder, following DE-S-010's intent -> object -> snapshot -> index sequence.
    /// Filesystem, database and journal-store I/O.
    fn create_entity(
        &self,
        conn: &mut Connection,
        canonical: &CanonicalRoot,
        folder: &LibraryFolder,
    ) -> Result<AttachReport, CatalogError> {
        let id = &folder.library_id;
        let intent = create_intent(id)?;
        intent::record(conn, &intent)?;
        let op = intent.operation_id.as_str().to_string();
        let journal = JournalEntry::new(CREATE_OPERATION, Outcome::Succeeded)
            .at_ms(intent.recorded_at_ms)
            .operation_id(op.as_str())
            .target(id.as_str());
        let record = OperationRecord {
            operation_id: op.clone(),
            kind: Some(operation_kind(CREATE_OPERATION).as_str().to_string()),
            revision: "v1".to_string(),
            created_id: Some(id.as_str().to_string()),
            deletion: None,
        };
        let plan = plan_commit(self.history().as_ref(), &record, &journal);
        let meta = plan.meta();
        let options = CommitOptions {
            user: meta.user,
            message: meta.message,
            bound: plan.bound(),
        };
        let sink = StoreRefusalSink(self.journal.as_ref());
        let elsewhere = |_: &str| false;
        let guard = Guard {
            attempt: Attempt {
                operation: CREATE_OPERATION,
                operation_id: &op,
                actor: HOLDER,
            },
            journal: &sink,
            elsewhere: &elsewhere,
        };
        let creation = Creation {
            created_at: format_rfc3339_ms(intent.recorded_at_ms),
            filesquid_version: env!("CARGO_PKG_VERSION").to_string(),
            filesquid_build: "desktop".to_string(),
            distribution: "filesquid".to_string(),
        };
        let created = canonical.create_library_aggregate(
            &folder.name,
            creation,
            &options,
            &guard,
            intent.recorded_at_ms,
        );
        let index = match created {
            Ok(index) => index,
            Err(err) => {
                discard_logged(conn, &op);
                return Err(err);
            }
        };
        let version = index
            .get(library_aggregate_id(id))
            .map(|e| e.version.clone())
            .unwrap_or_else(|| "v1".to_string());
        let created_receipt = filesquid_ocfl::CommitReceipt {
            object_id: format!("urn:uuid:{}", id.as_str()),
            version: filesquid_ocfl::VersionNum::first(),
            created: format_rfc3339_ms(intent.recorded_at_ms),
            inventory_digest: String::new(),
            written: Vec::new(),
            took_over: false,
        };
        let entries = plan.published(&created_receipt);
        let tx = conn.transaction().map_err(rows::sql)?;
        tx.execute(
            "INSERT INTO library (singleton, id, repository_id, name, version, created_order)
             VALUES (1, ?1, ?2, ?3, ?4, ?5)",
            params![
                id.as_str(),
                folder.repository_id.as_str(),
                folder.name,
                version,
                intent.recorded_at_ms,
            ],
        )
        .map_err(rows::sql)?;
        intent::clear(&tx, &op)?;
        for entry in &entries {
            outbox::push(&tx, entry)?;
        }
        tx.commit().map_err(rows::sql)?;
        Ok(AttachReport {
            created: true,
            rebuilt: false,
            unregistered: 0,
        })
    }
}

/// Ensure the derived snapshot under `extensions/filesquid-snapshot/` is present, `complete`,
/// and agrees with `index`: resume pending operations first, then rebuild if still absent or
/// disagreeing (DE-S-010, API-S-039). Filesystem I/O.
fn ensure_derived_snapshot(
    canonical: &CanonicalRoot,
    index: &LibraryIndex,
    guard: &Guard<'_>,
    now_ms: i64,
) -> Result<(), CatalogError> {
    if !canonical.pending_snapshot()?.is_empty() {
        let _ = canonical.resume_snapshot(guard, now_ms)?;
    }
    let needs_rebuild = match canonical.read_derived()? {
        None => true,
        Some(derived) => {
            let expected = index.derived_entities().map_err(CatalogError::from)?;
            derived.entities != expected
        }
    };
    if needs_rebuild {
        let _ = canonical.rebuild_snapshot(guard, now_ms)?;
    }
    Ok(())
}

/// The intent of creating `library_id`'s library aggregate at expected version `"0"`.
fn create_intent(library_id: &LibraryId) -> Result<PendingIntent, CatalogError> {
    let raw = mint_uuid_v4()
        .map_err(|_| CatalogError::Unavailable("random source unavailable".into()))?;
    Ok(PendingIntent {
        library_id: library_id.clone(),
        operation_id: OperationId::new(raw).map_err(|_| failed("empty operation ID"))?,
        operation: CREATE_OPERATION.to_string(),
        expected_revision: ExpectedRevision::new(NEW_LIBRARY_REVISION)
            .map_err(|_| failed("empty revision"))?,
        objects: vec![ObjectExpectation {
            object_id: library_id.as_str().to_string(),
            expected_version: NEW_LIBRARY_REVISION.to_string(),
        }],
        recorded_at_ms: now_ms(),
    })
}

/// Discard the intent of a create that failed; a failure to do so is logged with its code.
fn discard_logged(conn: &Connection, operation_id: &str) {
    if let Err(err) = intent::discard(conn, operation_id) {
        tracing::warn!(
            target: LOG_TARGET,
            operation = CREATE_OPERATION,
            error_code = error_code(&err),
            "the intent of a failed library create was kept"
        );
    }
}

/// Log that a folder could not be attached, with its error code only.
fn warn_unattached(err: &CatalogError) {
    tracing::warn!(
        target: LOG_TARGET,
        operation = reconcile::RECONCILE_OPERATION,
        error_code = error_code(err),
        "a library folder could not be attached; it is not served"
    );
}
