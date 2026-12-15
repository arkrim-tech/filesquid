//! Applying individual [`CatalogChange`] items to OCFL file and aggregate objects via
//! [`CanonicalRoot`] (Task DE-1.10; DE-S-010, API-S-039, ADR 042).

use super::canonical::CanonicalRoot;
use super::failed;
use super::history::{plan_commit, History};
use super::intent::ObjectExpectation;
use filesquid_api::canonical::aggregate::{aggregate_object_root, library_aggregate_id};
use filesquid_api::canonical::hierarchy::{EntryKind, LibraryIndex};
use filesquid_api::canonical::profile::ItemRecord;
use filesquid_api::canonical::refusal::Guard;
use filesquid_api::canonical::tombstone::delete_object;
use filesquid_api::canonical::{new_upload_record, operation_kind, OperationRecord, UploadInput};
use filesquid_api::journal::{format_rfc3339_ms, JournalEntry};
use filesquid_api::library::{CatalogChange, CatalogCommit, CatalogError};
use filesquid_core::{FileId, LibraryId};
use filesquid_metadata::aggregate::{AggregateRecord, TYPE_COLLECTION, TYPE_VIRTUAL_COLLECTION};
use filesquid_metadata::file_record::FileRecord;
use filesquid_metadata::store::ocfl::CommitOptions;
use std::collections::BTreeSet;

/// Context for committing one [`CatalogCommit`]'s object versions.
pub(crate) struct ApplyCtx<'a> {
    pub root: &'a CanonicalRoot,
    pub history: Option<&'a History<'a>>,
    pub guard: &'a Guard<'a>,
    pub commit: &'a CatalogCommit,
    pub now_ms: i64,
}

/// Output of committing all object versions of one [`CatalogCommit`].
pub(crate) struct AppliedObjects {
    pub changed: BTreeSet<String>,
    pub last_version: Option<String>,
    pub journal_entries: Vec<JournalEntry>,
}

/// Build the per-object expectations for `commit`'s pending intent (DE-S-010). Pure.
pub(crate) fn intent_objects(
    index: &LibraryIndex,
    commit: &CatalogCommit,
) -> Vec<ObjectExpectation> {
    let expected = commit.expected_revision.as_str();
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    let mut push = |id: &str, ver: &str| {
        if seen.insert(id.to_string()) {
            out.push(ObjectExpectation {
                object_id: id.to_string(),
                expected_version: ver.to_string(),
            });
        }
    };
    for change in &commit.changes {
        match change {
            CatalogChange::CreateLibrary(_) => push(commit.library_id.as_str(), "0"),
            CatalogChange::PutCollection(c) => {
                let ver = index
                    .get(c.id().as_str())
                    .map(|e| e.version.as_str())
                    .unwrap_or("0");
                push(c.id().as_str(), ver);
            }
            CatalogChange::PutVirtualCollection(v) => {
                let ver = index
                    .get(v.id().as_str())
                    .map(|e| e.version.as_str())
                    .unwrap_or("0");
                push(v.id().as_str(), ver);
            }
            CatalogChange::RemoveVirtualCollection(id) => push(id.as_str(), expected),
            CatalogChange::AddVirtualMember(m) => {
                push(m.virtual_collection_id().as_str(), expected);
            }
            CatalogChange::RemoveVirtualMember {
                virtual_collection_id,
                ..
            } => push(virtual_collection_id.as_str(), expected),
            CatalogChange::DeleteAggregate { aggregate_id, .. }
            | CatalogChange::PurgeAggregate(aggregate_id) => push(aggregate_id, expected),
            CatalogChange::SetRetention(_) => push(commit.library_id.as_str(), expected),
            CatalogChange::SetFileState { file_id, .. }
            | CatalogChange::RehomeFile { file_id, .. }
            | CatalogChange::PurgeFile(file_id) => push(file_id.as_str(), expected),
            CatalogChange::ExpireFile { file_id, .. } => {
                let ver = index
                    .get(file_id.as_str())
                    .map(|e| e.version.as_str())
                    .unwrap_or(expected);
                push(file_id.as_str(), ver);
            }
            CatalogChange::ReorderItem { item_id, .. } => push(item_id, expected),
            CatalogChange::RemoveCollection(id) => push(id.as_str(), expected),
            CatalogChange::DeleteCollectionFiles { collection_id, .. } => {
                push(collection_id.as_str(), expected);
            }
        }
    }
    out
}

