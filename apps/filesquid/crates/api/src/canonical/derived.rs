//! The derived snapshot (API-S-039 **Derived snapshot**;
//! [ADR 042](../../../../../../resources/architecture/042-aggregate-objects-and-parent-links.md)
//! Decision 11). Every function is pure.
//!
//! The snapshot object holds no information of its own. Each entity file is derived from
//! the head record of one file object or aggregate object, so the whole snapshot can be made
//! again from those objects:
//!
//! - `library.json`: the library aggregate's name, creation record and retention period;
//! - `aggregates/<id>.json`: an aggregate's type, title, parent, hide state, own and
//!   effective deleted state, order key and, for a virtual collection, its listed members
//!   without those whose object is gone;
//! - `files/<id>.json`: a file's name, parent, hide state, own and effective deleted state
//!   and order key.
//!
//! Every entity names the head version of the object it was derived from, so a reader can
//! tell an entity that an object has outrun. A file's home collection and collection logical
//! path are not stored here either: they follow from the parent links
//! ([`LibraryIndex::home_collection`], [`LibraryIndex::logical_path`]), so moving a folder
//! changes one entity and not one per file beneath it.
//!
//! Each file holds `{"schema": 2, "entity": {"kind": ..., ...}}`. Schema 1 is the entity
//! encoding of the earlier, snapshot-only layout ([`super::entity`]).

use super::hierarchy::{DeletedState, Entry, EntryKind, LibraryIndex};
use super::layout::segment;
use super::store::SnapshotDelta;
use super::CanonicalError;
use filesquid_metadata::aggregate::{Creation, TYPE_LIBRARY};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Version of the derived entity encoding.
pub const DERIVED_SCHEMA: u32 = 2;

/// The logical path of the library entity.
pub const LIBRARY_ENTITY: &str = "library.json";

/// The logical directory of the aggregate entities.
pub const AGGREGATE_ENTITIES: &str = "aggregates";

/// The logical directory of the file entities.
pub const FILE_ENTITIES: &str = "files";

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
/// holds it.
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
    /// A virtual collection's members in order, without those whose object is gone.
    pub members: Vec<String>,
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

/// The stored form of an entity.
#[derive(Serialize, Deserialize)]
struct Stored {
    schema: u32,
    entity: DerivedEntity,
}

/// The logical path of the entity of the object `id` of `kind` in the snapshot object.
///
/// # Errors
/// [`CanonicalError::InvalidIdentifier`] when the identifier cannot name a path segment.
pub fn entity_path(kind: &EntryKind, id: &str) -> Result<String, CanonicalError> {
    match kind {
        EntryKind::Aggregate(name) if name == TYPE_LIBRARY => Ok(LIBRARY_ENTITY.into()),
        EntryKind::Aggregate(_) => entity_file(AGGREGATE_ENTITIES, id),
        EntryKind::File => entity_file(FILE_ENTITIES, id),
    }
}

/// The logical path `<dir>/<id>.json` of an entity file.
fn entity_file(dir: &str, id: &str) -> Result<String, CanonicalError> {
    let file = format!("{}.json", segment(id)?);
    Ok(format!("{dir}/{}", segment(&file)?))
}

