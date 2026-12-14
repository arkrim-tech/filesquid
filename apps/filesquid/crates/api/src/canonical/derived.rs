//! The derived snapshot as one current state outside OCFL versioning
//! (API-S-039 **Derived snapshot**;
//! [ADR 042](../../../../../../resources/architecture/042-aggregate-objects-and-parent-links.md)
//! Decision 11, amended 2026-12-12). Every function here is pure.
//!
//! The derived snapshot lives under `extensions/filesquid-snapshot/` of the storage root:
//! - `extensions/filesquid-snapshot/snapshot.json` ([`SnapshotManifest`], schema
//!   `filesquid.snapshot.v3`);
//! - at most [`MAX_SHARDS`] (4,096) shard files `extensions/filesquid-snapshot/shards/<prefix>.jsonl`,
//!   one UTF-8 JSON entity per line in ascending identifier order, where `<prefix>` is the
//!   first three lowercase hexadecimal digits of the entity's UUID;
//! - the fixed description `filesquid-snapshot.md` directly in the storage root.
//!
//! The snapshot holds no information of its own: every entity is derived from the head
//! record of one file object or aggregate object. A virtual collection's entity holds its
//! `member_count` and not its member list.

use super::hierarchy::{DeletedState, Entry, EntryKind, LibraryIndex};
use super::CanonicalError;
use filesquid_metadata::aggregate::{Creation, TYPE_LIBRARY};
use filesquid_metadata::item::is_uuid_v4;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Schema identifier of the current-state derived snapshot manifest (API-S-039).
pub const SNAPSHOT_SCHEMA: &str = "filesquid.snapshot.v3";

/// Maximum number of shards in a derived snapshot: 16^3 = 4,096 (API-S-039, AGENTS.md §22).
pub const MAX_SHARDS: usize = 4_096;

/// Maximum size of one entity JSON line in bytes: 16 KiB (API-S-039, AGENTS.md §22).
pub const MAX_ENTITY_LINE_BYTES: usize = 16 * 1024;

/// Maximum size of one shard file in bytes: 4 MiB, half the engine's single-file bound
/// (API-S-039, AGENTS.md §22).
pub const MAX_SHARD_BYTES: usize = 4 * 1024 * 1024;

/// Maximum conditional-write attempts per shard or manifest write (API-S-039, AGENTS.md §22).
pub const MAX_CAS_ATTEMPTS: usize = 8;

/// Maximum number of entities in a library and its derived snapshot (API-S-026, API-S-039).
pub const MAX_SNAPSHOT_ENTITIES: usize = super::store::MAX_SNAPSHOT_ENTITIES;

/// Maximum size of the manifest file `snapshot.json` in bytes: 16 KiB (AGENTS.md §22).
pub const MAX_MANIFEST_BYTES: usize = 16 * 1024;

/// Storage-root extension directory holding the derived snapshot (OCFL 1.1 section 4.4).
pub const SNAPSHOT_EXTENSION_DIR: &str = "extensions/filesquid-snapshot";

/// Storage key of the derived snapshot manifest.
pub const SNAPSHOT_MANIFEST_KEY: &str = "extensions/filesquid-snapshot/snapshot.json";

/// Storage key prefix of the derived snapshot shard files.
pub const SNAPSHOT_SHARDS_PREFIX: &str = "extensions/filesquid-snapshot/shards";

/// Storage key of the fixed plain-text local extension description (OCFL 1.1 section 4.5).
pub const SNAPSHOT_DESCRIPTION_KEY: &str = "filesquid-snapshot.md";

/// Fixed plain-text description kept directly in the storage root. Holds no library data.
pub const SNAPSHOT_DESCRIPTION: &str = "\
# FileSquid Derived Snapshot Extension (`filesquid-snapshot`)

This OCFL 1.1 storage root contains a local extension directory at
`extensions/filesquid-snapshot/`.

- `extensions/filesquid-snapshot/snapshot.json` is the current-state manifest
  (schema `filesquid.snapshot.v3`).
- `extensions/filesquid-snapshot/shards/<prefix>.jsonl` holds UTF-8 JSON-lines
  shard files indexed by the first three lowercase hexadecimal digits of each
  object UUID.

Everything under `extensions/filesquid-snapshot/` is derived solely from the
file objects (`files/`) and aggregate objects (`aggregates/`) in this storage
root. It is not an OCFL object and holds no information of its own. Deleting
`extensions/filesquid-snapshot/` loses nothing; FileSquid rebuilds it from the
objects on demand.
";

