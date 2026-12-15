//! A library's hierarchy as its objects record it (API-S-039;
//! [ADR 042](../../../../../../resources/architecture/042-aggregate-objects-and-parent-links.md)
//! Decisions 3 to 8 and 10).
//!
//! Every file and aggregate carries `parent_id` in its own record: one aggregate, or empty
//! at the top of the hierarchy, where the library aggregate, a collection and a virtual
//! collection sit. A [`LibraryIndex`] holds
//! those records' facts in memory, one [`Entry`] per object, and answers what is derived
//! from them and stored nowhere else:
//!
//! - whether a parent link is allowed ([`LibraryIndex::check_parent`]);
//! - a file's home collection and collection logical path;
//! - an item's effective deleted state: its own, or that of its nearest deleted ancestor;
//! - the name a new child gets when its logical path is already taken;
//! - the members a virtual collection lists, without those whose object is gone.
//!
//! Every walk up the parent links stops after [`MAX_PARENT_DEPTH`] links, and every walk
//! down visits each entry once, so stored data that loops cannot hang a reader. Every
//! function here is pure.

use super::collection_path::{
    check_collection_path, numbered, ItemKind, PathError, MAX_SUFFIX, RESERVED_FOLDERS,
};
use super::refusal::ParentRefusal;
use filesquid_metadata::aggregate::{
    AggregateError, AggregateRecord, Creation, TYPE_COLLECTION, TYPE_FOLDER, TYPE_LIBRARY,
    TYPE_VIRTUAL_COLLECTION,
};
use filesquid_metadata::file_record::FileRecord;
use filesquid_metadata::item::{compare_siblings, ItemState, Sibling};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Most parents an object may have above it (owner decision 2026-12-11, verbatim:
/// "make it 16"). A change that would give any object a longer chain is refused as
/// `parent_too_deep`.
pub const MAX_PARENT_DEPTH: usize = 16;

/// Most other aggregates (virtual collections) listed in a deletion preview (API-S-039
/// **Deleting an aggregate**; owner decision 2026-12-11: "I confirm the 1,000 cap").
pub const MAX_DELETION_PREVIEW_AGGREGATES: usize = 1_000;

/// Another aggregate (for example a virtual collection) that lists an affected file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OtherAggregateRef {
    /// The other aggregate's UUID.
    pub aggregate_id: String,
    /// Its title shown to people.
    pub title: String,
    /// Its aggregate type name (e.g. `virtual-collection`).
    pub kind: String,
}

/// Read-only preview of deleting an aggregate: how many files and aggregates sit beneath it
/// and every other aggregate that lists an affected file, capped at
/// [`MAX_DELETION_PREVIEW_AGGREGATES`] with the total count.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeletionPreview {
    /// The aggregate to be deleted.
    pub aggregate_id: String,
    /// Number of files beneath this aggregate.
    pub file_count: usize,
    /// Number of descendant aggregates beneath this aggregate.
    pub aggregate_count: usize,
    /// Other aggregates that list at least one affected file, capped at
    /// [`MAX_DELETION_PREVIEW_AGGREGATES`].
    pub other_aggregates: Vec<OtherAggregateRef>,
    /// Total number of other aggregates that list an affected file (may exceed the cap).
    pub other_aggregates_total: usize,
}

/// The key of the top of the hierarchy in the children map.
const TOP: &str = "";

/// When an item was deleted and when it may be purged, both RFC 3339 UTC.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeletedState {
    /// When the item, or the ancestor it inherits the state from, was deleted.
    pub deleted_at: String,
    /// The time after which the expiry job may purge a file in this state.
    pub purge_after: String,
}

/// Whether an entry is a file or an aggregate of a named type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntryKind {
    /// A file object.
    File,
    /// An aggregate object of this type name (`library`, `collection`, `folder`,
    /// `virtual-collection` or a further type; the vocabulary is open).
    Aggregate(String),
}