/// Check every change in `commit` against `index` using per-object expected revisions
/// (API-S-039 **Expected revision**). Pure.
pub(crate) fn check_expected_revisions(
    index: &LibraryIndex,
    commit: &CatalogCommit,
    now_ms: i64,
) -> Result<(), CatalogError> {
    let expected = commit.expected_revision.as_str();
    let has_rehome = commit
        .changes
        .iter()
        .any(|c| matches!(c, CatalogChange::RehomeFile { .. }));
    let now_rfc = format_rfc3339_ms(now_ms);
    let head = |id: &str| index.get(id).map(|e| e.version.as_str());
    let lib = &commit.library_id;
    if commit.changes.is_empty() {
        if expected == "0" && head(library_aggregate_id(lib)).is_some() {
            return Err(CatalogError::Conflict);
        }
        return Ok(());
    }
    for change in &commit.changes {
        let ok = match change {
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
                let Some(vc_ver) = head(m.virtual_collection_id().as_str()) else {
                    return Err(failed("virtual collection missing"));
                };
                if head(m.file_id().as_str()).is_none() {
                    return Err(failed("virtual member file missing"));
                }
                vc_ver == expected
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
            CatalogChange::ExpireFile { file_id, .. } => index
                .effective_deleted(file_id.as_str())
                .is_some_and(|d| d.purge_after.as_str() <= now_rfc.as_str()),
            CatalogChange::CreateLibrary(_)
            | CatalogChange::RemoveCollection(_)
            | CatalogChange::DeleteCollectionFiles { .. } => true,
        };
        if !ok {
            return Err(CatalogError::Conflict);
        }
    }
    Ok(())
}

/// Commit every object version for `ctx.commit` into the OCFL storage root and update
/// `index` in memory. Filesystem and journal-store I/O.
pub(crate) fn commit_changes(
    ctx: &ApplyCtx<'_>,
    index: &mut LibraryIndex,
) -> Result<AppliedObjects, super::write::Stopped> {
    let mut out = AppliedObjects {
        changed: BTreeSet::new(),
        last_version: None,
        journal_entries: Vec::new(),
    };
    let mut wrote_journal = false;
    for change in &ctx.commit.changes {
        let include_op_entry = !wrote_journal;
        let res = apply_one(ctx, index, change, include_op_entry, &mut out);
        match res {
            Ok(Some(ver)) => {
                out.last_version = Some(ver);
                wrote_journal = true;
            }
            Ok(None) => {}
            Err(err) => {
                return Err(if out.changed.is_empty() {
                    super::write::Stopped::discard(err)
                } else {
                    super::write::Stopped::keep(err)
                });
            }
        }
    }
    if !wrote_journal {
        out.journal_entries.push(ctx.commit.journal.clone());
    }
    Ok(out)
}

