//! The schema of one library's catalog file and its versioned migration
//! ([ADR 005](../../../../../../resources/architecture/005-sqlite-local-postgres-hosted.md):
//! "Schema migrations are versioned per database").
//!
//! Every library has its own file, so no table carries a library column: the file is the
//! library. Version 1 holds the library row, folders, collections, virtual collections,
//! virtual-collection memberships, files with their hide and delete state, operation
//! receipts, pending intent and the journal outbox; version 2 the snapshot version the index
//! reflects; version 3 each file's collection logical path and object, the library's own
//! retention and the folder the index was built from; version 4 reserved file IDs; version 5
//! each file's deletion cause and removed home title, and pending object work of expired
//! files (Task API-F2.15); version 6 (Task DE-1.10, ADR 042) moves the index to the
//! aggregate layout, dropping `snapshot_version` and old index tables, adding `aggregates`,
//! per-object `version`, `parent_id`, own/effective deleted state, `order_key`, and
//! per-object expectations on `pending_intents` while keeping receipts, pending intents,
//! outbox, reserved files and pending purges.

use super::{failed, CATALOG_FILE_EXTENSION, CATALOG_SCHEMA_VERSION};
use crate::owner_only::{create_owner_only, resolve_folders};
use filesquid_api::library::{is_uuid_v4, CatalogError};
use filesquid_core::LibraryId;
use rusqlite::{Connection, OpenFlags};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// How long a statement waits for another connection's lock before failing.
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

/// Version 1 of the catalog schema.
///
/// - `library`: exactly one row (`singleton = 1`): the library, its repository, name,
///   revision counter and creation order (Unix milliseconds of its creation).
/// - `virtual_members` references `virtual_collections` and `files` with `ON DELETE CASCADE`,
///   so removing a virtual collection or purging a file removes its memberships. Files do
///   not reference collections: removing a collection keeps its files, which the same
///   command deletes in place (version 3, ADR 041 Decision 8).
/// - `receipts`: the answer of every committed operation ID, for replays.
/// - `pending_intents`: intent recorded before canonical work (cleared by its commit).
/// - `journal_outbox`: journal entries committed with their change, until the host journal
///   holds them.
const SCHEMA_V1: &str = "
CREATE TABLE library (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    id TEXT NOT NULL,
    repository_id TEXT NOT NULL,
    name TEXT NOT NULL,
    revision INTEGER NOT NULL CHECK (revision >= 0),
    created_order INTEGER NOT NULL
);
CREATE TABLE folders (
    id TEXT PRIMARY KEY,
    parent_id TEXT,
    name TEXT NOT NULL,
    order_key INTEGER NOT NULL
);
CREATE TABLE collections (
    id TEXT PRIMARY KEY,
    folder_id TEXT,
    title TEXT NOT NULL,
    sort TEXT NOT NULL,
    cover_file_id TEXT,
    order_key INTEGER NOT NULL
);
CREATE INDEX collections_page ON collections(order_key, id);
CREATE TABLE virtual_collections (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    expression TEXT,
    cover_file_id TEXT,
    order_key INTEGER NOT NULL
);
CREATE INDEX virtual_collections_page ON virtual_collections(order_key, id);
CREATE TABLE files (
    id TEXT PRIMARY KEY,
    home_collection_id TEXT NOT NULL,
    list_order INTEGER NOT NULL,
    hidden INTEGER NOT NULL DEFAULT 0 CHECK (hidden IN (0, 1)),
    deleted_at_ms INTEGER,
    purge_after_ms INTEGER,
    CHECK ((deleted_at_ms IS NULL) = (purge_after_ms IS NULL))
);
CREATE INDEX files_page ON files(list_order, id);
CREATE INDEX files_home ON files(home_collection_id, list_order, id);
CREATE TABLE virtual_members (
    virtual_collection_id TEXT NOT NULL
        REFERENCES virtual_collections(id) ON DELETE CASCADE,
    file_id TEXT NOT NULL REFERENCES files(id) ON DELETE CASCADE,
    order_key INTEGER NOT NULL,
    PRIMARY KEY (virtual_collection_id, file_id)
) WITHOUT ROWID;
CREATE INDEX virtual_members_page ON virtual_members(virtual_collection_id, order_key, file_id);
CREATE INDEX virtual_members_file ON virtual_members(file_id);
CREATE TABLE receipts (
    operation_id TEXT PRIMARY KEY,
    revision TEXT NOT NULL,
    created_id TEXT,
    deleted_at_ms INTEGER,
    purge_after_ms INTEGER,
    CHECK ((deleted_at_ms IS NULL) = (purge_after_ms IS NULL))
);
CREATE TABLE pending_intents (
    operation_id TEXT PRIMARY KEY,
    operation TEXT NOT NULL,
    expected_revision TEXT NOT NULL,
    recorded_at_ms INTEGER NOT NULL
);
CREATE TABLE journal_outbox (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    entry TEXT NOT NULL
);
";