impl EntryKind {
    /// Whether this is an aggregate of the type `name`.
    pub fn is_type(&self, name: &str) -> bool {
        matches!(self, Self::Aggregate(kind) if kind == name)
    }

    /// Whether an object of this kind has no parent by rule: the library aggregate, a
    /// collection and a virtual collection.
    fn stays_at_top(&self) -> bool {
        [TYPE_LIBRARY, TYPE_COLLECTION, TYPE_VIRTUAL_COLLECTION]
            .iter()
            .any(|name| self.is_type(name))
    }

    /// Whether an object of this kind must sit in a collection or a folder: a file and a
    /// folder.
    fn nests_in_folders(&self) -> bool {
        matches!(self, Self::File) || self.is_type(TYPE_FOLDER)
    }
}

/// The facts of one object's record at its head version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The object's UUID.
    pub id: String,
    /// A file, or an aggregate and its type.
    pub kind: EntryKind,
    /// A file's display name or an aggregate's title.
    pub name: String,
    /// The parent aggregate; `None` at the top of the hierarchy.
    pub parent_id: Option<String>,
    /// Whether the item is hidden.
    pub hidden: bool,
    /// The item's own deleted state.
    pub deleted: Option<DeletedState>,
    /// The listing order key.
    pub order: Option<String>,
    /// A virtual collection's members, in order, as its record lists them.
    pub members: Vec<String>,
    /// The library aggregate's creation record.
    pub creation: Option<Creation>,
    /// The library aggregate's own retention period, in days.
    pub retention_days: Option<u32>,
    /// The head version of the object these facts were read from.
    pub version: String,
}

impl Entry {
    /// The entry of the file `id` whose record at `version` is `record`.
    pub fn of_file(id: &str, record: &FileRecord, version: &str) -> Self {
        Self {
            kind: EntryKind::File,
            name: record.display_name().to_string(),
            members: Vec::new(),
            creation: None,
            retention_days: None,
            ..Self::of_item(id, record.item(), version)
        }
    }

    /// The entry of the aggregate whose record at `version` is `record`.
    pub fn of_aggregate(record: &AggregateRecord, version: &str) -> Self {
        Self {
            kind: EntryKind::Aggregate(record.kind().to_string()),
            name: record.title().to_string(),
            members: record.members().to_vec(),
            creation: record.creation().cloned(),
            retention_days: record.retention_days(),
            ..Self::of_item(record.identifier(), record.item(), version)
        }
    }

    /// The item state of an entry, with the fields of its kind left empty.
    fn of_item(id: &str, item: &ItemState, version: &str) -> Self {
        Self {
            id: id.to_string(),
            kind: EntryKind::File,
            name: String::new(),
            parent_id: item.parent_id().map(str::to_string),
            hidden: item.hidden(),
            deleted: item.deleted().map(|deleted| DeletedState {
                deleted_at: deleted.deleted_at.clone(),
                purge_after: deleted.purge_after.clone(),
            }),
            order: item.order_key().map(str::to_string),
            members: Vec::new(),
            creation: None,
            retention_days: None,
            version: version.to_string(),
        }
    }

    /// This entry among its siblings, for the listing order.
    fn sibling(&self) -> Sibling<'_> {
        Sibling {
            order_key: self.order.as_deref(),
            name: self.name.as_bytes(),
            identifier: &self.id,
        }
    }
}

/// The objects of one library and their parent links, in memory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryIndex {
    /// The library's identifier, which is also its library aggregate's.
    library_id: String,
    /// Every object by its UUID.
    entries: BTreeMap<String, Entry>,
    /// Each parent's children, by UUID; the top of the hierarchy under [`TOP`].
    children: BTreeMap<String, BTreeSet<String>>,
    /// The virtual collections that list each member identifier, whether or not the member's
    /// object exists.
    listed_by: BTreeMap<String, BTreeSet<String>>,
}

impl LibraryIndex {
    /// An index of the library `library_id` with no object.
    pub fn new(library_id: &str) -> Self {
        Self {
            library_id: library_id.to_string(),
            entries: BTreeMap::new(),
            children: BTreeMap::new(),
            listed_by: BTreeMap::new(),
        }
    }