/// Commit one [`ItemRecord`] with its PROV-O record and collect its journal entries.
fn commit_record(
    ctx: &ApplyCtx<'_>,
    index: &mut LibraryIndex,
    item: &ItemRecord,
    include_op_entry: bool,
    out: &mut AppliedObjects,
) -> Result<String, CatalogError> {
    let op_id = ctx.commit.operation_id.as_str();
    let next_ver = next_version_label(index, item.id());
    let record = OperationRecord {
        operation_id: op_id.to_string(),
        kind: Some(
            operation_kind(&ctx.commit.journal.operation)
                .as_str()
                .to_string(),
        ),
        revision: next_ver,
        created_id: ctx.commit.created_id.clone(),
        deletion: ctx.commit.deletion,
    };
    let plan = plan_commit(ctx.history, &record, &ctx.commit.journal);
    let meta = plan.meta();
    let options = CommitOptions {
        user: meta.user,
        message: meta.message,
        bound: plan.bound(),
    };
    let receipt = ctx
        .root
        .commit_item(index, item, &options, ctx.guard, ctx.now_ms)?;
    let Some(receipt) = receipt else {
        let ver = index
            .get(item.id())
            .map(|e| e.version.clone())
            .unwrap_or_else(|| "v1".to_string());
        return Ok(ver);
    };
    let ver = receipt.version.to_string();
    let entries = plan.published(&receipt);
    for entry in entries {
        if !include_op_entry && entry.operation == ctx.commit.journal.operation {
            continue;
        }
        out.journal_entries.push(entry);
    }
    out.changed.insert(item.id().to_string());
    Ok(ver)
}

/// Predict the next version string (`v1`, `v2`, ...) for `object_id` in `index`. Pure.
fn next_version_label(index: &LibraryIndex, object_id: &str) -> String {
    let current = index
        .get(object_id)
        .and_then(|e| e.version.strip_prefix('v'))
        .and_then(|n| n.parse::<u64>().ok())
        .unwrap_or(0);
    format!("v{}", current + 1)
}

