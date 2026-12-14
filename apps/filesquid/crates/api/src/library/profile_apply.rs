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
        CatalogChange::RemoveCollection(_)
        | CatalogChange::RemoveVirtualCollection(_)
        | CatalogChange::DeleteCollectionFiles { .. } => Ok(None),
    }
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
    let (bound, user) = prov_bound(ctx, OperationKind::MetadataEdit);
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
    commit_file(
        ctx,
        idx,
        file_id.as_str(),
        record,
        OperationKind::MetadataEdit,
    )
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
    let (bound, user) = prov_bound(ctx, kind);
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
    let (bound, user) = prov_bound(ctx, kind);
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
) -> (Option<CommitRecorder>, Option<User>)
where
    B: StorageBackend + 'static,
    R: VersionReservations + 'static,
    S: StorageBackend + 'static,
{
    let Some(prov) = ctx.catalog.provenance.as_ref() else {
        return (None, None);
    };
    let Ok(oid) = crate::operation::OperationId::new(ctx.op_id) else {
        return (None, None);
    };
    let ts = rfc3339_utc(u64::try_from(ctx.now).unwrap_or(0));
    let mut op = CommitOperation::new(oid, kind, ts);
    op.actor = ctx.actor.to_string();
    let recorder = CommitRecorder::new(prov.clone(), op, 0);
    let user = version_user(&prov.installation);
    (Some(recorder), Some(user))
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

/// Delete all keys under `files/<file-id>/` from `storage`, in bounded pages.
pub(super) fn delete_file_object<B: StorageBackend>(
    storage: &B,
    file_id: &FileId,
) -> Result<(), CatalogError> {
    let root = file_object_root(file_id).map_err(|e| CatalogError::Failed(e.code().to_string()))?;
    let prefix = format!("{root}/");
    let mut after: Option<filesquid_ocfl::storage::StorageKey> = None;
    for _ in 0..1_024 {
        let page = drive(storage.list(&prefix, after.as_ref(), 1_000))?
            .map_err(|e| CatalogError::Unavailable(e.to_string()))?;
        for key in &page.keys {
            let _ = drive(storage.delete(key))?;
        }
        match page.next {
            Some(next) => after = Some(next),
            None => return Ok(()),
        }
    }
    Err(CatalogError::Failed(
        "file object holds too many keys".into(),
    ))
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
