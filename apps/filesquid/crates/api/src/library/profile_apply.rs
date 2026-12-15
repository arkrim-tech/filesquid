//! Commit application for [`super::profile_catalog::ProfileCatalog`] (Task API-F2.37;
//! API-S-039, ADR 042).

use super::catalog::{CatalogChange, CatalogCommit, CatalogError, CommitReceipt, LibraryRecord};
use super::expiry::PendingPurge;
use super::policy::{Deletion, ExpiryMode, FileState};
use super::profile_catalog::{drive, CatalogState, ProfileCatalog};
use crate::canonical::aggregate::library_aggregate_id;
use crate::canonical::hierarchy::LibraryIndex;
use crate::canonical::layout::file_object_root;
use crate::canonical::message::{operation_message, OperationRecord};
use crate::canonical::profile::{ItemRecord, Profile};
use crate::canonical::refusal::{Attempt, Guard, ProfileError, RefusalJournal};
use crate::canonical::{read_file_original, OwnerReadable};
use crate::history::{version_user, CommitOperation, CommitRecorder};
use crate::journal::{format_rfc3339_ms, JournalEntry};
use crate::journal_writer::JournalSender;
use filesquid_core::{
    Collection, CollectionId, FileId, OperationKind, VirtualCollection, VirtualCollectionId,
    VirtualMembership,
};
use filesquid_metadata::aggregate::{
    AggregateRecord, Creation, TYPE_COLLECTION, TYPE_VIRTUAL_COLLECTION,
};
use filesquid_metadata::file_record::FileRecord;
use filesquid_metadata::store::ocfl::CommitOptions;
use filesquid_ocfl::inventory::User;
use filesquid_ocfl::storage::StorageBackend;
use filesquid_ocfl::write::{rfc3339_utc, Clock, VersionReservations};
use std::collections::BTreeSet;

/// Fixed clock for one commit instant.
#[derive(Clone, Copy)]
pub(super) struct FixedClock(pub(super) i64);

impl Clock for FixedClock {
    fn now_millis(&self) -> Option<u64> {
        u64::try_from(self.0).ok()
    }
}

/// Adapts [`JournalSender`] to [`RefusalJournal`].
pub(super) struct JournalSink<'a>(pub(super) &'a JournalSender);

impl RefusalJournal for JournalSink<'_> {
    fn record(&self, entry: JournalEntry) {
        self.0.send(entry);
    }
}

/// Shared commit context passed to per-change helpers.
struct CommitCtx<'a, B, R, S>
where
    B: StorageBackend + 'static,
    R: VersionReservations + 'static,
    S: StorageBackend + 'static,
{
    catalog: &'a ProfileCatalog<B, R, S>,
    profile: &'a Profile<'a, B, R, S, FixedClock>,
    op_id: &'a str,
    actor: &'a str,
    now: i64,
    guard: &'a Guard<'a>,
}

/// Apply `commit` to `catalog`, writing real OCFL object versions and updating the derived
/// snapshot under `extensions/filesquid-snapshot/`.
pub(super) fn apply_changes<B, R, S>(
    catalog: &ProfileCatalog<B, R, S>,
    commit: CatalogCommit,
) -> Result<CommitReceipt, CatalogError>
where
    B: StorageBackend + 'static,
    R: VersionReservations + 'static,
    S: StorageBackend + 'static,
{
    let mut state = catalog.lock();
    if let Some(receipt) = state.receipts.get(commit.operation_id.as_str()).cloned() {
        return Ok(receipt);
    }
    let now = (catalog.clock)();
    let op_id = commit.operation_id.as_str().to_string();
    recheck_expected_revision(&state, &commit, now)?;
    if commit.changes.is_empty() {
        return Ok(noop_receipt(&state, commit));
    }
    let profile = catalog.profile(&commit.library_id, now);
    let sink = JournalSink(&catalog.journal);
    let elsewhere = |_: &str| false;
    let guard = Guard {
        attempt: Attempt {
            operation: &commit.journal.operation,
            operation_id: &op_id,
            actor: &commit.journal.actor,
        },
        journal: &sink,
        elsewhere: &elsewhere,
    };
    let ctx = CommitCtx {
        catalog,
        profile: &profile,
        op_id: &op_id,
        actor: &commit.journal.actor,
        now,
        guard: &guard,
    };
    let mut last_rev: Option<String> = None;
    for change in &commit.changes {
        if let Some(rev) = apply_one(&ctx, &mut state, change)? {
            last_rev = Some(rev);
        }
    }
    let revision = last_rev
        .or_else(|| lib_head_version(&state, &commit.library_id))
        .unwrap_or_else(|| "v1".to_string());
    let receipt = CommitReceipt {
        library_id: commit.library_id,
        revision,
        created_id: commit.created_id,
        deletion: commit.deletion,
        restored_into: commit.restored_into,
    };
    catalog.journal.send(commit.journal);
    state.receipts.insert(op_id, receipt.clone());
    Ok(receipt)
}