/// Named bounds enforced on derived snapshot reads and writes (`AGENTS.md` §22).
///
/// [`SnapshotBounds::DEFAULT`] uses every crate constant. Tests MAY lower a bound through
/// this struct; [`SnapshotBounds::effective`] clamps every field to at most its crate
/// constant and at least 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SnapshotBounds {
    /// Maximum entities in a library (1 to [`MAX_SNAPSHOT_ENTITIES`]).
    pub max_entities: usize,
    /// Maximum bytes in one entity JSON line (1 to [`MAX_ENTITY_LINE_BYTES`]).
    pub max_entity_line_bytes: usize,
    /// Maximum bytes in one shard file (1 to [`MAX_SHARD_BYTES`]).
    pub max_shard_bytes: usize,
    /// Maximum conditional-write attempts (1 to [`MAX_CAS_ATTEMPTS`]).
    pub max_cas_attempts: usize,
}

impl SnapshotBounds {
    /// Default bounds matching the named SRS constants.
    pub const DEFAULT: Self = Self {
        max_entities: MAX_SNAPSHOT_ENTITIES,
        max_entity_line_bytes: MAX_ENTITY_LINE_BYTES,
        max_shard_bytes: MAX_SHARD_BYTES,
        max_cas_attempts: MAX_CAS_ATTEMPTS,
    };

    /// Return bounds clamped to `[1, crate constant]` so no caller can raise a bound.
    pub fn effective(&self) -> Self {
        Self {
            max_entities: self.max_entities.clamp(1, MAX_SNAPSHOT_ENTITIES),
            max_entity_line_bytes: self.max_entity_line_bytes.clamp(1, MAX_ENTITY_LINE_BYTES),
            max_shard_bytes: self.max_shard_bytes.clamp(1, MAX_SHARD_BYTES),
            max_cas_attempts: self.max_cas_attempts.clamp(1, MAX_CAS_ATTEMPTS),
        }
    }
}

impl Default for SnapshotBounds {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Lifecycle state of the derived snapshot manifest (`snapshot.json`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SnapshotState {
    /// Every shard agrees with the manifest and is ready to read.
    Complete,
    /// A multi-shard update is in progress under `operation_id`.
    Updating,
    /// A full rebuild from the objects is in progress.
    Rebuilding,
    /// At least one shard exceeded its size bound; readers fall back to objects.
    Stale,
}

/// The manifest stored at `extensions/filesquid-snapshot/snapshot.json`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotManifest {
    /// Must equal [`SNAPSHOT_SCHEMA`] (`"filesquid.snapshot.v3"`).
    pub schema: String,
    /// The library identifier this snapshot belongs to.
    pub library_id: String,
    /// Total number of entities across all shards.
    pub entities: usize,
    /// Number of non-empty shards.
    pub shards: usize,
    /// Current state of the snapshot.
    pub state: SnapshotState,
    /// The operation ID while `state` is [`SnapshotState::Updating`]; `None` otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operation_id: Option<String>,
}

impl SnapshotManifest {
    /// Build a manifest for `library_id` in `state`.
    pub fn new(
        library_id: impl Into<String>,
        entities: usize,
        shards: usize,
        state: SnapshotState,
        operation_id: Option<String>,
    ) -> Self {
        Self {
            schema: SNAPSHOT_SCHEMA.to_string(),
            library_id: library_id.into(),
            entities,
            shards,
            state,
            operation_id,
        }
    }

    /// Encode this manifest as pretty-printed UTF-8 JSON terminated by `\n`.
    ///
    /// # Errors
    /// [`CanonicalError::Encode`] when serialization fails or exceeds [`MAX_MANIFEST_BYTES`].
    pub fn encode(&self) -> Result<Vec<u8>, CanonicalError> {
        let mut bytes =
            serde_json::to_vec_pretty(self).map_err(|e| CanonicalError::Encode(e.to_string()))?;
        bytes.push(b'\n');
        if bytes.len() > MAX_MANIFEST_BYTES {
            return Err(CanonicalError::Encode("manifest exceeds size bound".into()));
        }
        Ok(bytes)
    }