    /// The library's identifier.
    pub fn library_id(&self) -> &str {
        &self.library_id
    }

    /// How many objects the index holds.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the index holds no object.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The entry of the object `id`.
    pub fn get(&self, id: &str) -> Option<&Entry> {
        self.entries.get(id)
    }

    /// Every entry, ordered by identifier.
    pub fn entries(&self) -> impl Iterator<Item = &Entry> {
        self.entries.values()
    }

    /// The identifiers of the children of `parent` (of the top of the hierarchy for `None`),
    /// ordered by identifier.
    pub fn children(&self, parent: Option<&str>) -> Vec<&str> {
        self.children
            .get(parent.unwrap_or(TOP))
            .map(|ids| ids.iter().map(String::as_str).collect())
            .unwrap_or_default()
    }

    /// The children of `parent` in listing order: by order key, then name, then identifier
    /// (MD-S-015).
    pub fn ordered_children(&self, parent: Option<&str>) -> Vec<&Entry> {
        let mut entries: Vec<&Entry> = self
            .children(parent)
            .into_iter()
            .filter_map(|id| self.entries.get(id))
            .collect();
        entries.sort_by(|a, b| compare_siblings(&a.sibling(), &b.sibling()));
        entries
    }

    /// Put `entry` in the index, replacing the entry of the same object, and answer the
    /// identifiers whose derived snapshot entity may have changed: the object itself, every
    /// object beneath it that inherits its deleted state when that state changed, and every
    /// virtual collection that lists it when it is new.
    pub fn apply(&mut self, entry: Entry) -> BTreeSet<String> {
        let id = entry.id.clone();
        let before = self.effective_deleted(&id);
        let existed = self.entries.contains_key(&id);
        self.unlink(&id);
        let parent = entry.parent_id.clone().unwrap_or_default();
        self.children.entry(parent).or_default().insert(id.clone());
        for member in &entry.members {
            let lists = self.listed_by.entry(member.clone()).or_default();
            lists.insert(id.clone());
        }
        self.entries.insert(id.clone(), entry);
        let mut changed = BTreeSet::from([id.clone()]);
        if self.effective_deleted(&id) != before {
            changed.extend(self.inheriting(&id));
        }
        if !existed {
            changed.extend(self.lists_naming(&id));
        }
        changed
    }

    /// Take the object `id` out of the index (a purged file or a permanently deleted
    /// aggregate) and answer the identifiers whose derived snapshot entity changed: the
    /// object itself, every virtual collection that lists it, and every object beneath it
    /// that took its effective deleted state from it or from above it. An object beneath it
    /// still names it as parent in its own record, so it stays listed among its children.
    pub fn remove(&mut self, id: &str) -> BTreeSet<String> {
        let below = match self.effective_deleted(id) {
            Some(_) => self.inheriting(id),
            None => Vec::new(),
        };
        self.unlink(id);
        self.entries.remove(id);
        let mut changed = self.lists_naming(id);
        changed.insert(id.to_string());
        changed.extend(below);
        changed
    }

    /// Remove `id` from its parent's children and from the lists of its members.
    fn unlink(&mut self, id: &str) {
        let Some(entry) = self.entries.get(id) else {
            return;
        };
        let parent = entry.parent_id.clone().unwrap_or_default();
        forget(&mut self.children, &parent, id);
        for member in &entry.members {
            forget(&mut self.listed_by, member, id);
        }
    }

    /// The virtual collections whose record lists `id` as a member.
    fn lists_naming(&self, id: &str) -> BTreeSet<String> {
        self.listed_by.get(id).cloned().unwrap_or_default()
    }

