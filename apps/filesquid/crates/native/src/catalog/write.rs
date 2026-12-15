//! Applying a [`CatalogCommit`] to one library in the aggregate layout (Task DE-1.10;
//! DE-S-009, DE-S-010, API-S-039,
//! [ADR 042](../../../../../../resources/architecture/042-aggregate-objects-and-parent-links.md)):
//!
//! 1. Record durable intent (operation ID, operation, changed objects and expected versions).
//! 2. Check per-object expected revisions against the catalog index.
//! 3. Commit the changed OCFL object versions first.
//! 4. Bring the derived snapshot shards under `extensions/filesquid-snapshot/` up to date.
//! 5. In one SQLite transaction, store the updated index rows (with committed object
//!    versions, derived home collection, logical path, and effective deleted state), the
//!    receipt, the journal entries and the intent's removal.

use super::apply_aggregate::{check_expected_revisions, commit_changes, intent_objects, ApplyCtx};
use super::attach::StoreRefusalSink;
use super::canonical::CanonicalRoot;
use super::history::History;
use super::index_db;
use super::intent::PendingIntent;
use super::placement;
use super::reconcile::deleted_ms;
use super::rows::sql;
use super::{failed, intent, outbox, CommitProbe};
use filesquid_api::canonical::aggregate::library_aggregate_id;
use filesquid_api::canonical::file_object_id;
use filesquid_api::canonical::hierarchy::{EntryKind, LibraryIndex};
use filesquid_api::canonical::refusal::{Attempt, Guard};
use filesquid_api::journal::JournalEntry;
use filesquid_api::library::{
    CatalogChange, CatalogCommit, CatalogError, CommitReceipt, DeletionCause, ExpiryMode,
    LibraryRecord,
};
use filesquid_core::{FileId, LibraryId};
use filesquid_metadata::aggregate::{TYPE_LIBRARY, TYPE_VIRTUAL_COLLECTION};
use rusqlite::{params, Connection, Transaction};
use std::collections::BTreeSet;

/// Whether `commit` creates its library. Pure.
pub(crate) fn creates_library(commit: &CatalogCommit) -> Result<bool, CatalogError> {
    let creates: Vec<(usize, &LibraryRecord)> = commit
        .changes
        .iter()
        .enumerate()
        .filter_map(|(index, change)| match change {
            CatalogChange::CreateLibrary(record) => Some((index, record)),
            _ => None,
        })
        .collect();
    match creates.as_slice() {
        [] => Ok(false),
        [(0, record)] if record.library.id() == &commit.library_id => Ok(true),
        _ => Err(failed("malformed commit: misplaced create-library change")),
    }
}

/// Where a commit stopped when it failed, which decides whether its pending intent stays.
#[derive(Debug)]
pub(crate) struct Stopped {
    /// The failure.
    pub error: CatalogError,
    /// Whether the intent stays pending for reconcile/resume.
    pub keep_intent: bool,
}

impl Stopped {
    /// A failure before any OCFL byte was written.
    pub(crate) fn discard(error: CatalogError) -> Self {
        Self {
            error,
            keep_intent: false,
        }
    }

    /// A failure after which an object version may have been published.
    pub(crate) fn keep(error: CatalogError) -> Self {
        Self {
            error,
            keep_intent: true,
        }
    }
}

/// The canonical side of a commit: storage root, crash probe, provenance recorder, and
/// refusal journal store.
pub(crate) struct Canonical<'a> {
    pub root: &'a CanonicalRoot,
    pub probe: &'a dyn CommitProbe,
    pub history: Option<History<'a>>,
    pub journal: &'a dyn filesquid_api::journal::JournalStore,
}

/// Apply `commit` in the ADR 005 / ADR 042 write order. Database and filesystem I/O.
pub(crate) fn apply_commit(
    conn: &mut Connection,
    commit: &CatalogCommit,
    canonical: &Canonical<'_>,
) -> Result<CommitReceipt, Stopped> {
    let mut index =
        index_db::load_library_index(conn, &commit.library_id).map_err(Stopped::discard)?;
    if index
        .get(library_aggregate_id(&commit.library_id))
        .is_none()
    {
        return Err(Stopped::discard(CatalogError::Conflict));
    }
    check_expected_revisions(&index, commit, commit.journal.time_ms).map_err(Stopped::discard)?;
    let objects = intent_objects(&index, commit);
    let pending = PendingIntent {
        library_id: commit.library_id.clone(),
        operation_id: commit.operation_id.clone(),
        operation: commit.journal.operation.clone(),
        expected_revision: commit.expected_revision.clone(),
        objects,
        recorded_at_ms: commit.journal.time_ms,
    };
    intent::record(conn, &pending).map_err(Stopped::discard)?;
    let result = execute_commit(conn, commit, &mut index, canonical);
    if let Err(stopped) = &result {
        if !stopped.keep_intent {
            discard_intent(conn, commit.operation_id.as_str());
        }
    }
    result
}