    /// Decode a manifest from `bytes`, returning `None` if unreadable, wrong schema,
    /// wrong library, or declaring counts above `bounds`.
    pub fn decode_valid(bytes: &[u8], library_id: &str, bounds: SnapshotBounds) -> Option<Self> {
        let bounds = bounds.effective();
        if bytes.len() > MAX_MANIFEST_BYTES {
            return None;
        }
        let manifest: Self = serde_json::from_slice(bytes).ok()?;
        let op_ok = manifest.state != SnapshotState::Updating
            || manifest
                .operation_id
                .as_deref()
                .is_some_and(|id| !id.is_empty());
        let valid = manifest.schema == SNAPSHOT_SCHEMA
            && manifest.library_id == library_id
            && manifest.entities <= bounds.max_entities
            && manifest.shards <= MAX_SHARDS
            && op_ok;
        valid.then_some(manifest)
    }
}

/// The library aggregate, as the snapshot holds it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DerivedLibrary {
    /// The library's identifier.
    pub id: String,
    /// The library's name: the title of its aggregate record.
    pub name: String,
    /// The creation record.
    pub creation: Option<Creation>,
    /// The library's own retention period in days, when the owner set one.
    pub retention_days: Option<u32>,
    /// The head version of the library aggregate this was derived from.
    pub version: String,
}

/// A collection, folder, virtual collection or aggregate of a further type, as the snapshot
/// holds it. A virtual collection holds its `member_count` only, never its member list.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DerivedAggregate {
    /// The aggregate's identifier.
    pub id: String,
    /// Its type name.
    #[serde(rename = "type")]
    pub kind: String,
    /// Its title.
    pub title: String,
    /// Its parent aggregate; `None` at the top of the hierarchy.
    pub parent_id: Option<String>,
    /// Whether it is hidden.
    pub hidden: bool,
    /// Its own deleted state, as its record holds it.
    pub deleted: Option<DeletedState>,
    /// Its effective deleted state: its own, or its nearest deleted ancestor's.
    pub effective_deleted: Option<DeletedState>,
    /// Its listing order key.
    pub order: Option<String>,
    /// Number of existing members listed by a virtual collection (0 for other types).
    pub member_count: usize,
    /// The head version of the aggregate object this was derived from.
    pub version: String,
}

/// A file's place and state, as the snapshot holds it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DerivedFile {
    /// The file's identifier.
    pub id: String,
    /// Its parent aggregate.
    pub parent_id: Option<String>,
    /// Its display name.
    pub name: String,
    /// Whether it is hidden.
    pub hidden: bool,
    /// Its own deleted state, as its record holds it.
    pub deleted: Option<DeletedState>,
    /// Its effective deleted state: its own, or its nearest deleted ancestor's.
    pub effective_deleted: Option<DeletedState>,
    /// Its listing order key.
    pub order: Option<String>,
    /// The head version of the file object this was derived from.
    pub version: String,
}

/// One entity of the derived snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DerivedEntity {
    /// The library aggregate.
    Library(DerivedLibrary),
    /// Any other aggregate.
    Aggregate(DerivedAggregate),
    /// A file.
    File(DerivedFile),
}

/// The three-lowercase-hex-digit shard prefix of an entity UUID (the part after `urn:uuid:`).
///
/// # Errors
/// [`CanonicalError::InvalidIdentifier`] when `id` is not a canonical UUID v4.
pub fn shard_prefix(id: &str) -> Result<String, CanonicalError> {
    let bare = id.strip_prefix("urn:uuid:").unwrap_or(id);
    if !is_uuid_v4(bare) {
        return Err(CanonicalError::InvalidIdentifier(
            "entity identifier is not a UUID v4".into(),
        ));
    }
    Ok(bare[..3].to_ascii_lowercase())
}

/// Whether `prefix` is exactly three lowercase ASCII hexadecimal digits.
pub fn is_valid_shard_prefix(prefix: &str) -> bool {
    prefix.len() == 3
        && prefix
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The storage key `extensions/filesquid-snapshot/shards/<prefix>.jsonl` for entity `id`.
///
/// # Errors
/// As [`shard_prefix`].
pub fn shard_key(id: &str) -> Result<String, CanonicalError> {
    Ok(shard_key_for_prefix(&shard_prefix(id)?))
}

/// The storage key `extensions/filesquid-snapshot/shards/<prefix>.jsonl` for `prefix`.
pub fn shard_key_for_prefix(prefix: &str) -> String {
    format!("{SNAPSHOT_SHARDS_PREFIX}/{prefix}.jsonl")
}

/// Extract the 3-hex-digit prefix from a shard storage key, or `None` if malformed.
pub fn parse_shard_prefix(key: &str) -> Option<&str> {
    let file = key
        .strip_prefix(SNAPSHOT_SHARDS_PREFIX)?
        .strip_prefix('/')?;
    let prefix = file.strip_suffix(".jsonl")?;
    is_valid_shard_prefix(prefix).then_some(prefix)
}

/// Reason a shard could not be encoded within its size bounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShardOverflow {
    /// One entity line exceeded `max_entity_line_bytes`.
    EntityLineTooLarge,
    /// The whole shard exceeded `max_shard_bytes`.
    ShardTooLarge,
}