    /// The ancestors of `id`, nearest first: at most [`MAX_PARENT_DEPTH`] + 1 of them, so a
    /// caller can tell a chain that is too long and a loop in stored data ends the walk.
    pub fn parents(&self, id: &str) -> Vec<&Entry> {
        let mut found = Vec::new();
        let mut next = self.entries.get(id).and_then(|e| e.parent_id.as_deref());
        for _ in 0..=MAX_PARENT_DEPTH {
            let Some(parent) = next.and_then(|parent| self.entries.get(parent)) else {
                break;
            };
            found.push(parent);
            next = parent.parent_id.as_deref();
        }
        found
    }

    /// Every object beneath `id`, nearest level first, each once.
    pub fn subtree(&self, id: &str) -> Vec<&str> {
        self.walk_down(id, &|_| true)
    }

    /// The objects beneath `id` that take their effective deleted state from `id` or above:
    /// the walk does not pass an object with a deleted state of its own.
    fn inheriting(&self, id: &str) -> Vec<String> {
        let inherits = |entry: &Entry| entry.deleted.is_none();
        let found = self.walk_down(id, &inherits);
        found.into_iter().map(str::to_string).collect()
    }

    /// The objects beneath `id` that `pass` accepts, nearest level first, each once, without
    /// descending below one it rejects. Bounded by the number of entries.
    fn walk_down(&self, id: &str, pass: &dyn Fn(&Entry) -> bool) -> Vec<&str> {
        let mut found: Vec<&str> = Vec::new();
        let mut seen: BTreeSet<&str> = BTreeSet::from([id]);
        let mut level: Vec<&str> = vec![id];
        for _ in 0..self.entries.len() {
            let below: Vec<&str> = level
                .iter()
                .flat_map(|parent| self.children(Some(parent)))
                .filter(|child| self.entries.get(*child).is_some_and(pass))
                .filter(|child| seen.insert(child))
                .collect();
            if below.is_empty() {
                break;
            }
            found.extend(&below);
            level = below;
        }
        found
    }

    /// How many levels of objects lie beneath `id`, counted up to [`MAX_PARENT_DEPTH`] + 1.
    fn height_below(&self, id: &str) -> usize {
        let mut level: BTreeSet<&str> = self.children(Some(id)).into_iter().collect();
        let mut height = 0;
        while !level.is_empty() && height <= MAX_PARENT_DEPTH {
            height += 1;
            level = level
                .iter()
                .flat_map(|parent| self.children(Some(parent)))
                .collect();
        }
        height
    }

    /// Check that the object `child_id` of `kind` may name `parent` as its parent
    /// (API-S-039 **Parent links**). `elsewhere` answers whether an identifier this library
    /// does not hold names an aggregate of another library the host knows.
    ///
    /// # Errors
    /// [`ParentRefusal::NotFound`] for a missing aggregate; [`ParentRefusal::NotAllowed`]
    /// for an aggregate of another library, a `library` or `virtual-collection` aggregate,
    /// the object itself, a file, or a parent the child's type may not have (a parent at all
    /// for a collection, a virtual collection or the library aggregate; none, or one that is
    /// not a collection or a folder, for a file or a folder); [`ParentRefusal::Cycle`] when
    /// the parent lies beneath the child; [`ParentRefusal::TooDeep`] when the child, or
    /// anything beneath it, would have more than [`MAX_PARENT_DEPTH`] parents.
    pub fn check_parent(
        &self,
        child_id: &str,
        kind: &EntryKind,
        parent: Option<&str>,
        elsewhere: &dyn Fn(&str) -> bool,
    ) -> Result<(), ParentRefusal> {
        let Some(parent_id) = parent else {
            return allowed_at_top(kind);
        };
        if kind.stays_at_top() || parent_id == child_id {
            return Err(ParentRefusal::NotAllowed);
        }
        let Some(parent_entry) = self.entries.get(parent_id) else {
            return Err(match elsewhere(parent_id) {
                true => ParentRefusal::NotAllowed,
                false => ParentRefusal::NotFound,
            });
        };
        allowed_parent(kind, &parent_entry.kind)?;
        let above = self.parents(parent_id);
        if above.iter().any(|ancestor| ancestor.id == child_id) {
            return Err(ParentRefusal::Cycle);
        }
        match above.len() + 1 + self.height_below(child_id) > MAX_PARENT_DEPTH {
            true => Err(ParentRefusal::TooDeep),
            false => Ok(()),
        }
    }