/// Execute the object commits, derived snapshot sync, and final SQLite transaction.
fn execute_commit(
    conn: &mut Connection,
    commit: &CatalogCommit,
    index: &mut LibraryIndex,
    canonical: &Canonical<'_>,
) -> Result<CommitReceipt, Stopped> {
    if commit.changes.is_empty() {
        let tx = conn.transaction().map_err(|e| Stopped::discard(sql(e)))?;
        intent::withdraw(&tx, commit.operation_id.as_str()).map_err(Stopped::discard)?;
        tx.commit().map_err(|e| Stopped::discard(sql(e)))?;
        let rev = index
            .get(library_aggregate_id(&commit.library_id))
            .map(|e| e.version.clone())
            .unwrap_or_else(|| commit.expected_revision.as_str().to_string());
        return Ok(CommitReceipt {
            library_id: commit.library_id.clone(),
            revision: rev,
            created_id: commit.created_id.clone(),
            deletion: commit.deletion,
            restored_into: commit.restored_into.clone(),
        });
    }
    let op = commit.operation_id.as_str();
    canonical.probe.before_snapshot(op).map_err(Stopped::keep)?;
    let sink = StoreRefusalSink(canonical.journal);
    let elsewhere = |_: &str| false;
    let guard = Guard {
        attempt: Attempt {
            operation: &commit.journal.operation,
            operation_id: op,
            actor: &commit.journal.actor,
        },
        journal: &sink,
        elsewhere: &elsewhere,
    };
    let ctx = ApplyCtx {
        root: canonical.root,
        history: canonical.history.as_ref(),
        guard: &guard,
        commit,
        now_ms: commit.journal.time_ms,
    };
    let applied = commit_changes(&ctx, index)?;
    canonical
        .probe
        .between_objects_and_snapshot(op)
        .map_err(Stopped::keep)?;
    if !applied.changed.is_empty() {
        canonical
            .root
            .sync_snapshot(index, &applied.changed, &guard, commit.journal.time_ms)
            .map_err(Stopped::keep)?;
    } else if !commit.changes.is_empty() {
        let fresh = canonical.root.read_objects().map_err(Stopped::keep)?;
        *index = fresh.index;
        canonical
            .root
            .rebuild_snapshot(&guard, commit.journal.time_ms)
            .map_err(Stopped::keep)?;
    }
    canonical.probe.after_snapshot(op).map_err(Stopped::keep)?;
    let revision = applied
        .last_version
        .or_else(|| {
            index
                .get(library_aggregate_id(&commit.library_id))
                .map(|e| e.version.clone())
        })
        .unwrap_or_else(|| "v1".to_string());
    let receipt = CommitReceipt {
        library_id: commit.library_id.clone(),
        revision,
        created_id: commit.created_id.clone(),
        deletion: commit.deletion,
        restored_into: commit.restored_into.clone(),
    };
    finish_tx(conn, commit, index, &receipt, &applied.journal_entries).map_err(Stopped::keep)?;
    Ok(receipt)
}

/// Commit the updated index, pending purges, receipt, outbox, and intent removal in one
/// SQLite transaction. Database I/O.
fn finish_tx(
    conn: &mut Connection,
    commit: &CatalogCommit,
    index: &LibraryIndex,
    receipt: &CommitReceipt,
    entries: &[JournalEntry],
) -> Result<(), CatalogError> {
    let tx = conn.transaction().map_err(sql)?;
    sync_index_tables(&tx, &commit.library_id, index)?;
    for change in &commit.changes {
        if let CatalogChange::ExpireFile { file_id, mode } = change {
            record_pending_purge(&tx, file_id, commit, *mode)?;
        }
    }
    store_receipt(&tx, commit.operation_id.as_str(), receipt)?;
    intent::clear(&tx, commit.operation_id.as_str())?;
    for entry in entries {
        outbox::push(&tx, entry)?;
    }
    tx.commit().map_err(sql)
}

/// Synchronise the SQLite v6 index tables (`library`, `aggregates`, `files`,
/// `virtual_members`) with `index` inside `tx`, preserving `repository_id`, `created_order`,
/// and `folder_identity`. Database I/O.
pub(crate) fn sync_index_tables(
    tx: &Transaction<'_>,
    library_id: &LibraryId,
    index: &LibraryIndex,
) -> Result<(), CatalogError> {
    let lib_uuid = library_aggregate_id(library_id);
    if let Some(lib_entry) = index.get(lib_uuid) {
        let retention = lib_entry.retention_days.map(i64::from);
        tx.execute(
            "UPDATE library SET name = ?1, version = ?2, retention_days = ?3",
            params![lib_entry.name, lib_entry.version, retention],
        )
        .map_err(sql)?;
    }
    tx.execute_batch("DELETE FROM virtual_members; DELETE FROM files; DELETE FROM aggregates;")
        .map_err(sql)?;
    sync_aggregates(tx, index)?;
    let placed = sync_files(tx, index)?;
    sync_virtual_members(tx, index, &placed)?;
    Ok(())
}

