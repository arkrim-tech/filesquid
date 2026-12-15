//! Reconciling a library's SQLite catalog index with its file and aggregate OCFL objects at
//! open (Task DE-1.10; DE-S-009, DE-S-010, API-S-039,
//! [ADR 042](../../../../../../resources/architecture/042-aggregate-objects-and-parent-links.md)).
//!
//! The file objects (`files/<id>`) and aggregate objects (`aggregates/<id>`) are canonical.
//! A catalog that is missing, belongs to another folder copy, or whose committed object
//! versions disagree with the objects is rebuilt from them in one SQLite transaction,
//! journaled as `library.reconcile`: receipts are restored from object version messages,
//! intents of published operations are cleared, missed journal entries are replayed into the
//! outbox, and file objects whose parent is missing or invalid are counted as `unregistered`
//! and never placed.

use super::placement;
use super::rows::sql;
use super::{failed, outbox};
use filesquid_api::canonical::aggregate::library_aggregate_id;
use filesquid_api::canonical::hierarchy::{DeletedState, Entry, EntryKind, LibraryIndex};
use filesquid_api::canonical::objects::ObjectsRead;
use filesquid_api::canonical::{file_object_id, OperationRecord};
use filesquid_api::journal::{parse_rfc3339_ms, JournalEntry, Outcome};
use filesquid_api::library::{CatalogError, DeletionCause};
use filesquid_core::{FileId, LibraryId, RepositoryId};
use filesquid_metadata::aggregate::{TYPE_LIBRARY, TYPE_VIRTUAL_COLLECTION};
use rusqlite::{params, Connection, Transaction};
use std::collections::{BTreeMap, BTreeSet};

/// Journal operation of a reconcile that rebuilt the catalog.
pub const RECONCILE_OPERATION: &str = "library.reconcile";

/// Committed object versions currently stored in the SQLite catalog (`id -> version`).
/// Database I/O.
pub(crate) fn load_object_versions(
    conn: &Connection,
) -> Result<BTreeMap<String, String>, CatalogError> {
    let mut versions = BTreeMap::new();
    for query in [
        "SELECT id, version FROM library",
        "SELECT id, version FROM aggregates",
        "SELECT id, version FROM files",
    ] {
        let mut stmt = conn.prepare(query).map_err(sql)?;
        let rows = stmt
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
            .map_err(sql)?;
        for row in rows {
            let (id, ver) = row.map_err(sql)?;
            versions.insert(id, ver);
        }
    }
    Ok(versions)
}

/// Load all `file_id`s currently awaiting physical purge in `pending_purges`. Database I/O.
fn load_pending_purge_ids(conn: &Connection) -> Result<BTreeSet<String>, CatalogError> {
    let mut stmt = conn
        .prepare("SELECT file_id FROM pending_purges")
        .map_err(sql)?;
    let rows = stmt.query_map([], |r| r.get::<_, String>(0)).map_err(sql)?;
    let mut ids = BTreeSet::new();
    for row in rows {
        ids.insert(row.map_err(sql)?);
    }
    Ok(ids)
}

/// Whether the catalog's stored object versions match every placeable object in `read`.
/// Database I/O.
pub(crate) fn index_matches(conn: &Connection, read: &ObjectsRead) -> Result<bool, CatalogError> {
    let stored = load_object_versions(conn)?;
    let pending = load_pending_purge_ids(conn)?;
    let expected = expected_versions(&read.index, &pending);
    Ok(stored == expected)
}

/// Whether file `entry` has a valid parent link, home collection, logical path, and file ID. Pure.
fn is_placeable_file(index: &LibraryIndex, entry: &Entry) -> bool {
    index
        .check_parent(
            &entry.id,
            &EntryKind::File,
            entry.parent_id.as_deref(),
            &|_| false,
        )
        .is_ok()
        && index.home_collection(&entry.id).is_some()
        && index.logical_path(&entry.id).is_some()
        && FileId::new(&entry.id).is_ok()
}