    /// The home collection of `id`: the object itself when it is a collection, else the
    /// nearest `collection` aggregate on its parent chain. Derived, never stored.
    pub fn home_collection(&self, id: &str) -> Option<&str> {
        let entry = self.entries.get(id)?;
        if entry.kind.is_type(TYPE_COLLECTION) {
            return Some(&entry.id);
        }
        self.parents(id)
            .into_iter()
            .find(|ancestor| ancestor.kind.is_type(TYPE_COLLECTION))
            .map(|collection| collection.id.as_str())
    }

    /// The collection logical path of `id`: the titles of its ancestors inside its home
    /// collection, outermost first, then its own name. `None` for a collection, for an
    /// object with no collection above it, and when a title on the way is not one segment of
    /// a collection logical path or the path is longer than its bound (API-S-026): a title
    /// may hold what a path segment may not. Derived, never stored.
    pub fn logical_path(&self, id: &str) -> Option<String> {
        let entry = self.entries.get(id)?;
        let parents = self.parents(id);
        let depth = parents
            .iter()
            .position(|ancestor| ancestor.kind.is_type(TYPE_COLLECTION))?;
        let mut segments: Vec<&str> = parents[..depth]
            .iter()
            .rev()
            .map(|ancestor| ancestor.name.as_str())
            .collect();
        segments.push(&entry.name);
        let path = segments.join("/");
        let valid = segments.iter().all(|segment| check_name(segment).is_ok())
            && check_collection_path(&path).is_ok();
        valid.then_some(path)
    }

    /// Every object whose stored parent link the hierarchy rules refuse, with the refusal:
    /// what a read of the objects reports, because a record written by another tool, or by
    /// two writers at once, is not checked by this profile when it is written. Each walk is
    /// bounded as [`check_parent`](Self::check_parent) bounds it.
    pub fn invalid_links(&self, elsewhere: &dyn Fn(&str) -> bool) -> Vec<(String, ParentRefusal)> {
        let check = |entry: &Entry| {
            let parent = entry.parent_id.as_deref();
            let refused = self.check_parent(&entry.id, &entry.kind, parent, elsewhere);
            refused.err().map(|refusal| (entry.id.clone(), refusal))
        };
        self.entries.values().filter_map(check).collect()
    }

    /// The effective deleted state of `id`: its own when it has one, otherwise that of its
    /// nearest deleted ancestor within [`MAX_PARENT_DEPTH`] parent links. Derived: it is
    /// held in the snapshot and the catalog index and never written to an object.
    pub fn effective_deleted(&self, id: &str) -> Option<DeletedState> {
        let entry = self.entries.get(id)?;
        if entry.deleted.is_some() {
            return entry.deleted.clone();
        }
        self.parents(id)
            .into_iter()
            .take(MAX_PARENT_DEPTH)
            .find_map(|ancestor| ancestor.deleted.clone())
    }

    /// The name a new child of `parent` named `name` gets (API-S-011 **Same logical path**):
    /// `name` itself when no child of that parent has it, else `name` with a hyphen and the
    /// first free number from 1, placed as `kind` says. Deleted children count. At the root
    /// of a collection the reserved folders count as taken.
    ///
    /// # Errors
    /// [`PathError::Invalid`] for a name that is not one path segment;
    /// [`PathError::NameTooLong`] for a name, numbered or not, over 255 bytes;
    /// [`PathError::SuffixExhausted`] when every number up to [`MAX_SUFFIX`] is taken.
    pub fn free_name(
        &self,
        parent: Option<&str>,
        name: &str,
        kind: ItemKind,
    ) -> Result<String, PathError> {
        check_name(name)?;
        let taken = self.names_under(parent);
        if !taken.contains(name) {
            return Ok(name.to_string());
        }
        for n in 1..=MAX_SUFFIX {
            let candidate = numbered(name, n, kind);
            check_name(&candidate)?;
            if !taken.contains(candidate.as_str()) {
                return Ok(candidate);
            }
        }
        Err(PathError::SuffixExhausted)
    }

