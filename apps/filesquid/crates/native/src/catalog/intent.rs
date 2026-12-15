//! Pending intent: the first step of the commit sequence of
//! [ADR 005](../../../../../../resources/architecture/005-sqlite-local-postgres-hosted.md)
//! and [ADR 042](../../../../../../resources/architecture/042-aggregate-objects-and-parent-links.md)
//! (DE-S-010): record intent (operation ID, operation, and each changed object with its
//! expected head version), commit the object versions, update the derived snapshot shards,
//! then update the catalog index and clear the intent. An intent still stored after a crash
//! names work to resume or reconcile.

use super::failed;
use super::outbox;
use super::rows::sql;
use filesquid_api::journal::{JournalEntry, Outcome};
use filesquid_api::library::CatalogError;
use filesquid_api::operation::{ExpectedRevision, OperationId};
use filesquid_core::LibraryId;
use rusqlite::{params, Connection, Transaction};

/// One object an operation changes and the head version expected of it (`"0"` for a newly
/// created object, or `"vN"` for an existing one).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjectExpectation {
    /// The UUID of the file or aggregate object.
    pub object_id: String,
    /// The head version expected before this operation (`"0"` for create, `"vN"` for edit).
    pub expected_version: String,
}

/// One recorded intent. Every field is an opaque identifier, a dotted operation name, a
/// version or a time; it holds no title, path or content.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingIntent {
    /// The library whose catalog file holds the intent.
    pub library_id: LibraryId,
    /// Idempotency key of the operation; its commit clears the intent.
    pub operation_id: OperationId,
    /// Dotted operation name, for example `library.collection.create`.
    pub operation: String,
    /// The expected revision carried by the command envelope.
    pub expected_revision: ExpectedRevision,
    /// Each object the operation changes and the head version expected of it (DE-S-010).
    pub objects: Vec<ObjectExpectation>,
    /// When the intent was recorded, in Unix milliseconds (UTC).
    pub recorded_at_ms: i64,
}

/// Journal operation of a recorded intent (API-S-031).
pub const INTENT_RECORDED_OPERATION: &str = "library.intent.recorded";

/// The journal entry of recording `intent`: its operation ID, library, operation name and
/// expected revision, all opaque. Pure.
pub fn intent_entry(intent: &PendingIntent) -> JournalEntry {
    let mut entry = JournalEntry::new(INTENT_RECORDED_OPERATION, Outcome::Info)
        .at_ms(intent.recorded_at_ms)
        .operation_id(intent.operation_id.as_str())
        .target(intent.library_id.as_str())
        .target(format!("operation:{}", intent.operation))
        .target(format!("revision:{}", intent.expected_revision.as_str()));
    for obj in &intent.objects {
        entry = entry
            .target(obj.object_id.as_str())
            .target(format!("expected_version:{}", obj.expected_version));
    }
    entry
}

/// Store `intent`, replacing an earlier intent of the same operation ID, and, when none was
/// pending, its [`INTENT_RECORDED_OPERATION`] entry in the journal outbox, in one
/// transaction. Database I/O.
pub(crate) fn record(conn: &Connection, intent: &PendingIntent) -> Result<(), CatalogError> {
    let tx = conn.unchecked_transaction().map_err(sql)?;
    let existing = existing_intent(&tx, intent.operation_id.as_str())?;
    store(&tx, intent)?;
    match existing {
        None => outbox::push(&tx, &intent_entry(intent))?,
        Some((orig_op, orig_rev, orig_ms)) if !intent.objects.is_empty() => {
            let removed =
                outbox::withdraw(&tx, INTENT_RECORDED_OPERATION, intent.operation_id.as_str())?;
            if removed > 0 {
                let merged = PendingIntent {
                    library_id: intent.library_id.clone(),
                    operation_id: intent.operation_id.clone(),
                    operation: orig_op,
                    expected_revision: ExpectedRevision::new(orig_rev)
                        .unwrap_or_else(|_| intent.expected_revision.clone()),
                    objects: intent.objects.clone(),
                    recorded_at_ms: orig_ms,
                };
                outbox::push(&tx, &intent_entry(&merged))?;
            }
        }
        Some(_) => {}
    }
    tx.commit().map_err(sql)
}

/// The existing `(operation, expected_revision, recorded_at_ms)` of `operation_id`, if pending.
/// Database I/O.
fn existing_intent(
    tx: &Transaction<'_>,
    operation_id: &str,
) -> Result<Option<(String, String, i64)>, CatalogError> {
    use rusqlite::OptionalExtension as _;
    tx.query_row(
        "SELECT operation, expected_revision, recorded_at_ms
         FROM pending_intents WHERE operation_id = ?1",
        params![operation_id],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )
    .optional()
    .map_err(sql)
}

