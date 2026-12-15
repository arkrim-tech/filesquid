//! Bridging the SQLite v6 index tables (`library`, `aggregates`, `files`, `virtual_members`)
//! and `filesquid_api::canonical::hierarchy::LibraryIndex` (Task DE-1.10; DE-S-009,
//! API-S-039, ADR 042).

use super::rows::sql;
use filesquid_api::canonical::hierarchy::{
    DeletedState, DeletionPreview, Entry, EntryKind, LibraryIndex,
};
use filesquid_api::journal::format_rfc3339_ms;
use filesquid_api::library::CatalogError;
use filesquid_core::LibraryId;
use filesquid_metadata::aggregate::{Creation, TYPE_LIBRARY, TYPE_VIRTUAL_COLLECTION};
use rusqlite::{params, Connection, OptionalExtension};
use std::collections::BTreeMap;

/// Current head version of `object_id` stored in `conn` (`library`, `aggregates`, or `files`),
/// or `None` when absent. Database I/O.
pub(crate) fn object_revision(
    conn: &Connection,
    object_id: &str,
) -> Result<Option<String>, CatalogError> {
    for query in [
        "SELECT version FROM library WHERE id = ?1",
        "SELECT version FROM aggregates WHERE id = ?1",
        "SELECT version FROM files WHERE id = ?1",
    ] {
        if let Some(ver) = conn
            .query_row(query, params![object_id], |r| r.get::<_, String>(0))
            .optional()
            .map_err(sql)?
        {
            return Ok(Some(ver));
        }
    }
    Ok(None)
}

/// Whether `aggregate_id` is in the effective deleted state (`Some(true)`), live
/// (`Some(false)`), or not found (`None`). Database I/O.
pub(crate) fn is_aggregate_deleted(
    conn: &Connection,
    aggregate_id: &str,
) -> Result<Option<bool>, CatalogError> {
    let row: Option<Option<i64>> = conn
        .query_row(
            "SELECT eff_deleted_at_ms FROM aggregates WHERE id = ?1",
            params![aggregate_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(sql)?;
    Ok(row.map(|del| del.is_some()))
}

/// Whether any unexpired, non-permanently-deleted file or aggregate names `aggregate_id` as
/// its `parent_id`. Database I/O.
pub(crate) fn has_live_children(
    conn: &Connection,
    aggregate_id: &str,
) -> Result<bool, CatalogError> {
    let has_agg: bool = conn
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM aggregates WHERE parent_id = ?1)",
            params![aggregate_id],
            |r| r.get(0),
        )
        .map_err(sql)?;
    if has_agg {
        return Ok(true);
    }
    conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM files WHERE parent_id = ?1)",
        params![aggregate_id],
        |r| r.get(0),
    )
    .map_err(sql)
}

/// Read-only deletion preview of `aggregate_id` in `library_id` (capped at 1,000 listed
/// other aggregates with total count, API-S-039). Database I/O.
pub(crate) fn deletion_preview(
    conn: &Connection,
    library_id: &LibraryId,
    aggregate_id: &str,
) -> Result<Option<DeletionPreview>, CatalogError> {
    let index = load_library_index(conn, library_id)?;
    Ok(index.deletion_preview(aggregate_id))
}

/// Reconstruct a [`LibraryIndex`] from the SQLite v6 index tables of `conn`. Database I/O.
pub(crate) fn load_library_index(
    conn: &Connection,
    library_id: &LibraryId,
) -> Result<LibraryIndex, CatalogError> {
    let mut index = LibraryIndex::new(library_id.as_str());
    load_library_entry(conn, &mut index)?;
    let members = load_virtual_members_map(conn)?;
    load_aggregate_entries(conn, &members, &mut index)?;
    load_file_entries(conn, &mut index)?;
    Ok(index)
}