    /// The names no new child of `parent` may take: those of its children, and the reserved
    /// folders when `parent` is a collection. The library aggregate is no sibling of the
    /// aggregates at the top.
    fn names_under(&self, parent: Option<&str>) -> BTreeSet<&str> {
        let in_collection = parent
            .and_then(|id| self.entries.get(id))
            .is_some_and(|entry| entry.kind.is_type(TYPE_COLLECTION));
        let reserved = RESERVED_FOLDERS.iter().copied().filter(|_| in_collection);
        self.children(parent)
            .into_iter()
            .filter_map(|id| self.entries.get(id))
            .filter(|entry| !entry.kind.is_type(TYPE_LIBRARY))
            .map(|entry| entry.name.as_str())
            .chain(reserved)
            .collect()
    }

    /// The members the virtual collection `id` lists, in order, without those whose object
    /// is gone (a file the expiry job purged or a user permanently deleted).
    pub fn listed_members(&self, id: &str) -> Vec<&str> {
        let Some(entry) = self.entries.get(id) else {
            return Vec::new();
        };
        entry
            .members
            .iter()
            .filter(|member| self.entries.contains_key(*member))
            .map(String::as_str)
            .collect()
    }

    /// `record` without the members whose object is gone: what a command writes when it
    /// writes a virtual collection's record, so a stale identifier is dropped at the next
    /// write and by no write of its own.
    ///
    /// # Errors
    /// [`AggregateError`] when the record refuses the list, which a subset of its own list
    /// never causes.
    pub fn without_gone_members(
        &self,
        mut record: AggregateRecord,
    ) -> Result<AggregateRecord, AggregateError> {
        if record.kind() != TYPE_VIRTUAL_COLLECTION {
            return Ok(record);
        }
        let kept: Vec<String> = record
            .members()
            .iter()
            .filter(|member| self.entries.contains_key(*member))
            .cloned()
            .collect();
        record.set_members(kept)?;
        Ok(record)
    }

    /// Read-only preview of deleting the aggregate `aggregate_id`: counts all files and
    /// aggregates beneath it and lists every virtual collection that lists an affected file,
    /// capped at [`MAX_DELETION_PREVIEW_AGGREGATES`] with the total count. Returns `None`
    /// when `aggregate_id` does not exist, is a file, or is the reserved `library` aggregate.
    /// Pure.
    pub fn deletion_preview(&self, aggregate_id: &str) -> Option<DeletionPreview> {
        let target = self.entries.get(aggregate_id)?;
        if matches!(target.kind, EntryKind::File) || target.kind.is_type(TYPE_LIBRARY) {
            return None;
        }
        let descendants = self.descendants_of(aggregate_id);
        let mut affected_files = BTreeSet::new();
        let mut aggregate_count = 0usize;
        for id in descendants {
            if let Some(entry) = self.entries.get(&id) {
                match entry.kind {
                    EntryKind::File => {
                        affected_files.insert(id);
                    }
                    EntryKind::Aggregate(_) => aggregate_count += 1,
                }
            }
        }
        let mut others = self.other_aggregates_for(&affected_files, aggregate_id);
        let other_aggregates_total = others.len();
        others.truncate(MAX_DELETION_PREVIEW_AGGREGATES);
        Some(DeletionPreview {
            aggregate_id: aggregate_id.to_string(),
            file_count: affected_files.len(),
            aggregate_count,
            other_aggregates: others,
            other_aggregates_total,
        })
    }