/// Version 2 (Task DE-0.3): the OCFL snapshot version the catalog reflects, so a catalog
/// behind its library's snapshot head (a crash after publication, or a restored older copy)
/// is rebuilt from the snapshot at open.
const SCHEMA_V2: &str = "ALTER TABLE library ADD COLUMN snapshot_version TEXT;";

/// Version 3 (Task DE-1.7, ADR 041): the library's own retention period cached from its
/// snapshot and the identity of the folder the index was built from (a moved or copied folder
/// has another, so its index is rebuilt); each file's collection logical path and its own
/// object, with the two columns folder listings read: `dir_key`, the path of the folder that
/// holds it with every `/` written as U+0001 (`""` at the collection's root), so folders sort
/// before their siblings whose names continue with a character below `/`, and `name`, its last
/// segment. A path is unique in its collection; a file of the earlier form has none.
const SCHEMA_V3: &str = "
ALTER TABLE library ADD COLUMN retention_days INTEGER;
ALTER TABLE library ADD COLUMN folder_identity TEXT;
ALTER TABLE files ADD COLUMN path TEXT;
ALTER TABLE files ADD COLUMN object_id TEXT;
ALTER TABLE files ADD COLUMN dir_key TEXT;
ALTER TABLE files ADD COLUMN name TEXT;
CREATE UNIQUE INDEX files_place ON files(home_collection_id, path) WHERE path IS NOT NULL;
CREATE INDEX files_dir ON files(home_collection_id, dir_key, name, id)
    WHERE path IS NOT NULL AND hidden = 0 AND deleted_at_ms IS NULL;
";

/// Version 4 (Task API-F2.14): the file ID each unfinished upload or copy reserved, by its
/// operation ID, with the fingerprint of its command's input, so a retry of the same command
/// after a crash between the file's object and its registration completes the same file once,
/// and the same operation ID with another input reserves nothing. A registration, or a command
/// that failed before writing, removes its reservation; a rebuild keeps them, since they are
/// not derived from the snapshot.
const SCHEMA_V4: &str = "
CREATE TABLE IF NOT EXISTS reserved_files (
    operation_id TEXT PRIMARY KEY,
    fingerprint TEXT NOT NULL,
    file_id TEXT NOT NULL
);
";

/// Every migration, by the schema version it produces, applied in order in one transaction.
/// Version 5 (Task API-F2.15): how each file was deleted, the title its home collection had
/// when that collection was deleted, the cause kept by a receipt, and the purges whose object
/// work (deleting the object, or rewriting it as a tombstone) is still to do.
const SCHEMA_V5: &str = "
ALTER TABLE files ADD COLUMN deletion_cause TEXT;
ALTER TABLE files ADD COLUMN removed_home_title TEXT;
ALTER TABLE receipts ADD COLUMN deletion_cause TEXT;
ALTER TABLE receipts ADD COLUMN restored_into TEXT;
CREATE TABLE IF NOT EXISTS pending_purges (
    file_id TEXT PRIMARY KEY,
    operation_id TEXT NOT NULL,
    mode TEXT NOT NULL,
    recorded_at_ms INTEGER NOT NULL,
    attempts INTEGER NOT NULL DEFAULT 0
);
";

/// Version 6 (Task DE-1.10, ADR 042): move the catalog index to the aggregate layout.
/// Discards the old index tables (which hold nothing of their own and are rebuilt from the
/// file and aggregate objects at open), drops `snapshot_version`, stores committed object
/// versions, each item's `parent_id`, own and effective deleted state, `order_key`, and
/// aggregate rows, and records per-object expectations on `pending_intents`. Receipts,
/// pending intents, journal outbox, reserved files and pending purges are kept.
const SCHEMA_V6: &str = "
DROP TABLE IF EXISTS virtual_members;
DROP TABLE IF EXISTS files;
DROP TABLE IF EXISTS collections;
DROP TABLE IF EXISTS virtual_collections;
DROP TABLE IF EXISTS folders;
DROP TABLE IF EXISTS library;
DROP TABLE IF EXISTS aggregates;