/// Encode `objects` as a JSON array of `{"object_id","expected_version"}` objects. Pure.
fn encode_objects(objects: &[ObjectExpectation]) -> Result<String, CatalogError> {
    let items: Vec<serde_json::Value> = objects
        .iter()
        .map(|o| {
            serde_json::json!({
                "object_id": o.object_id,
                "expected_version": o.expected_version,
            })
        })
        .collect();
    serde_json::to_string(&items).map_err(|_| failed("encode intent objects"))
}

/// Decode `objects` from a JSON array. Pure.
fn decode_objects(raw: &str) -> Result<Vec<ObjectExpectation>, CatalogError> {
    let items: Vec<serde_json::Value> =
        serde_json::from_str(raw).map_err(|_| failed("unreadable intent objects in catalog"))?;
    items
        .into_iter()
        .map(|v| {
            let object_id = v
                .get("object_id")
                .and_then(serde_json::Value::as_str)
                .ok_or_else(|| failed("missing object_id in intent"))?
                .to_string();
            let expected_version = v
                .get("expected_version")
                .and_then(serde_json::Value::as_str)
                .ok_or_else(|| failed("missing expected_version in intent"))?
                .to_string();
            Ok(ObjectExpectation {
                object_id,
                expected_version,
            })
        })
        .collect()
}

/// Store `intent` in `tx`. Database I/O.
fn store(tx: &Transaction<'_>, intent: &PendingIntent) -> Result<(), CatalogError> {
    let objects = encode_objects(&intent.objects)?;
    tx.execute(
        "INSERT INTO pending_intents
             (operation_id, operation, expected_revision, recorded_at_ms, objects)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(operation_id) DO UPDATE SET operation = excluded.operation,
             expected_revision = excluded.expected_revision,
             recorded_at_ms = excluded.recorded_at_ms,
             objects = excluded.objects",
        params![
            intent.operation_id.as_str(),
            intent.operation,
            intent.expected_revision.as_str(),
            intent.recorded_at_ms,
            objects,
        ],
    )
    .map(drop)
    .map_err(sql)
}

/// Remove the intent of `operation_id` and its not yet forwarded
/// [`INTENT_RECORDED_OPERATION`] entry inside the transaction of a commit that changed
/// nothing: no activity took place, so nothing is journaled (owner decision 2026-10-19).
/// Database I/O.
pub(crate) fn withdraw(tx: &Transaction<'_>, operation_id: &str) -> Result<(), CatalogError> {
    clear(tx, operation_id)?;
    outbox::withdraw(tx, INTENT_RECORDED_OPERATION, operation_id).map(drop)
}

/// Remove the intent of `operation_id`, if any, inside a commit's transaction. Database I/O.
pub(crate) fn clear(tx: &Transaction<'_>, operation_id: &str) -> Result<(), CatalogError> {
    tx.execute(
        "DELETE FROM pending_intents WHERE operation_id = ?1",
        params![operation_id],
    )
    .map(drop)
    .map_err(sql)
}

/// Remove the intent of `operation_id`, if any, outside a transaction: the commit it
/// announced failed before anything was published. Database I/O.
pub(crate) fn discard(conn: &Connection, operation_id: &str) -> Result<(), CatalogError> {
    conn.execute(
        "DELETE FROM pending_intents WHERE operation_id = ?1",
        params![operation_id],
    )
    .map(drop)
    .map_err(sql)
}

/// The oldest `limit` intents of `library_id`, by recorded time then operation ID.
/// Database I/O.
pub(crate) fn list(
    conn: &Connection,
    library_id: &LibraryId,
    limit: usize,
) -> Result<Vec<PendingIntent>, CatalogError> {
    let mut stmt = conn
        .prepare(
            "SELECT operation_id, operation, expected_revision, recorded_at_ms, objects
             FROM pending_intents ORDER BY recorded_at_ms, operation_id LIMIT ?1",
        )
        .map_err(sql)?;
    let limit = i64::try_from(limit).unwrap_or(i64::MAX);
    let rows = stmt
        .query_map(params![limit], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, String>(4)?,
            ))
        })
        .map_err(sql)?;
    rows.map(|row| {
        let (op, operation, revision, recorded_at_ms, objects_raw) = row.map_err(sql)?;
        let objects = decode_objects(&objects_raw)?;
        Ok(PendingIntent {
            library_id: library_id.clone(),
            operation_id: OperationId::new(op).map_err(|_| failed("empty intent operation ID"))?,
            operation,
            expected_revision: ExpectedRevision::new(revision)
                .map_err(|_| failed("empty intent revision"))?,
            objects,
            recorded_at_ms,
        })
    })
    .collect()
}