/// Receipt for a no-op commit that writes no OCFL version and no journal entry.
fn noop_receipt(state: &CatalogState, commit: CatalogCommit) -> CommitReceipt {
    let revision = lib_head_version(state, &commit.library_id)
        .unwrap_or_else(|| commit.expected_revision.as_str().to_string());
    CommitReceipt {
        library_id: commit.library_id,
        revision,
        created_id: commit.created_id,
        deletion: commit.deletion,
        restored_into: commit.restored_into,
    }
}

/// Current head version of the library aggregate, when loaded.
fn lib_head_version(
    state: &CatalogState,
    library_id: &filesquid_core::LibraryId,
) -> Option<String> {
    state
        .index
        .as_ref()
        .and_then(|i| i.get(library_aggregate_id(library_id)))
        .map(|e| e.version.clone())
}

/// Recheck `commit.expected_revision` under `state` lock before applying any change, so
/// concurrent planners cannot both pass the planner check and commit a stale edit, and
/// revalidate that expired files are still effectively deleted and due.
fn recheck_expected_revision(
    state: &CatalogState,
    commit: &CatalogCommit,
    now_ms: i64,
) -> Result<(), CatalogError> {
    let expected = commit.expected_revision.as_str();
    let is_create_lib = commit
        .changes
        .iter()
        .any(|c| matches!(c, CatalogChange::CreateLibrary(_)));
    if is_create_lib {
        return if state.index.is_none() && expected == "0" {
            Ok(())
        } else {
            Err(CatalogError::Conflict)
        };
    }
    let Some(idx) = state.index.as_ref() else {
        return Err(CatalogError::Conflict);
    };
    let has_rehome = commit
        .changes
        .iter()
        .any(|c| matches!(c, CatalogChange::RehomeFile { .. }));
    let now_rfc = format_rfc3339_ms(now_ms);
    for change in &commit.changes {
        if !change_matches_expected(
            idx,
            &commit.library_id,
            change,
            expected,
            has_rehome,
            &now_rfc,
        ) {
            return Err(CatalogError::Conflict);
        }
    }
    Ok(())
}

/// Whether `change` is compatible with `expected` against `idx`. Pure.
fn change_matches_expected(
    idx: &LibraryIndex,
    lib: &filesquid_core::LibraryId,
    change: &CatalogChange,
    expected: &str,
    has_rehome: bool,
    now_rfc: &str,
) -> bool {
    let head = |id: &str| idx.get(id).map(|e| e.version.as_str());
    match change {
        CatalogChange::PutCollection(c) => match head(c.id().as_str()) {
            Some(v) => v == expected,
            None => expected == "0" || has_rehome,
        },
        CatalogChange::PutVirtualCollection(v) => match head(v.id().as_str()) {
            Some(ver) => ver == expected,
            None => expected == "0",
        },
        CatalogChange::RemoveVirtualCollection(id) => head(id.as_str()) == Some(expected),
        CatalogChange::AddVirtualMember(m) => {
            head(m.virtual_collection_id().as_str()) == Some(expected)
        }
        CatalogChange::RemoveVirtualMember {
            virtual_collection_id,
            ..
        } => head(virtual_collection_id.as_str()) == Some(expected),
        CatalogChange::DeleteAggregate { aggregate_id, .. }
        | CatalogChange::PurgeAggregate(aggregate_id) => head(aggregate_id) == Some(expected),
        CatalogChange::SetRetention(_) => head(library_aggregate_id(lib)) == Some(expected),
        CatalogChange::SetFileState { file_id, .. }
        | CatalogChange::RehomeFile { file_id, .. }
        | CatalogChange::PurgeFile(file_id) => head(file_id.as_str()) == Some(expected),
        CatalogChange::ReorderItem { item_id, .. } => head(item_id) == Some(expected),
        CatalogChange::ExpireFile { file_id, .. } => idx
            .effective_deleted(file_id.as_str())
            .is_some_and(|d| d.purge_after.as_str() <= now_rfc),
        CatalogChange::CreateLibrary(_)
        | CatalogChange::RemoveCollection(_)
        | CatalogChange::DeleteCollectionFiles { .. } => true,
    }
}