CREATE TABLE library (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    id TEXT NOT NULL,
    repository_id TEXT NOT NULL,
    name TEXT NOT NULL,
    version TEXT NOT NULL,
    created_order INTEGER NOT NULL,
    retention_days INTEGER,
    folder_identity TEXT
);
CREATE TABLE aggregates (
    id TEXT PRIMARY KEY,
    kind TEXT NOT NULL,
    title TEXT NOT NULL,
    parent_id TEXT,
    sort TEXT NOT NULL DEFAULT 'manual',
    cover_file_id TEXT,
    expression TEXT,
    hidden INTEGER NOT NULL DEFAULT 0 CHECK (hidden IN (0, 1)),
    own_deleted_at_ms INTEGER,
    own_purge_after_ms INTEGER,
    eff_deleted_at_ms INTEGER,
    eff_purge_after_ms INTEGER,
    order_key TEXT,
    list_order INTEGER NOT NULL DEFAULT 0,
    version TEXT NOT NULL,
    CHECK ((own_deleted_at_ms IS NULL) = (own_purge_after_ms IS NULL)),
    CHECK ((eff_deleted_at_ms IS NULL) = (eff_purge_after_ms IS NULL))
);
CREATE INDEX aggregates_parent ON aggregates(parent_id, order_key, id);
CREATE INDEX aggregates_kind ON aggregates(kind, list_order, id);
CREATE TABLE files (
    id TEXT PRIMARY KEY,
    parent_id TEXT NOT NULL,
    home_collection_id TEXT NOT NULL,
    path TEXT,
    dir_key TEXT,
    name TEXT,
    object_id TEXT NOT NULL,
    list_order INTEGER NOT NULL DEFAULT 0,
    order_key TEXT,
    hidden INTEGER NOT NULL DEFAULT 0 CHECK (hidden IN (0, 1)),
    own_deleted_at_ms INTEGER,
    own_purge_after_ms INTEGER,
    eff_deleted_at_ms INTEGER,
    eff_purge_after_ms INTEGER,
    deletion_cause TEXT,
    removed_home_title TEXT,
    version TEXT NOT NULL,
    CHECK ((own_deleted_at_ms IS NULL) = (own_purge_after_ms IS NULL)),
    CHECK ((eff_deleted_at_ms IS NULL) = (eff_purge_after_ms IS NULL))
);
CREATE INDEX files_parent ON files(parent_id, order_key, id);
CREATE INDEX files_page ON files(list_order, id);
CREATE INDEX files_home ON files(home_collection_id, list_order, id);
CREATE UNIQUE INDEX files_place ON files(home_collection_id, path) WHERE path IS NOT NULL;
CREATE INDEX files_dir ON files(home_collection_id, dir_key, name, id)
    WHERE path IS NOT NULL AND hidden = 0 AND eff_deleted_at_ms IS NULL;
CREATE TABLE virtual_members (
    virtual_collection_id TEXT NOT NULL
        REFERENCES aggregates(id) ON DELETE CASCADE,
    file_id TEXT NOT NULL REFERENCES files(id) ON DELETE CASCADE,
    order_key INTEGER NOT NULL,
    PRIMARY KEY (virtual_collection_id, file_id)
) WITHOUT ROWID;
CREATE INDEX virtual_members_page ON virtual_members(virtual_collection_id, order_key, file_id);
CREATE INDEX virtual_members_file ON virtual_members(file_id);
ALTER TABLE pending_intents ADD COLUMN objects TEXT NOT NULL DEFAULT '[]';
";

const MIGRATIONS: [(i64, &str); 6] = [
    (1, SCHEMA_V1),
    (2, SCHEMA_V2),
    (3, SCHEMA_V3),
    (4, SCHEMA_V4),
    (5, SCHEMA_V5),
    (6, SCHEMA_V6),
];

/// The catalog file name of `library_id`: `<uuid>.sqlite`, or `None` when the identifier is
/// not a canonical UUID v4 (ADR 021), so no identifier can name a path outside the catalog
/// directory. Pure.
pub(crate) fn file_name(library_id: &LibraryId) -> Option<String> {
    is_uuid_v4(library_id.as_str())
        .then(|| format!("{}.{CATALOG_FILE_EXTENSION}", library_id.as_str()))
}