/// Load the `library` aggregate row into `index`. Database I/O.
fn load_library_entry(conn: &Connection, index: &mut LibraryIndex) -> Result<(), CatalogError> {
    type LibRow = (String, String, String, i64, Option<i64>);
    let row: Option<LibRow> = conn
        .query_row(
            "SELECT id, name, version, created_order, retention_days FROM library",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )
        .optional()
        .map_err(sql)?;
    let Some((id, name, version, created_order, retention)) = row else {
        return Ok(());
    };
    let creation = Creation {
        created_at: format_rfc3339_ms(created_order),
        filesquid_version: env!("CARGO_PKG_VERSION").to_string(),
        filesquid_build: "desktop".to_string(),
        distribution: "filesquid".to_string(),
    };
    let retention_days = retention
        .map(|d| {
            let days =
                u32::try_from(d).map_err(|_| super::failed("invalid stored retention_days"))?;
            if !(1..=3_650).contains(&days) {
                return Err(super::failed("stored retention_days out of range"));
            }
            Ok(days)
        })
        .transpose()?;
    index.apply(Entry {
        id,
        kind: EntryKind::Aggregate(TYPE_LIBRARY.to_string()),
        name,
        parent_id: None,
        hidden: false,
        deleted: None,
        order: None,
        members: Vec::new(),
        creation: Some(creation),
        retention_days,
        version,
    });
    Ok(())
}

/// Load all virtual-collection member lists in order, keyed by virtual collection ID.
/// Database I/O.
fn load_virtual_members_map(
    conn: &Connection,
) -> Result<BTreeMap<String, Vec<String>>, CatalogError> {
    let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut stmt = conn
        .prepare(
            "SELECT virtual_collection_id, file_id FROM virtual_members
             ORDER BY virtual_collection_id, order_key, file_id",
        )
        .map_err(sql)?;
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
        .map_err(sql)?;
    for row in rows {
        let (vc_id, file_id) = row.map_err(sql)?;
        map.entry(vc_id).or_default().push(file_id);
    }
    Ok(map)
}

/// Load all non-library aggregate rows into `index`. Database I/O.
fn load_aggregate_entries(
    conn: &Connection,
    members: &BTreeMap<String, Vec<String>>,
    index: &mut LibraryIndex,
) -> Result<(), CatalogError> {
    type AggRow = (
        String,
        String,
        String,
        Option<String>,
        bool,
        Option<i64>,
        Option<i64>,
        Option<String>,
        String,
    );
    let mut stmt = conn
        .prepare(
            "SELECT id, kind, title, parent_id, hidden, own_deleted_at_ms, own_purge_after_ms,
                    order_key, version
             FROM aggregates",
        )
        .map_err(sql)?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
                r.get(6)?,
                r.get(7)?,
                r.get(8)?,
            ))
        })
        .map_err(sql)?;
    for row in rows {
        let (id, kind, name, parent_id, hidden, del, purge, order, version): AggRow =
            row.map_err(sql)?;
        let vc_members = if kind == TYPE_VIRTUAL_COLLECTION {
            members.get(&id).cloned().unwrap_or_default()
        } else {
            Vec::new()
        };
        index.apply(Entry {
            id,
            kind: EntryKind::Aggregate(kind),
            name,
            parent_id,
            hidden,
            deleted: deleted_state(del, purge),
            order,
            members: vc_members,
            creation: None,
            retention_days: None,
            version,
        });
    }
    Ok(())
}

/// Load all file rows into `index`. Database I/O.
fn load_file_entries(conn: &Connection, index: &mut LibraryIndex) -> Result<(), CatalogError> {
    type FileLoadRow = (
        String,
        String,
        Option<String>,
        bool,
        Option<i64>,
        Option<i64>,
        Option<String>,
        String,
    );
    let mut stmt = conn
        .prepare(
            "SELECT id, parent_id, name, hidden, own_deleted_at_ms, own_purge_after_ms,
                    order_key, version
             FROM files",
        )
        .map_err(sql)?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
                r.get(6)?,
                r.get(7)?,
            ))
        })
        .map_err(sql)?;
    for row in rows {
        let (id, parent_id, name, hidden, del, purge, order, version): FileLoadRow =
            row.map_err(sql)?;
        let file_name = name.unwrap_or_else(|| id.clone());
        index.apply(Entry {
            id,
            kind: EntryKind::File,
            name: file_name,
            parent_id: Some(parent_id),
            hidden,
            deleted: deleted_state(del, purge),
            order,
            members: Vec::new(),
            creation: None,
            retention_days: None,
            version,
        });
    }
    Ok(())
}

/// Convert optional millisecond timestamps to [`DeletedState`]. Pure.
fn deleted_state(del: Option<i64>, purge: Option<i64>) -> Option<DeletedState> {
    Some(DeletedState {
        deleted_at: format_rfc3339_ms(del?),
        purge_after: format_rfc3339_ms(purge?),
    })
}