/// Insert all non-library aggregates from `index` into `aggregates`. Database I/O.
fn sync_aggregates(tx: &Transaction<'_>, index: &LibraryIndex) -> Result<(), CatalogError> {
    let mut aggs: Vec<_> = index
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
        let list_order = i64::try_from(pos + 1).unwrap_or(i64::MAX);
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

/// Insert all placeable files from `index` into `files`; return their IDs. Database I/O.
fn sync_files(
    tx: &Transaction<'_>,
    index: &LibraryIndex,
) -> Result<BTreeSet<String>, CatalogError> {
    let mut files: Vec<_> = index
        .entries()
        .filter(|e| matches!(e.kind, EntryKind::File))
        .collect();
    files.sort_by(|a, b| a.order.cmp(&b.order).then_with(|| a.id.cmp(&b.id)));
    let mut placed = BTreeSet::new();
    let mut stmt = tx
        .prepare(
            "INSERT INTO files
             (id, parent_id, home_collection_id, path, dir_key, name, object_id, list_order,
              order_key, hidden, own_deleted_at_ms, own_purge_after_ms, eff_deleted_at_ms,
              eff_purge_after_ms, deletion_cause, removed_home_title, version)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
        )
        .map_err(sql)?;
    let all_numeric = !files.is_empty()
        && files.iter().all(|e| {
            e.order
                .as_deref()
                .and_then(|s| s.parse::<i64>().ok())
                .is_some()
        });
    for (pos, entry) in files.iter().enumerate() {
        if sync_file_row(&mut stmt, index, entry, pos, all_numeric)? {
            placed.insert(entry.id.clone());
        }
    }
    Ok(placed)
}

/// Insert one placeable file row into `stmt`, returning `false` when unplaceable. Database I/O.
fn sync_file_row(
    stmt: &mut rusqlite::Statement<'_>,
    index: &LibraryIndex,
    entry: &filesquid_api::canonical::hierarchy::Entry,
    pos: usize,
    all_numeric: bool,
) -> Result<bool, CatalogError> {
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
    let list_order = if all_numeric {
        super::reconcile::list_order_of(entry.order.as_deref(), pos)
    } else {
        i64::try_from(pos + 1).unwrap_or(i64::MAX)
    };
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

/// Insert existing virtual-collection memberships in listed order. Database I/O.
fn sync_virtual_members(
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

/// Record the pending OCFL object work for an expired file inside the expiry transaction.
fn record_pending_purge(
    tx: &Transaction<'_>,
    file_id: &FileId,
    commit: &CatalogCommit,
    mode: ExpiryMode,
) -> Result<(), CatalogError> {
    let mode = match mode {
        ExpiryMode::KeepVersionHistory => "keep_version_history",
        ExpiryMode::DeleteAllVersionHistory => "delete_all_version_history",
    };
    tx.execute(
        "INSERT OR REPLACE INTO pending_purges (file_id, operation_id, mode, recorded_at_ms)
         VALUES (?1, ?2, ?3, ?4)",
        params![
            file_id.as_str(),
            commit.operation_id.as_str(),
            mode,
            commit.journal.time_ms,
        ],
    )
    .map(drop)
    .map_err(sql)
}

/// Store the receipt of a committed operation. Database I/O.
fn store_receipt(
    tx: &Transaction<'_>,
    operation_id: &str,
    receipt: &CommitReceipt,
) -> Result<(), CatalogError> {
    let restored = if receipt.restored_into.is_empty() {
        None
    } else {
        Some(
            serde_json::to_string(&receipt.restored_into)
                .map_err(|_| failed("encode restored collections"))?,
        )
    };
    tx.execute(
        "INSERT INTO receipts
         (operation_id, revision, created_id, deleted_at_ms, purge_after_ms, deletion_cause,
          restored_into)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            operation_id,
            receipt.revision,
            receipt.created_id,
            receipt.deletion.map(|d| d.deleted_at_ms),
            receipt.deletion.map(|d| d.purge_after_ms),
            super::rows::cause_column(receipt.deletion),
            restored,
        ],
    )
    .map(drop)
    .map_err(sql)
}

/// Record the canonical folder identity this index was built from. Database I/O.
pub(crate) fn set_folder_identity(conn: &Connection, identity: &str) -> Result<(), CatalogError> {
    conn.execute("UPDATE library SET folder_identity = ?1", params![identity])
        .map(drop)
        .map_err(sql)
}

/// Remove the intent of a commit that published nothing; a failure is logged to stdout.
fn discard_intent(conn: &Connection, operation_id: &str) {
    if let Err(err) = intent::discard(conn, operation_id) {
        tracing::warn!(
            target: super::LOG_TARGET,
            operation = "library.catalog.intent",
            error = ?err,
            "the intent of a failed commit was kept"
        );
    }
}