/// Whether `path` is where the derived snapshot keeps an entity. Any other file of the
/// snapshot object is not part of the derived state.
pub fn is_entity_path(path: &str) -> bool {
    let in_dir = |dir: &str| {
        path.strip_prefix(dir)
            .and_then(|rest| rest.strip_prefix('/'))
            .is_some_and(|file| file.ends_with(".json") && !file.contains('/'))
    };
    path == LIBRARY_ENTITY || in_dir(AGGREGATE_ENTITIES) || in_dir(FILE_ENTITIES)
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

    /// The entity as the bytes of its logical file.
    ///
    /// # Errors
    /// [`CanonicalError::Encode`] when it cannot be serialized.
    pub fn encode(&self) -> Result<Vec<u8>, CanonicalError> {
        let stored = Stored {
            schema: DERIVED_SCHEMA,
            entity: self.clone(),
        };
        let mut bytes = serde_json::to_vec_pretty(&stored)
            .map_err(|e| CanonicalError::Encode(e.to_string()))?;
        bytes.push(b'\n');
        Ok(bytes)
    }

    /// The entity stored at logical `path`.
    ///
    /// # Errors
    /// [`CanonicalError::Decode`], with a fixed reason and never a stored value, for bytes
    /// that are not an entity of [`DERIVED_SCHEMA`] or an entity that does not belong at
    /// `path`.
    pub fn decode(path: &str, bytes: &[u8]) -> Result<Self, CanonicalError> {
        let refuse = |reason: &str| CanonicalError::Decode {
            path: path.to_string(),
            reason: reason.to_string(),
        };
        let stored: Stored =
            serde_json::from_slice(bytes).map_err(|_| refuse("not a derived entity"))?;
        if stored.schema != DERIVED_SCHEMA {
            return Err(refuse("unknown schema"));
        }
        let entity = stored.entity;
        let expected = entity_path(&entity.kind(), entity.id())
            .map_err(|_| refuse("entity identifier is not a path segment"))?;
        match expected == path {
            true => Ok(entity),
            false => Err(refuse("entity does not match its path")),
        }
    }

    /// The index entry this entity stands for.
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
                members: aggregate.members.clone(),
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
                members: self
                    .listed_members(id)
                    .into_iter()
                    .map(str::to_string)
                    .collect(),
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

    /// Every entity file of the snapshot this index derives: logical path to bytes.
    ///
    /// # Errors
    /// As [`DerivedEntity::encode`] and [`entity_path`].
    pub fn snapshot_files(&self) -> Result<BTreeMap<String, Vec<u8>>, CanonicalError> {
        let mut files = BTreeMap::new();
        for entity in self.entries().filter_map(|entry| self.entity(&entry.id)) {
            let path = entity_path(&entity.kind(), entity.id())?;
            files.insert(path, entity.encode()?);
        }
        Ok(files)
    }

    /// The entity files to write and remove so the snapshot follows the objects `changed`
    /// names: the entity of each one the index holds, and no entity, of a file or of an
    /// aggregate, for one it no longer holds.
    ///
    /// # Errors
    /// As [`DerivedEntity::encode`] and [`entity_path`].
    pub fn delta_for(&self, changed: &BTreeSet<String>) -> Result<SnapshotDelta, CanonicalError> {
        let mut delta = SnapshotDelta::default();
        for id in changed {
            match self.entity(id) {
                Some(entity) => {
                    let path = entity_path(&entity.kind(), entity.id())?;
                    delta.puts.insert(path, entity.encode()?);
                }
                None => {
                    delta.removes.insert(entity_file(AGGREGATE_ENTITIES, id)?);
                    delta.removes.insert(entity_file(FILE_ENTITIES, id)?);
                }
            }
        }
        Ok(delta)
    }

    /// The index the entity `files` of a stored snapshot stand for.
    ///
    /// # Errors
    /// As [`DerivedEntity::decode`]; [`CanonicalError::Decode`] for a library entity of
    /// another library, or an identifier that two entity files carry.
    pub fn from_snapshot(
        library_id: &str,
        files: &BTreeMap<String, Vec<u8>>,
    ) -> Result<Self, CanonicalError> {
        let refuse = |path: &str, reason: &str| CanonicalError::Decode {
            path: path.to_string(),
            reason: reason.to_string(),
        };
        let mut index = Self::new(library_id);
        for (path, bytes) in files {
            let entity = DerivedEntity::decode(path, bytes)?;
            let foreign = matches!(entity, DerivedEntity::Library(_)) && entity.id() != library_id;
            if foreign {
                return Err(refuse(path, "library entity is of another library"));
            }
            if index.get(entity.id()).is_some() {
                return Err(refuse(path, "identifier names two entities"));
            }
            index.apply(entity.entry());
        }
        Ok(index)
    }
}

/// The entity files to write and remove so a snapshot holding `stored` holds `wanted`:
/// every file that is missing or differs is written, and every stored file `wanted` does not
/// have is removed.
pub fn difference(
    wanted: &BTreeMap<String, Vec<u8>>,
    stored: &BTreeMap<String, Vec<u8>>,
) -> SnapshotDelta {
    let mut delta = SnapshotDelta::default();
    for (path, bytes) in wanted {
        if stored.get(path) != Some(bytes) {
            delta.puts.insert(path.clone(), bytes.clone());
        }
    }
    let stale = stored.keys().filter(|path| !wanted.contains_key(*path));
    delta.removes.extend(stale.cloned());
    delta
}