/// Expected `(id -> version)` map of every object in `index` that belongs in the catalog
/// (the library aggregate, every other aggregate, and every placeable file not awaiting purge).
/// Pure.
fn expected_versions(
    index: &LibraryIndex,
    pending_purges: &BTreeSet<String>,
) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for entry in index.entries() {
        let include = match &entry.kind {
            EntryKind::Aggregate(_) => true,
            EntryKind::File => {
                !pending_purges.contains(&entry.id) && is_placeable_file(index, entry)
            }
        };
        if include {
            out.insert(entry.id.clone(), entry.version.clone());
        }
    }
    out
}

/// Rebuild the catalog in `conn` from `read` in one transaction, restoring `operations`
/// receipts, clearing published intents, pushing `replay` journal entries and one
/// `library.reconcile` entry, and returning the count of unregistered file objects (missing
/// or invalid parent). Database I/O.
pub(crate) fn reconcile(
    conn: &mut Connection,
    library_id: &LibraryId,
    repository_id: &RepositoryId,
    read: &ObjectsRead,
    operations: &[OperationRecord],
    replay: &[JournalEntry],
) -> Result<u64, CatalogError> {
    let lib_uuid = library_aggregate_id(library_id);
    let lib_entry = read
        .index
        .get(lib_uuid)
        .filter(|e| e.kind.is_type(TYPE_LIBRARY))
        .ok_or_else(|| failed("library aggregate missing or names another library"))?;
    let tx = conn.transaction().map_err(sql)?;
    let unregistered = rebuild_tables(&tx, library_id, repository_id, lib_entry, &read.index)?;
    restore_receipts(&tx, operations)?;
    clear_published(&tx, operations)?;
    for replayed in replay {
        outbox::push(&tx, replayed)?;
    }
    let entry = reconcile_entry(library_id, &lib_entry.version, unregistered);
    outbox::push(&tx, &entry)?;
    tx.commit().map_err(sql)?;
    Ok(unregistered)
}

/// The journal entry of a reconcile of `library_id` at library-aggregate `version`, naming
/// how many file objects have a missing or invalid parent when non-zero. Pure.
pub(crate) fn reconcile_entry(
    library_id: &LibraryId,
    version: &str,
    unregistered: u64,
) -> JournalEntry {
    let entry = JournalEntry::new(RECONCILE_OPERATION, Outcome::Succeeded)
        .target(library_id.as_str())
        .target(version);
    match unregistered {
        0 => entry,
        count => entry.target(format!("unregistered:{count}")),
    }
}

/// Replace all index tables in `tx` from `index`; answer the count of unplaceable file
/// objects. Database I/O.
fn rebuild_tables(
    tx: &Transaction<'_>,
    library_id: &LibraryId,
    repository_id: &RepositoryId,
    lib_entry: &Entry,
    index: &LibraryIndex,
) -> Result<u64, CatalogError> {
    tx.execute_batch(
        "DELETE FROM virtual_members; DELETE FROM files; DELETE FROM aggregates; DELETE FROM library;",
    )
    .map_err(sql)?;
    let created_order = lib_entry
        .creation
        .as_ref()
        .and_then(|c| parse_rfc3339_ms(&c.created_at))
        .unwrap_or(0);
    let retention = lib_entry.retention_days.map(i64::from);
    tx.execute(
        "INSERT INTO library (singleton, id, repository_id, name, version, created_order, retention_days)
         VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            library_id.as_str(),
            repository_id.as_str(),
            lib_entry.name,
            lib_entry.version,
            created_order,
            retention,
        ],
    )
    .map_err(sql)?;

    insert_aggregates(tx, index)?;
    let (placed, unregistered) = insert_files(tx, index)?;
    insert_virtual_members(tx, index, &placed)?;
    Ok(unregistered)
}