/// Apply one [`CatalogChange`] to OCFL objects and `index`.
fn apply_one(
    ctx: &ApplyCtx<'_>,
    index: &mut LibraryIndex,
    change: &CatalogChange,
    include_op_entry: bool,
    out: &mut AppliedObjects,
) -> Result<Option<String>, CatalogError> {
    match change {
        CatalogChange::PutCollection(c) => {
            let mut rec = match ctx.root.read_aggregate(c.id().as_str())? {
                Some(mut existing) => {
                    existing
                        .set_title(c.title())
                        .map_err(|_| failed("invalid collection title"))?;
                    existing
                }
                None => AggregateRecord::new(c.id().as_str(), TYPE_COLLECTION, c.title())
                    .map_err(|_| failed("invalid collection record"))?,
            };
            let _ = rec.item_mut().set_parent_id(None);
            let ver = commit_record(
                ctx,
                index,
                &ItemRecord::Aggregate(rec),
                include_op_entry,
                out,
            )?;
            Ok(Some(ver))
        }
        CatalogChange::PutVirtualCollection(vc) => {
            let mut rec = match ctx.root.read_aggregate(vc.id().as_str())? {
                Some(mut existing) => {
                    existing
                        .set_title(vc.title())
                        .map_err(|_| failed("invalid virtual collection title"))?;
                    existing
                }
                None => AggregateRecord::new(vc.id().as_str(), TYPE_VIRTUAL_COLLECTION, vc.title())
                    .map_err(|_| failed("invalid virtual collection record"))?,
            };
            let _ = rec.item_mut().set_parent_id(None);
            let ver = commit_record(
                ctx,
                index,
                &ItemRecord::Aggregate(rec),
                include_op_entry,
                out,
            )?;
            Ok(Some(ver))
        }
        CatalogChange::RemoveVirtualCollection(id) => {
            let obj_root = aggregate_object_root(id.as_str()).map_err(CatalogError::from)?;
            super::canonical::drive(delete_object(ctx.root.backend().as_ref(), &obj_root))?
                .map_err(CatalogError::from)?;
            out.changed.extend(index.remove(id.as_str()));
            Ok(None)
        }
        CatalogChange::AddVirtualMember(m) => {
            let vc_id = m.virtual_collection_id().as_str();
            let mut rec = ctx
                .root
                .read_aggregate(vc_id)?
                .ok_or_else(|| failed("virtual collection missing"))?;
            let mut members: Vec<String> = index
                .listed_members(vc_id)
                .into_iter()
                .map(str::to_string)
                .collect();
            let fid = m.file_id().as_str().to_string();
            if !members.contains(&fid) {
                members.push(fid);
            }
            rec.set_members(members)
                .map_err(|_| failed("virtual collection member limit exceeded"))?;
            let ver = commit_record(
                ctx,
                index,
                &ItemRecord::Aggregate(rec),
                include_op_entry,
                out,
            )?;
            Ok(Some(ver))
        }
        CatalogChange::RemoveVirtualMember {
            virtual_collection_id,
            file_id,
        } => {
            let vc_id = virtual_collection_id.as_str();
            let mut rec = ctx
                .root
                .read_aggregate(vc_id)?
                .ok_or_else(|| failed("virtual collection missing"))?;
            let members: Vec<String> = index
                .listed_members(vc_id)
                .into_iter()
                .filter(|id| *id != file_id.as_str())
                .map(str::to_string)
                .collect();
            rec.set_members(members)
                .map_err(|_| failed("virtual collection members invalid"))?;
            let ver = commit_record(
                ctx,
                index,
                &ItemRecord::Aggregate(rec),
                include_op_entry,
                out,
            )?;
            Ok(Some(ver))
        }
        CatalogChange::DeleteAggregate {
            aggregate_id,
            deletion,
        } => {
            let mut rec = ctx
                .root
                .read_aggregate(aggregate_id)?
                .ok_or_else(|| failed("aggregate missing"))?;
            rec.item_mut()
                .set_deleted(
                    &format_rfc3339_ms(deletion.deleted_at_ms),
                    &format_rfc3339_ms(deletion.purge_after_ms),
                )
                .map_err(|_| failed("invalid deletion dates"))?;
            let subtree: Vec<String> = index
                .subtree(aggregate_id)
                .into_iter()
                .map(str::to_string)
                .collect();
            let ver = commit_record(
                ctx,
                index,
                &ItemRecord::Aggregate(rec),
                include_op_entry,
                out,
            )?;
            out.changed.extend(subtree);
            Ok(Some(ver))
        }
        CatalogChange::PurgeAggregate(aggregate_id) => {
            ctx.root
                .delete_aggregate_permanently(index, aggregate_id, ctx.guard, ctx.now_ms)?;
            out.changed.insert(aggregate_id.clone());
            Ok(None)
        }
        CatalogChange::SetRetention(days) => {
            let lib_id = library_aggregate_id(&ctx.commit.library_id);
            let mut rec = ctx
                .root
                .read_aggregate(lib_id)?
                .ok_or_else(|| failed("library aggregate missing"))?;
            rec.set_retention_days(*days)
                .map_err(|_| failed("invalid retention days"))?;
            let ver = commit_record(
                ctx,
                index,
                &ItemRecord::Aggregate(rec),
                include_op_entry,
                out,
            )?;
            Ok(Some(ver))
        }
        CatalogChange::SetFileState { file_id, state } => {
            let mut rec = load_or_init_file_record(ctx.root, index, file_id)?;
            rec.item_mut().set_hidden(state.hidden);
            match state.deletion {
                Some(d) => rec
                    .item_mut()
                    .set_deleted(
                        &format_rfc3339_ms(d.deleted_at_ms),
                        &format_rfc3339_ms(d.purge_after_ms),
                    )
                    .map_err(|_| failed("invalid file deletion dates"))?,
                None => rec.item_mut().clear_deleted(),
            }
            let item = ItemRecord::File {
                id: file_id.as_str().to_string(),
                record: rec,
            };
            let ver = commit_record(ctx, index, &item, include_op_entry, out)?;
            Ok(Some(ver))
        }
        CatalogChange::RehomeFile {
            file_id,
            collection_id,
        } => {
            let mut rec = load_or_init_file_record(ctx.root, index, file_id)?;
            rec.item_mut()
                .set_parent_id(Some(collection_id.as_str()))
                .map_err(|_| failed("invalid parent_id on rehome"))?;
            let item = ItemRecord::File {
                id: file_id.as_str().to_string(),
                record: rec,
            };
            let ver = commit_record(ctx, index, &item, include_op_entry, out)?;
            Ok(Some(ver))
        }
        CatalogChange::PurgeFile(file_id) | CatalogChange::ExpireFile { file_id, .. } => {
            out.changed.extend(index.remove(file_id.as_str()));
            Ok(None)
        }
        CatalogChange::ReorderItem { item_id, order_key } => apply_reorder(
            ctx,
            index,
            item_id,
            order_key.as_deref(),
            include_op_entry,
            out,
        ),
        CatalogChange::CreateLibrary(_)
        | CatalogChange::RemoveCollection(_)
        | CatalogChange::DeleteCollectionFiles { .. } => Ok(None),
    }
}