/// Dispatch one [`CatalogChange`] to its focused helper.
fn apply_one<B, R, S>(
    ctx: &CommitCtx<'_, B, R, S>,
    state: &mut CatalogState,
    change: &CatalogChange,
) -> Result<Option<String>, CatalogError>
where
    B: StorageBackend + 'static,
    R: VersionReservations + 'static,
    S: StorageBackend + 'static,
{
    match change {
        CatalogChange::CreateLibrary(record) => apply_create_library(ctx, state, record),
        CatalogChange::PutCollection(col) => apply_put_collection(ctx, state, col),
        CatalogChange::PutVirtualCollection(vc) => apply_put_virtual_collection(ctx, state, vc),
        CatalogChange::AddVirtualMember(m) => apply_add_virtual_member(ctx, state, m),
        CatalogChange::RemoveVirtualMember {
            virtual_collection_id,
            file_id,
        } => apply_remove_virtual_member(ctx, state, virtual_collection_id, file_id),
        CatalogChange::DeleteAggregate {
            aggregate_id,
            deletion,
        } => apply_delete_aggregate(ctx, state, aggregate_id, *deletion),
        CatalogChange::PurgeAggregate(aggregate_id) => {
            let idx = need_index(state)?;
            drive(
                ctx.profile
                    .delete_aggregate_permanently(idx, aggregate_id, ctx.guard),
            )?
            .map_err(map_profile_err)?;
            Ok(None)
        }
        CatalogChange::SetRetention(days) => apply_set_retention(ctx, state, *days),
        CatalogChange::SetFileState { file_id, state: fs } => {
            apply_set_file_state(ctx, state, file_id, fs)
        }
        CatalogChange::RehomeFile {
            file_id,
            collection_id,
        } => apply_rehome_file(ctx, state, file_id, collection_id),
        CatalogChange::ReorderItem { item_id, order_key } => {
            apply_reorder_item(ctx, state, item_id, order_key.as_deref())
        }
        CatalogChange::ExpireFile { file_id, mode } => {
            apply_expire_file(ctx, state, file_id, *mode)
        }
        CatalogChange::PurgeFile(file_id) => apply_purge_file(ctx, state, file_id),
        CatalogChange::RemoveVirtualCollection(id) => {
            apply_remove_virtual_collection(ctx, state, id)
        }
        CatalogChange::RemoveCollection(_) | CatalogChange::DeleteCollectionFiles { .. } => {
            Err(CatalogError::Failed(
                "legacy collection removal change is not supported in aggregate mode".into(),
            ))
        }
    }
}

/// Remove a virtual collection aggregate object and sync the derived snapshot.
fn apply_remove_virtual_collection<B, R, S>(
    ctx: &CommitCtx<'_, B, R, S>,
    state: &mut CatalogState,
    id: &VirtualCollectionId,
) -> Result<Option<String>, CatalogError>
where
    B: StorageBackend + 'static,
    R: VersionReservations + 'static,
    S: StorageBackend + 'static,
{
    let idx = need_index(state)?;
    let root = crate::canonical::aggregate::aggregate_object_root(id.as_str())
        .map_err(|e| CatalogError::Failed(e.code().to_string()))?;
    drive(crate::canonical::tombstone::delete_object(
        ctx.catalog.storage.as_ref(),
        &root,
    ))?
    .map_err(|e| CatalogError::Unavailable(e.code().to_string()))?;
    let changed = idx.remove(id.as_str());
    let _ = drive(ctx.profile.sync_snapshot(idx, &changed, ctx.guard))?.map_err(map_profile_err)?;
    Ok(None)
}