/// The library a catalog file name belongs to, or `None` for any other file. Pure.
pub(crate) fn library_of(file_name: &str) -> Option<LibraryId> {
    let stem = file_name.strip_suffix(&format!(".{CATALOG_FILE_EXTENSION}"))?;
    is_uuid_v4(stem)
        .then(|| LibraryId::new(stem).ok())
        .flatten()
}

/// The catalog file of `library_id` under `root`. Pure.
///
/// # Errors
/// [`CatalogError::Failed`] when the identifier is not a canonical UUID v4.
pub(crate) fn file_path(root: &Path, library_id: &LibraryId) -> Result<PathBuf, CatalogError> {
    file_name(library_id)
        .map(|name| root.join(name))
        .ok_or_else(|| failed("library identifier is not a UUID v4"))
}

/// Open (creating if needed, owner-only, never through a symbolic link) the catalog file at
/// `path` in WAL mode with foreign
/// keys on, and bring its schema to [`CATALOG_SCHEMA_VERSION`]. Filesystem and database I/O.
///
/// # Errors
/// [`CatalogError::Unavailable`] when the file cannot be created or opened;
/// [`CatalogError::Failed`] when its schema is newer than this host or migration fails.
pub(crate) fn open_catalog_db(path: &Path) -> Result<Connection, CatalogError> {
    let path = resolve_folders(path).map_err(|e| unavailable("resolve catalog folder", &e))?;
    create_owner_only(&path).map_err(|e| unavailable("create catalog file", &e))?;
    let conn = Connection::open_with_flags(&path, open_flags())
        .map_err(|e| unavailable("open catalog file", &e))?;
    conn.pragma_update(None, "journal_mode", "WAL")
        .map_err(|e| unavailable("set WAL mode", &e))?;
    conn.pragma_update(None, "synchronous", "NORMAL")
        .map_err(|e| unavailable("set synchronous", &e))?;
    conn.pragma_update(None, "foreign_keys", "ON")
        .map_err(|e| unavailable("enable foreign keys", &e))?;
    conn.busy_timeout(BUSY_TIMEOUT)
        .map_err(|e| unavailable("set busy timeout", &e))?;
    migrate(conn)
}

/// SQLite open flags of a catalog file: read-write, create, no URI names, and never follow a
/// symbolic link (`SQLITE_OPEN_NOFOLLOW`), so a link placed where a catalog file belongs is
/// refused by SQLite itself. Pure.
fn open_flags() -> OpenFlags {
    OpenFlags::SQLITE_OPEN_READ_WRITE
        | OpenFlags::SQLITE_OPEN_CREATE
        | OpenFlags::SQLITE_OPEN_NO_MUTEX
        | OpenFlags::SQLITE_OPEN_NOFOLLOW
}

/// Bring the schema of `conn` to [`CATALOG_SCHEMA_VERSION`], applying each missing migration
/// in order, in one transaction. Database I/O.
fn migrate(mut conn: Connection) -> Result<Connection, CatalogError> {
    let version: i64 = conn
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .map_err(|e| failed(format!("read schema version: {e}")))?;
    if version > CATALOG_SCHEMA_VERSION {
        return Err(failed(format!(
            "catalog schema version {version} is newer than this host ({CATALOG_SCHEMA_VERSION})"
        )));
    }
    if version == CATALOG_SCHEMA_VERSION {
        return Ok(conn);
    }
    let tx = conn
        .transaction()
        .map_err(|e| failed(format!("begin migration: {e}")))?;
    for (target, step) in MIGRATIONS.iter().filter(|(target, _)| *target > version) {
        tx.execute_batch(step)
            .map_err(|e| failed(format!("migrate to schema v{target}: {e}")))?;
    }
    tx.pragma_update(None, "user_version", CATALOG_SCHEMA_VERSION)
        .map_err(|e| failed(format!("set schema version: {e}")))?;
    tx.commit()
        .map_err(|e| failed(format!("commit migration: {e}")))?;
    Ok(conn)
}

/// An [`CatalogError::Unavailable`] for `step`. The I/O error's kind and message are kept; a
/// path is never added, so the error carries no path to the API.
fn unavailable(step: &str, err: &dyn std::fmt::Display) -> CatalogError {
    CatalogError::Unavailable(format!("{step}: {err}"))
}