/// Apply [`CatalogChange::ReorderItem`] to either a file or an aggregate object.
fn apply_reorder(
    ctx: &ApplyCtx<'_>,
    index: &mut LibraryIndex,
    item_id: &str,
    order_key: Option<&str>,
    include_op_entry: bool,
    out: &mut AppliedObjects,
) -> Result<Option<String>, CatalogError> {
    let kind = index
        .get(item_id)
        .map(|e| e.kind.clone())
        .ok_or_else(|| failed("item not found for reorder"))?;
    match kind {
        EntryKind::File => {
            let fid = FileId::new(item_id).map_err(|_| failed("invalid file ID"))?;
            let mut rec = load_or_init_file_record(ctx.root, index, &fid)?;
            rec.item_mut()
                .set_order_key(order_key)
                .map_err(|_| failed("invalid order key"))?;
            let item = ItemRecord::File {
                id: item_id.to_string(),
                record: rec,
            };
            let ver = commit_record(ctx, index, &item, include_op_entry, out)?;
            Ok(Some(ver))
        }
        EntryKind::Aggregate(_) => {
            let mut rec = ctx
                .root
                .read_aggregate(item_id)?
                .ok_or_else(|| failed("aggregate missing for reorder"))?;
            rec.item_mut()
                .set_order_key(order_key)
                .map_err(|_| failed("invalid order key"))?;
            let ver = commit_record(
                ctx,
                index,
                &ItemRecord::Aggregate(rec),
                include_op_entry,
                out,
            )?;
            Ok(Some(ver))
        }
    }
}

/// Read the existing [`FileRecord`] for `file_id`, or construct one from `index` when a
/// test-indexed file has no prior OCFL object yet.
pub(crate) fn load_or_init_file_record(
    root: &CanonicalRoot,
    index: &LibraryIndex,
    file_id: &FileId,
) -> Result<FileRecord, CatalogError> {
    if let Some(existing) = root.read_file_record(file_id)? {
        return Ok(existing);
    }
    let name = index
        .get(file_id.as_str())
        .map(|e| e.name.as_str())
        .unwrap_or(file_id.as_str());
    let input = UploadInput {
        name,
        name_normalization: filesquid_metadata::import::NameForm::Nfc,
        declared_size: 0,
        media_type: "application/octet-stream",
        last_modified: None,
        operation_id: None,
        started: "2026-01-01T00:00:00Z",
        finished: "2026-01-01T00:00:00Z",
        object_version: "v1",
    };
    let mut rec = new_upload_record(file_id, &input, b"").map_err(CatalogError::from)?;
    if let Some(parent) = index
        .get(file_id.as_str())
        .and_then(|e| e.parent_id.as_deref())
    {
        rec.item_mut()
            .set_parent_id(Some(parent))
            .map_err(|_| failed("invalid parent_id"))?;
    }
    Ok(rec)
}

/// Library ID sanity check helper. Pure.
pub(crate) fn same_library(expected: &LibraryId, actual: &LibraryId) -> Result<(), CatalogError> {
    if expected != actual {
        return Err(failed("entity belongs to another library"));
    }
    Ok(())
}