/// Create the library aggregate object and initialize the derived snapshot.
fn apply_create_library<B, R, S>(
    ctx: &CommitCtx<'_, B, R, S>,
    state: &mut CatalogState,
    record: &LibraryRecord,
) -> Result<Option<String>, CatalogError>
where
    B: StorageBackend + 'static,
    R: VersionReservations + 'static,
    S: StorageBackend + 'static,
{
    if state.index.is_some() {
        return Err(CatalogError::Conflict);
    }
    ctx.catalog.ensure_declared()?;
    let creation = Creation {
        created_at: rfc3339_utc(u64::try_from(ctx.now).unwrap_or(0)),
        filesquid_version: env!("CARGO_PKG_VERSION").to_string(),
        filesquid_build: "dev".to_string(),
        distribution: "filesquid".to_string(),
    };
    let (bound, user) = prov_bound(ctx, OperationKind::MetadataEdit)?;
    let opts = make_options(ctx.op_id, OperationKind::MetadataEdit, user, bound.as_ref());
    let idx = drive(
        ctx.profile
            .create_library(&record.name, creation, &opts, ctx.guard),
    )?
    .map_err(map_profile_err)?;
    let rev = idx
        .get(library_aggregate_id(record.library.id()))
        .map(|e| e.version.clone());
    state.library_id = Some(record.library.id().clone());
    state.repository_id = Some(record.library.repository_id().clone());
    state.index = Some(idx);
    Ok(rev)
}

/// Create or rename a collection aggregate.
fn apply_put_collection<B, R, S>(
    ctx: &CommitCtx<'_, B, R, S>,
    state: &mut CatalogState,
    col: &Collection,
) -> Result<Option<String>, CatalogError>
where
    B: StorageBackend + 'static,
    R: VersionReservations + 'static,
    S: StorageBackend + 'static,
{
    let idx = need_index(state)?;
    let record =
        match drive(ctx.profile.read_aggregate(col.id().as_str()))?.map_err(map_profile_err)? {
            Some((mut existing, _)) => {
                existing
                    .set_title(col.title())
                    .map_err(|e| CatalogError::Failed(e.to_string()))?;
                existing
            }
            None => AggregateRecord::new(col.id().as_str(), TYPE_COLLECTION, col.title())
                .map_err(|e| CatalogError::Failed(e.to_string()))?,
        };
    commit_aggregate(ctx, idx, record, OperationKind::MetadataEdit)
}

/// Create or rename a virtual collection aggregate.
fn apply_put_virtual_collection<B, R, S>(
    ctx: &CommitCtx<'_, B, R, S>,
    state: &mut CatalogState,
    vc: &VirtualCollection,
) -> Result<Option<String>, CatalogError>
where
    B: StorageBackend + 'static,
    R: VersionReservations + 'static,
    S: StorageBackend + 'static,
{
    let idx = need_index(state)?;
    let record =
        match drive(ctx.profile.read_aggregate(vc.id().as_str()))?.map_err(map_profile_err)? {
            Some((mut existing, _)) => {
                existing
                    .set_title(vc.title())
                    .map_err(|e| CatalogError::Failed(e.to_string()))?;
                existing
            }
            None => AggregateRecord::new(vc.id().as_str(), TYPE_VIRTUAL_COLLECTION, vc.title())
                .map_err(|e| CatalogError::Failed(e.to_string()))?,
        };
    commit_aggregate(ctx, idx, record, OperationKind::MetadataEdit)
}

/// Add a member to a virtual collection aggregate.
fn apply_add_virtual_member<B, R, S>(
    ctx: &CommitCtx<'_, B, R, S>,
    state: &mut CatalogState,
    m: &VirtualMembership,
) -> Result<Option<String>, CatalogError>
where
    B: StorageBackend + 'static,
    R: VersionReservations + 'static,
    S: StorageBackend + 'static,
{
    let idx = need_index(state)?;
    let (mut record, _) = drive(
        ctx.profile
            .read_aggregate(m.virtual_collection_id().as_str()),
    )?
    .map_err(map_profile_err)?
    .ok_or_else(|| CatalogError::Failed("virtual collection absent".into()))?;
    let mut members = record.members().to_vec();
    let fid = m.file_id().as_str().to_string();
    if !members.contains(&fid) {
        members.push(fid);
    }
    record
        .set_members(members)
        .map_err(|e| CatalogError::Failed(e.to_string()))?;
    let record = idx
        .without_gone_members(record)
        .map_err(|e| CatalogError::Failed(e.to_string()))?;
    commit_aggregate(ctx, idx, record, OperationKind::MetadataEdit)
}

/// Remove a member from a virtual collection aggregate.
fn apply_remove_virtual_member<B, R, S>(
    ctx: &CommitCtx<'_, B, R, S>,
    state: &mut CatalogState,
    vc_id: &VirtualCollectionId,
    file_id: &FileId,
) -> Result<Option<String>, CatalogError>
where
    B: StorageBackend + 'static,
    R: VersionReservations + 'static,
    S: StorageBackend + 'static,
{
    let idx = need_index(state)?;
    let (mut record, _) = drive(ctx.profile.read_aggregate(vc_id.as_str()))?
        .map_err(map_profile_err)?
        .ok_or_else(|| CatalogError::Failed("virtual collection absent".into()))?;
    let members: Vec<String> = record
        .members()
        .iter()
        .filter(|id| id.as_str() != file_id.as_str())
        .cloned()
        .collect();
    record
        .set_members(members)
        .map_err(|e| CatalogError::Failed(e.to_string()))?;
    commit_aggregate(ctx, idx, record, OperationKind::MetadataEdit)
}