/// Insert every non-library aggregate from `index` into `aggregates`, assigning stable
/// `list_order` values ordered by `(order_key, id)`. Database I/O.
fn insert_aggregates(tx: &Transaction<'_>, index: &LibraryIndex) -> Result<(), CatalogError> {
    let mut aggs: Vec<&Entry> = index
        .entries()
        .filter(|e| matches!(&e.kind, EntryKind::Aggregate(k) if k != TYPE_LIBRARY))
        .collect();
    aggs.sort_by(|a, b| a.order.cmp(&b.order).then_with(|| a.id.cmp(&b.id)));
    let mut stmt = tx
        .prepare(
            "INSERT INTO aggregates
             (id, kind, title, parent_id, hidden, own_deleted_at_ms, own_purge_after_ms,
              eff_deleted_at_ms, eff_purge_after_ms, order_key, list_order, version)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        )
        .map_err(sql)?;
    for (pos, entry) in aggs.iter().enumerate() {
        let EntryKind::Aggregate(kind) = &entry.kind else {
            continue;
        };
        let (own_del, own_purge) = deleted_ms(entry.deleted.as_ref());
        let (eff_del, eff_purge) = deleted_ms(index.effective_deleted(&entry.id).as_ref());
        let list_order = list_order_of(entry.order.as_deref(), pos);
        stmt.execute(params![
            entry.id,
            kind,
            entry.name,
            entry.parent_id,
            i64::from(entry.hidden),
            own_del,
            own_purge,
            eff_del,
            eff_purge,
            entry.order,
            list_order,
            entry.version,
        ])
        .map_err(sql)?;
    }
    Ok(())
}

/// Derive integer `list_order` from numeric `order_key`, falling back to 1-based `pos`. Pure.
pub(crate) fn list_order_of(order_key: Option<&str>, pos: usize) -> i64 {
    order_key
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or_else(|| i64::try_from(pos + 1).unwrap_or(i64::MAX))
}

/// Insert every placeable file from `index` into `files`; return the set of placed file IDs
/// and the count of files with missing or invalid parents (never placed). Database I/O.
fn insert_files(
    tx: &Transaction<'_>,
    index: &LibraryIndex,
) -> Result<(BTreeSet<String>, u64), CatalogError> {
    let pending_purges = load_pending_purge_ids(tx)?;
    let mut files: Vec<&Entry> = index
        .entries()
        .filter(|e| matches!(e.kind, EntryKind::File) && !pending_purges.contains(&e.id))
        .collect();
    files.sort_by(|a, b| a.order.cmp(&b.order).then_with(|| a.id.cmp(&b.id)));
    let mut placed = BTreeSet::new();
    let mut unregistered = 0u64;
    let mut stmt = tx
        .prepare(
            "INSERT INTO files
             (id, parent_id, home_collection_id, path, dir_key, name, object_id, list_order,
              order_key, hidden, own_deleted_at_ms, own_purge_after_ms, eff_deleted_at_ms,
              eff_purge_after_ms, deletion_cause, removed_home_title, version)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
        )
        .map_err(sql)?;
    for (pos, entry) in files.iter().enumerate() {
        if insert_file_row(&mut stmt, index, entry, pos)? {
            placed.insert(entry.id.clone());
        } else {
            unregistered += 1;
        }
    }
    Ok((placed, unregistered))
}

/// Validate and insert one file row into `stmt`, returning `false` when the file is
/// unplaceable (missing or invalid parent). Database I/O.
fn insert_file_row(
    stmt: &mut rusqlite::Statement<'_>,
    index: &LibraryIndex,
    entry: &Entry,
    pos: usize,
) -> Result<bool, CatalogError> {
    if !is_placeable_file(index, entry) {
        return Ok(false);
    }
    let (Some(parent_id), Some(home_id), Some(path), Ok(fid)) = (
        entry.parent_id.as_deref(),
        index.home_collection(&entry.id),
        index.logical_path(&entry.id),
        FileId::new(&entry.id),
    ) else {
        return Ok(false);
    };
    let (dir_key, name) = placement::split(&path);
    let (own_del, own_purge) = deleted_ms(entry.deleted.as_ref());
    let eff = index.effective_deleted(&entry.id);
    let (eff_del, eff_purge) = deleted_ms(eff.as_ref());
    let cause = match (entry.deleted.is_some(), eff.is_some()) {
        (false, true) => Some(DeletionCause::WithCollection.as_str()),
        _ => None,
    };
    let removed_home_title = index
        .effective_deleted(home_id)
        .and_then(|_| index.get(home_id).map(|h| h.name.as_str()));
    let list_order = list_order_of(entry.order.as_deref(), pos);
    stmt.execute(params![
        entry.id,
        parent_id,
        home_id,
        path,
        dir_key,
        name,
        file_object_id(&fid),
        list_order,
        entry.order,
        i64::from(entry.hidden),
        own_del,
        own_purge,
        eff_del,
        eff_purge,
        cause,
        removed_home_title,
        entry.version,
    ])
    .map_err(sql)?;
    Ok(true)
}