    /// Whether any object in the index (i.e. any file or aggregate that has not yet been
    /// expired by the expiry job or permanently deleted; API-S-039 **Aggregates do not
    /// expire**) names `aggregate_id` as its parent. Pure.
    pub fn has_live_children(&self, aggregate_id: &str) -> bool {
        !self.children(Some(aggregate_id)).is_empty()
    }

    /// Nearest ancestor `collection` of `item_id` that is not effectively deleted, walking at
    /// most [`MAX_PARENT_DEPTH`] parent links; `None` when none is live. Pure.
    pub fn nearest_live_collection(&self, item_id: &str) -> Option<String> {
        let mut cursor = self.entries.get(item_id)?.parent_id.as_deref();
        for _ in 0..MAX_PARENT_DEPTH {
            let id = cursor?;
            let entry = self.entries.get(id)?;
            if entry.kind.is_type(TYPE_COLLECTION) && self.effective_deleted(id).is_none() {
                return Some(id.to_string());
            }
            cursor = entry.parent_id.as_deref();
        }
        None
    }

    /// All descendant IDs beneath `root`, visiting each entry at most once. Pure.
    fn descendants_of(&self, root: &str) -> BTreeSet<String> {
        let mut visited = BTreeSet::new();
        let mut stack: Vec<String> = self
            .children(Some(root))
            .into_iter()
            .map(str::to_string)
            .collect();
        while let Some(id) = stack.pop() {
            if visited.insert(id.clone()) {
                for child in self.children(Some(&id)) {
                    if !visited.contains(child) {
                        stack.push(child.to_string());
                    }
                }
            }
        }
        visited
    }

    /// Every virtual collection (other than `excluding`) that lists at least one file in
    /// `affected_files`, sorted by aggregate ID. Pure.
    fn other_aggregates_for(
        &self,
        affected_files: &BTreeSet<String>,
        excluding: &str,
    ) -> Vec<OtherAggregateRef> {
        if affected_files.is_empty() {
            return Vec::new();
        }
        self.entries
            .values()
            .filter(|entry| {
                entry.id != excluding
                    && entry.kind.is_type(TYPE_VIRTUAL_COLLECTION)
                    && entry
                        .members
                        .iter()
                        .any(|member| affected_files.contains(member))
            })
            .map(|entry| OtherAggregateRef {
                aggregate_id: entry.id.clone(),
                title: entry.name.clone(),
                kind: TYPE_VIRTUAL_COLLECTION.to_string(),
            })
            .collect()
    }
}

/// Take `id` out of the set `map` keeps under `key`, dropping a set left empty.
fn forget(map: &mut BTreeMap<String, BTreeSet<String>>, key: &str, id: &str) {
    let emptied = map.get_mut(key).is_some_and(|ids| {
        ids.remove(id);
        ids.is_empty()
    });
    if emptied {
        map.remove(key);
    }
}

/// Whether an object of `kind` may have no parent: every kind but a file and a folder.
fn allowed_at_top(kind: &EntryKind) -> Result<(), ParentRefusal> {
    match kind.nests_in_folders() {
        true => Err(ParentRefusal::NotAllowed),
        false => Ok(()),
    }
}

/// Whether an object of `child` may sit in an object of `parent`: never in a file, a
/// `library` or a `virtual-collection` aggregate; a file and a folder only in a collection
/// or a folder.
fn allowed_parent(child: &EntryKind, parent: &EntryKind) -> Result<(), ParentRefusal> {
    let never = matches!(parent, EntryKind::File)
        || parent.is_type(TYPE_LIBRARY)
        || parent.is_type(TYPE_VIRTUAL_COLLECTION);
    let holds_files = parent.is_type(TYPE_COLLECTION) || parent.is_type(TYPE_FOLDER);
    match never || (child.nests_in_folders() && !holds_files) {
        true => Err(ParentRefusal::NotAllowed),
        false => Ok(()),
    }
}

/// Check that `name` is one segment of a collection logical path.
fn check_name(name: &str) -> Result<(), PathError> {
    match name.contains('/') {
        true => Err(PathError::Invalid),
        false => check_collection_path(name),
    }
}