/// Mark an aggregate deleted by writing one version of that aggregate only.
fn apply_delete_aggregate<B, R, S>(
    ctx: &CommitCtx<'_, B, R, S>,
    state: &mut CatalogState,
    aggregate_id: &str,
    deletion: Deletion,
) -> Result<Option<String>, CatalogError>
where
    B: StorageBackend + 'static,
    R: VersionReservations + 'static,
    S: StorageBackend + 'static,
{
    let idx = need_index(state)?;
    let (mut record, _) = drive(ctx.profile.read_aggregate(aggregate_id))?
        .map_err(map_profile_err)?
        .ok_or_else(|| CatalogError::Failed("aggregate absent".into()))?;
    let del_at = format_rfc3339_ms(deletion.deleted_at_ms);
    let purge_at = format_rfc3339_ms(deletion.purge_after_ms);
    record
        .item_mut()
        .set_deleted(&del_at, &purge_at)
        .map_err(|e| CatalogError::Failed(e.to_string()))?;
    commit_aggregate(ctx, idx, record, OperationKind::Delete)
}

/// Store the library retention period on the library aggregate.
fn apply_set_retention<B, R, S>(
    ctx: &CommitCtx<'_, B, R, S>,
    state: &mut CatalogState,
    days: Option<u32>,
) -> Result<Option<String>, CatalogError>
where
    B: StorageBackend + 'static,
    R: VersionReservations + 'static,
    S: StorageBackend + 'static,
{
    let idx = need_index(state)?;
    let lib_id = idx.library_id().to_string();
    let (mut record, _) = drive(ctx.profile.read_aggregate(&lib_id))?
        .map_err(map_profile_err)?
        .ok_or_else(|| CatalogError::Failed("library aggregate absent".into()))?;
    record
        .set_retention_days(days)
        .map_err(|e| CatalogError::Failed(e.to_string()))?;
    commit_aggregate(ctx, idx, record, OperationKind::MetadataEdit)
}

/// Update a file's hidden/deleted state, landing restored files under deleted parents in their
/// nearest live ancestor collection when one exists.
fn apply_set_file_state<B, R, S>(
    ctx: &CommitCtx<'_, B, R, S>,
    state: &mut CatalogState,
    file_id: &FileId,
    fs: &FileState,
) -> Result<Option<String>, CatalogError>
where
    B: StorageBackend + 'static,
    R: VersionReservations + 'static,
    S: StorageBackend + 'static,
{
    let idx = need_index(state)?;
    let mut record = read_file_record(ctx.catalog.storage.as_ref(), file_id)?;
    let kind = file_state_operation_kind(&record, fs);
    record.item_mut().set_hidden(fs.hidden);
    match fs.deletion {
        Some(d) => {
            let del_at = format_rfc3339_ms(d.deleted_at_ms);
            let purge_at = format_rfc3339_ms(d.purge_after_ms);
            record
                .item_mut()
                .set_deleted(&del_at, &purge_at)
                .map_err(|e| CatalogError::Failed(e.to_string()))?;
        }
        None => {
            record.item_mut().clear_deleted();
            let parent_deleted = record
                .item()
                .parent_id()
                .is_some_and(|p| idx.effective_deleted(p).is_some());
            if parent_deleted {
                if let Some(live_col) = idx.nearest_live_collection(file_id.as_str()) {
                    record
                        .item_mut()
                        .set_parent_id(Some(&live_col))
                        .map_err(|e| CatalogError::Failed(e.to_string()))?;
                }
            }
        }
    }
    commit_file(ctx, idx, file_id.as_str(), record, kind)
}

/// Derive the [`OperationKind`] for a [`CatalogChange::SetFileState`] transition. Pure.
fn file_state_operation_kind(before: &FileRecord, after: &FileState) -> OperationKind {
    match (before.item().deleted().is_some(), after.deletion.is_some()) {
        (false, true) => OperationKind::Delete,
        (true, false) => OperationKind::Restore,
        _ if !before.item().hidden() && after.hidden => OperationKind::Hide,
        _ if before.item().hidden() && !after.hidden => OperationKind::Unhide,
        _ => OperationKind::MetadataEdit,
    }
}