/// Insert existing virtual-collection memberships in listed order, skipping purged/missing
/// files (ADR 042 Decision 10). Database I/O.
fn insert_virtual_members(
    tx: &Transaction<'_>,
    index: &LibraryIndex,
    placed: &BTreeSet<String>,
) -> Result<(), CatalogError> {
    let mut stmt = tx
        .prepare(
            "INSERT OR IGNORE INTO virtual_members (virtual_collection_id, file_id, order_key)
             VALUES (?1, ?2, ?3)",
        )
        .map_err(sql)?;
    for entry in index.entries() {
        if !entry.kind.is_type(TYPE_VIRTUAL_COLLECTION) {
            continue;
        }
        let mut order = 1i64;
        for member in index.listed_members(&entry.id) {
            if !placed.contains(member) {
                continue;
            }
            stmt.execute(params![entry.id, member, order])
                .map_err(sql)?;
            order += 1;
        }
    }
    Ok(())
}

/// Convert a [`DeletedState`] into `(deleted_at_ms, purge_after_ms)`. Pure.
pub(crate) fn deleted_ms(state: Option<&DeletedState>) -> (Option<i64>, Option<i64>) {
    match state {
        Some(d) => match (
            parse_rfc3339_ms(&d.deleted_at),
            parse_rfc3339_ms(&d.purge_after),
        ) {
            (Some(del), Some(purge)) => (Some(del), Some(purge)),
            _ => (None, None),
        },
        None => (None, None),
    }
}

/// Store the receipt of every published operation the catalog does not hold yet.
/// Database I/O.
fn restore_receipts(
    tx: &Transaction<'_>,
    operations: &[OperationRecord],
) -> Result<(), CatalogError> {
    let mut stmt = tx
        .prepare(
            "INSERT OR IGNORE INTO receipts
             (operation_id, revision, created_id, deleted_at_ms, purge_after_ms, deletion_cause)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        )
        .map_err(sql)?;
    for op in operations {
        stmt.execute(params![
            op.operation_id,
            op.revision,
            op.created_id,
            op.deletion.map(|d| d.deleted_at_ms),
            op.deletion.map(|d| d.purge_after_ms),
            super::rows::cause_column(op.deletion),
        ])
        .map_err(sql)?;
    }
    Ok(())
}

/// Empty an index built from another folder that holds no objects yet. Database I/O.
pub(crate) fn clear_index(conn: &mut Connection) -> Result<(), CatalogError> {
    let tx = conn.transaction().map_err(sql)?;
    tx.execute_batch(
        "DELETE FROM virtual_members; DELETE FROM files; DELETE FROM aggregates;
         DELETE FROM library; DELETE FROM receipts; DELETE FROM pending_intents;",
    )
    .map_err(sql)?;
    tx.commit().map_err(sql)
}

/// Remove the intents of published operations. Database I/O.
fn clear_published(
    tx: &Transaction<'_>,
    operations: &[OperationRecord],
) -> Result<(), CatalogError> {
    let mut stmt = tx
        .prepare("DELETE FROM pending_intents WHERE operation_id = ?1")
        .map_err(sql)?;
    for op in operations {
        stmt.execute(params![op.operation_id]).map_err(sql)?;
    }
    Ok(())
}