/// Encode `entities` (in ascending identifier order) as UTF-8 JSON lines for one shard.
///
/// Returns `Ok(Err(ShardOverflow))` when a line or the shard exceeds `bounds` (callers mark
/// the manifest `stale` without refusing the command).
///
/// # Errors
/// [`CanonicalError::Encode`] when JSON serialization itself fails.
pub fn encode_shard(
    entities: &BTreeMap<String, DerivedEntity>,
    bounds: SnapshotBounds,
) -> Result<Result<Vec<u8>, ShardOverflow>, CanonicalError> {
    let bounds = bounds.effective();
    let mut out = Vec::new();
    for entity in entities.values() {
        let mut line =
            serde_json::to_vec(entity).map_err(|e| CanonicalError::Encode(e.to_string()))?;
        line.push(b'\n');
        if line.len() > bounds.max_entity_line_bytes {
            return Ok(Err(ShardOverflow::EntityLineTooLarge));
        }
        if out.len().saturating_add(line.len()) > bounds.max_shard_bytes {
            return Ok(Err(ShardOverflow::ShardTooLarge));
        }
        out.extend_from_slice(&line);
    }
    Ok(Ok(out))
}

/// Decode one shard file at `prefix` for `library_id`, verifying size bounds, prefix match,
/// strictly ascending identifier order, and library identity. Returns `None` on any format
/// or bound violation so the caller treats the snapshot as absent and rebuilds it.
pub fn decode_shard(
    prefix: &str,
    library_id: &str,
    bytes: &[u8],
    bounds: SnapshotBounds,
) -> Option<BTreeMap<String, DerivedEntity>> {
    let bounds = bounds.effective();
    if !is_valid_shard_prefix(prefix) || bytes.len() > bounds.max_shard_bytes {
        return None;
    }
    if bytes.is_empty() {
        return Some(BTreeMap::new());
    }
    let text = std::str::from_utf8(bytes).ok()?;
    let mut out = BTreeMap::new();
    let mut prev_id: Option<String> = None;
    for raw_line in text.split_inclusive('\n') {
        if raw_line.len() > bounds.max_entity_line_bytes {
            return None;
        }
        let trimmed = raw_line.strip_suffix('\n').unwrap_or(raw_line);
        if trimmed.is_empty() {
            return None;
        }
        let entity: DerivedEntity = serde_json::from_str(trimmed).ok()?;
        if shard_prefix(entity.id()).ok().as_deref() != Some(prefix) {
            return None;
        }
        if matches!(entity, DerivedEntity::Library(_)) && entity.id() != library_id {
            return None;
        }
        if prev_id.as_deref().is_some_and(|prev| entity.id() <= prev) {
            return None;
        }
        prev_id = Some(entity.id().to_string());
        out.insert(entity.id().to_string(), entity);
    }
    Some(out)
}

impl DerivedEntity {
    /// The identifier of the object this entity was derived from.
    pub fn id(&self) -> &str {
        match self {
            Self::Library(library) => &library.id,
            Self::Aggregate(aggregate) => &aggregate.id,
            Self::File(file) => &file.id,
        }
    }

    /// The kind of the object this entity was derived from.
    pub fn kind(&self) -> EntryKind {
        match self {
            Self::Library(_) => EntryKind::Aggregate(TYPE_LIBRARY.into()),
            Self::Aggregate(aggregate) => EntryKind::Aggregate(aggregate.kind.clone()),
            Self::File(_) => EntryKind::File,
        }
    }