/// Rehome a restored file into `collection_id` and clear its deleted state.
fn apply_rehome_file<B, R, S>(
    ctx: &CommitCtx<'_, B, R, S>,
    state: &mut CatalogState,
    file_id: &FileId,
    collection_id: &CollectionId,
) -> Result<Option<String>, CatalogError>
where
    B: StorageBackend + 'static,
    R: VersionReservations + 'static,
    S: StorageBackend + 'static,
{
    let idx = need_index(state)?;
    let mut record = read_file_record(ctx.catalog.storage.as_ref(), file_id)?;
    record
        .item_mut()
        .set_parent_id(Some(collection_id.as_str()))
        .map_err(|e| CatalogError::Failed(e.to_string()))?;
    record.item_mut().clear_deleted();
    commit_file(ctx, idx, file_id.as_str(), record, OperationKind::Restore)
}

/// Set or clear the listing order key on an aggregate or file object.
fn apply_reorder_item<B, R, S>(
    ctx: &CommitCtx<'_, B, R, S>,
    state: &mut CatalogState,
    item_id: &str,
    order_key: Option<&str>,
) -> Result<Option<String>, CatalogError>
where
    B: StorageBackend + 'static,
    R: VersionReservations + 'static,
    S: StorageBackend + 'static,
{
    let idx = need_index(state)?;
    if let Some((mut record, _)) =
        drive(ctx.profile.read_aggregate(item_id))?.map_err(map_profile_err)?
    {
        record
            .item_mut()
            .set_order_key(order_key)
            .map_err(|e| CatalogError::Failed(e.to_string()))?;
        commit_aggregate(ctx, idx, record, OperationKind::MetadataEdit)
    } else {
        let fid = FileId::new(item_id).map_err(|_| CatalogError::Failed("invalid id".into()))?;
        let mut record = read_file_record(ctx.catalog.storage.as_ref(), &fid)?;
        record
            .item_mut()
            .set_order_key(order_key)
            .map_err(|e| CatalogError::Failed(e.to_string()))?;
        commit_file(ctx, idx, item_id, record, OperationKind::MetadataEdit)
    }
}

/// Remove an expired file from the index and queue its storage object purge.
fn apply_expire_file<B, R, S>(
    ctx: &CommitCtx<'_, B, R, S>,
    state: &mut CatalogState,
    file_id: &FileId,
    mode: ExpiryMode,
) -> Result<Option<String>, CatalogError>
where
    B: StorageBackend + 'static,
    R: VersionReservations + 'static,
    S: StorageBackend + 'static,
{
    let idx = need_index(state)?;
    let changed: BTreeSet<String> = idx.remove(file_id.as_str());
    let _ = drive(ctx.profile.sync_snapshot(idx, &changed, ctx.guard))?.map_err(map_profile_err)?;
    state.pending_purges.push(PendingPurge {
        file_id: file_id.clone(),
        operation_id: ctx.op_id.to_string(),
        mode,
        purged_at_ms: ctx.now,
    });
    Ok(None)
}

/// Immediately purge a file object from storage and sync the derived snapshot.
fn apply_purge_file<B, R, S>(
    ctx: &CommitCtx<'_, B, R, S>,
    state: &mut CatalogState,
    file_id: &FileId,
) -> Result<Option<String>, CatalogError>
where
    B: StorageBackend + 'static,
    R: VersionReservations + 'static,
    S: StorageBackend + 'static,
{
    let idx = need_index(state)?;
    delete_file_object(ctx.catalog.storage.as_ref(), file_id)?;
    let changed = idx.remove(file_id.as_str());
    let _ = drive(ctx.profile.sync_snapshot(idx, &changed, ctx.guard))?.map_err(map_profile_err)?;
    Ok(None)
}

/// Read the head [`FileRecord`] of `file_id` from storage.
fn read_file_record<B: StorageBackend>(
    storage: &B,
    file_id: &FileId,
) -> Result<FileRecord, CatalogError> {
    let original = drive(read_file_original(storage, &OwnerReadable, file_id))?
        .map_err(|e| CatalogError::Failed(e.code().to_string()))?
        .ok_or_else(|| CatalogError::Failed("file object absent".into()))?;
    Ok(original.record)
}

/// Commit an aggregate record via `profile` and return its new head version.
fn commit_aggregate<B, R, S>(
    ctx: &CommitCtx<'_, B, R, S>,
    idx: &mut LibraryIndex,
    record: AggregateRecord,
    kind: OperationKind,
) -> Result<Option<String>, CatalogError>
where
    B: StorageBackend + 'static,
    R: VersionReservations + 'static,
    S: StorageBackend + 'static,
{
    let (bound, user) = prov_bound(ctx, kind)?;
    let opts = make_options(ctx.op_id, kind, user, bound.as_ref());
    let receipt =
        drive(
            ctx.profile
                .write_item(idx, &ItemRecord::Aggregate(record), &opts, ctx.guard),
        )?
        .map_err(map_profile_err)?;
    Ok(receipt.map(|r| r.version.to_string()))
}

/// Commit a file record via `profile` and return its new head version.
fn commit_file<B, R, S>(
    ctx: &CommitCtx<'_, B, R, S>,
    idx: &mut LibraryIndex,
    id: &str,
    record: FileRecord,
    kind: OperationKind,
) -> Result<Option<String>, CatalogError>
where
    B: StorageBackend + 'static,
    R: VersionReservations + 'static,
    S: StorageBackend + 'static,
{
    let (bound, user) = prov_bound(ctx, kind)?;
    let opts = make_options(ctx.op_id, kind, user, bound.as_ref());
    let item = ItemRecord::File {
        id: id.to_string(),
        record,
    };
    let receipt =
        drive(ctx.profile.write_item(idx, &item, &opts, ctx.guard))?.map_err(map_profile_err)?;
    Ok(receipt.map(|r| r.version.to_string()))
}

/// Build PROV-O bound files and version user when provenance is configured.
fn prov_bound<B, R, S>(
    ctx: &CommitCtx<'_, B, R, S>,
    kind: OperationKind,
) -> Result<(Option<CommitRecorder>, Option<User>), CatalogError>
where
    B: StorageBackend + 'static,
    R: VersionReservations + 'static,
    S: StorageBackend + 'static,
{
    let Some(prov) = ctx.catalog.provenance.as_ref() else {
        return Ok((None, None));
    };
    let Ok(oid) = crate::operation::OperationId::new(ctx.op_id) else {
        return Ok((None, None));
    };
    let ts = rfc3339_utc(u64::try_from(ctx.now).unwrap_or(0));
    let mut op = CommitOperation::new(oid, kind, ts);
    op.actor = ctx.actor.to_string();
    let jid = ctx.catalog.allocate_prov_journal_id()?;
    let recorder = CommitRecorder::new(prov.clone(), op, jid);
    let user = version_user(&prov.installation);
    Ok((Some(recorder), Some(user)))
}

/// Build [`CommitOptions`] with an operation message and optional PROV-O bound files.
fn make_options<'a>(
    op_id: &str,
    kind: OperationKind,
    user: Option<User>,
    bound: Option<&'a CommitRecorder>,
) -> CommitOptions<'a> {
    let record = OperationRecord {
        operation_id: op_id.to_string(),
        kind: Some(kind.as_str().to_string()),
        revision: String::new(),
        created_id: None,
        deletion: None,
    };
    CommitOptions {
        user,
        message: Some(operation_message(&record)),
        bound: bound.map(|b| b as &dyn filesquid_ocfl::write::VersionBoundFiles),
    }
}

/// Delete all keys under `files/<file-id>/` from `storage`, in bounded pages, preflighting
/// keys before deletion and propagating storage errors.
pub(super) fn delete_file_object<B: StorageBackend>(
    storage: &B,
    file_id: &FileId,
) -> Result<(), CatalogError> {
    let root = file_object_root(file_id).map_err(|e| CatalogError::Failed(e.code().to_string()))?;
    drive(crate::canonical::tombstone::delete_object(storage, &root))?
        .map_err(|e| CatalogError::Unavailable(e.code().to_string()))?;
    Ok(())
}