    /// The index entry this entity stands for. Virtual-collection member lists are not held
    /// in the snapshot and are read from the aggregate's own record when needed.
    pub fn entry(&self) -> Entry {
        match self {
            Self::Library(library) => Entry {
                id: library.id.clone(),
                kind: self.kind(),
                name: library.name.clone(),
                parent_id: None,
                hidden: false,
                deleted: None,
                order: None,
                members: Vec::new(),
                creation: library.creation.clone(),
                retention_days: library.retention_days,
                version: library.version.clone(),
            },
            Self::Aggregate(aggregate) => Entry {
                id: aggregate.id.clone(),
                kind: self.kind(),
                name: aggregate.title.clone(),
                parent_id: aggregate.parent_id.clone(),
                hidden: aggregate.hidden,
                deleted: aggregate.deleted.clone(),
                order: aggregate.order.clone(),
                members: Vec::new(),
                creation: None,
                retention_days: None,
                version: aggregate.version.clone(),
            },
            Self::File(file) => Entry {
                id: file.id.clone(),
                kind: EntryKind::File,
                name: file.name.clone(),
                parent_id: file.parent_id.clone(),
                hidden: file.hidden,
                deleted: file.deleted.clone(),
                order: file.order.clone(),
                members: Vec::new(),
                creation: None,
                retention_days: None,
                version: file.version.clone(),
            },
        }
    }
}

impl LibraryIndex {
    /// The derived entity of the object `id`, or `None` when the index does not hold it.
    pub fn entity(&self, id: &str) -> Option<DerivedEntity> {
        let entry = self.get(id)?;
        let effective_deleted = self.effective_deleted(id);
        Some(match &entry.kind {
            EntryKind::Aggregate(kind) if kind == TYPE_LIBRARY => {
                DerivedEntity::Library(DerivedLibrary {
                    id: entry.id.clone(),
                    name: entry.name.clone(),
                    creation: entry.creation.clone(),
                    retention_days: entry.retention_days,
                    version: entry.version.clone(),
                })
            }
            EntryKind::Aggregate(kind) => DerivedEntity::Aggregate(DerivedAggregate {
                id: entry.id.clone(),
                kind: kind.clone(),
                title: entry.name.clone(),
                parent_id: entry.parent_id.clone(),
                hidden: entry.hidden,
                deleted: entry.deleted.clone(),
                effective_deleted,
                order: entry.order.clone(),
                member_count: self.listed_members(id).len(),
                version: entry.version.clone(),
            }),
            EntryKind::File => DerivedEntity::File(DerivedFile {
                id: entry.id.clone(),
                parent_id: entry.parent_id.clone(),
                name: entry.name.clone(),
                hidden: entry.hidden,
                deleted: entry.deleted.clone(),
                effective_deleted,
                order: entry.order.clone(),
                version: entry.version.clone(),
            }),
        })
    }

    /// Derive every entity of this index grouped by its 3-hex-digit shard prefix.
    ///
    /// # Errors
    /// [`CanonicalError::InvalidIdentifier`] when an entry ID is not a UUID v4.
    pub fn derived_entities(&self) -> Result<BTreeMap<String, DerivedEntity>, CanonicalError> {
        let mut out = BTreeMap::new();
        for entry in self.entries() {
            if let Some(entity) = self.entity(&entry.id) {
                let _ = shard_prefix(entity.id())?;
                out.insert(entity.id().to_string(), entity);
            }
        }
        Ok(out)
    }

    /// Encode every non-empty shard of this index: shard prefix to JSONL bytes.
    ///
    /// Returns `Ok(Err(ShardOverflow))` when any shard exceeds `bounds`.
    ///
    /// # Errors
    /// [`CanonicalError::InvalidIdentifier`] or [`CanonicalError::Encode`].
    pub fn snapshot_shards(
        &self,
        bounds: SnapshotBounds,
    ) -> Result<Result<BTreeMap<String, Vec<u8>>, ShardOverflow>, CanonicalError> {
        let mut grouped: BTreeMap<String, BTreeMap<String, DerivedEntity>> = BTreeMap::new();
        for entry in self.entries() {
            if let Some(entity) = self.entity(&entry.id) {
                let prefix = shard_prefix(entity.id())?;
                grouped
                    .entry(prefix)
                    .or_default()
                    .insert(entity.id().to_string(), entity);
            }
        }
        let mut encoded = BTreeMap::new();
        for (prefix, entities) in grouped {
            match encode_shard(&entities, bounds)? {
                Ok(bytes) if !bytes.is_empty() => {
                    encoded.insert(prefix, bytes);
                }
                Ok(_) => {}
                Err(overflow) => return Ok(Err(overflow)),
            }
        }
        Ok(Ok(encoded))
    }

    /// Build a [`LibraryIndex`] from decoded snapshot entities.
    pub fn from_entities(library_id: &str, entities: &BTreeMap<String, DerivedEntity>) -> Self {
        let mut index = Self::new(library_id);
        for entity in entities.values() {
            index.apply(entity.entry());
        }
        index
    }
}