/// Replace an expired file object with a tombstone object keeping its former version history
/// and PROV-O records (`ExpiryMode::KeepVersionHistory`; ADR 041 Decision 11).
pub(super) fn tombstone_file_object<B, R, S>(
    catalog: &ProfileCatalog<B, R, S>,
    purge: &PendingPurge,
    actor: &str,
) -> Result<(), CatalogError>
where
    B: StorageBackend + 'static,
    R: VersionReservations + 'static,
    S: StorageBackend + 'static,
{
    use crate::canonical::tombstone::{
        activity_id, delete_object, is_tombstone, read_former, stage_tombstone, tombstone_record,
        ExpiryFacts,
    };
    let root =
        file_object_root(&purge.file_id).map_err(|e| CatalogError::Failed(e.code().to_string()))?;
    if drive(is_tombstone(catalog.storage.as_ref(), &root))? {
        return Ok(());
    }
    let former = drive(read_former(catalog.storage.as_ref(), &root))?
        .map_err(|e| CatalogError::Unavailable(e.code().to_string()))?;
    let Some(former) = former else {
        return Ok(());
    };
    let object_id = crate::canonical::file_object_id(&purge.file_id);
    let now = (catalog.clock)();
    let facts = ExpiryFacts {
        operation_id: purge.operation_id.clone(),
        actor: actor.to_string(),
        purged_at: format_rfc3339_ms(purge.purged_at_ms),
        time: format_rfc3339_ms(now),
        purge_activity: activity_id(&purge.operation_id, &object_id, "v1"),
    };
    let record = tombstone_record(&object_id, &former, &facts);
    let prov_ids = match catalog.provenance.as_ref() {
        Some(_) => {
            let oid = crate::operation::OperationId::new(&purge.operation_id)
                .map_err(|_| CatalogError::Failed("invalid tombstone operation_id".into()))?;
            let jid = catalog.allocate_prov_journal_id()?;
            Some((oid, jid))
        }
        None => None,
    };
    drive(delete_object(catalog.storage.as_ref(), &root))?
        .map_err(|e| CatalogError::Unavailable(e.code().to_string()))?;
    let area = filesquid_ocfl::change::StagingArea::new(
        catalog.staging.as_ref(),
        &format!("tombstone/{}", purge.file_id.as_str()),
    )
    .map_err(|e| CatalogError::Failed(e.to_string()))?;
    let model = filesquid_ocfl::change::ChangeModel::new(
        catalog.storage.as_ref(),
        catalog.reservations.as_ref(),
        "tombstone",
        &root,
        &object_id,
        area,
    );
    drive(stage_tombstone(&model, &record, &former))?
        .map_err(|e| CatalogError::Unavailable(e.code().to_string()))?;
    commit_tombstone_version(catalog, &model, purge, actor, &facts.time, prov_ids)
}

/// Commit a staged tombstone version with optional PROV-O provenance and pre-allocated journal ID.
fn commit_tombstone_version<B, R, S>(
    catalog: &ProfileCatalog<B, R, S>,
    model: &filesquid_ocfl::change::ChangeModel<'_, B, R, S>,
    purge: &PendingPurge,
    actor: &str,
    time: &str,
    prov_ids: Option<(crate::operation::OperationId, i64)>,
) -> Result<(), CatalogError>
where
    B: StorageBackend + 'static,
    R: VersionReservations + 'static,
    S: StorageBackend + 'static,
{
    let mut meta = filesquid_ocfl::change::VersionMeta::new(time).with_message(operation_message(
        &OperationRecord {
            operation_id: purge.operation_id.clone(),
            kind: Some(OperationKind::Tombstone.as_str().to_string()),
            revision: String::new(),
            created_id: None,
            deletion: None,
        },
    ));
    let bound = catalog
        .provenance
        .as_ref()
        .zip(prov_ids)
        .map(|(prov, (oid, jid))| {
            let mut op = CommitOperation::new(oid, OperationKind::Tombstone, time.to_string());
            op.actor = actor.to_string();
            meta = meta.clone().with_user(version_user(&prov.installation));
            CommitRecorder::new(prov.clone(), op, jid)
        });
    match bound.as_ref() {
        Some(recorder) => drive(model.commit_with(meta, Some(recorder)))?
            .map_err(|e| CatalogError::Unavailable(e.to_string()))?,
        None => drive(model.commit(meta))?.map_err(|e| CatalogError::Unavailable(e.to_string()))?,
    };
    Ok(())
}

/// Borrow the mutable index or fail when no library exists yet.
fn need_index(state: &mut CatalogState) -> Result<&mut LibraryIndex, CatalogError> {
    state
        .index
        .as_mut()
        .ok_or_else(|| CatalogError::Failed("library not created".into()))
}

/// Map a [`ProfileError`] to a [`CatalogError`].
fn map_profile_err(err: ProfileError) -> CatalogError {
    match err.kind() {
        "conflict" => CatalogError::Conflict,
        "unavailable" => CatalogError::Unavailable(err.message().to_string()),
        _ => CatalogError::Failed(format!("{}: {}", err.code(), err.message())),
    }
}
