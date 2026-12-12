//! Task API-F2.36 (API-S-039, ADR 042): aggregate objects, parent links and the derived
//! snapshot in the `canonical` profile, against the in-memory storage backend.
//!
//! The layout: one aggregate object for the library and for each collection, folder and
//! virtual collection, `parent_id` on every file and aggregate, one version per changed
//! object, and a snapshot that is derived from those objects and can be rebuilt from them.

use filesquid_api::canonical::aggregate::{
    aggregate_object_id, aggregate_object_root, aggregate_record_path, snapshot_library_of,
};
use filesquid_api::canonical::derived::{entity_path, DerivedEntity};
use filesquid_api::canonical::hierarchy::{
    DeletedState, Entry, EntryKind, LibraryIndex, MAX_PARENT_DEPTH,
};
use filesquid_api::canonical::profile::{ItemRecord, Profile};
use filesquid_api::canonical::refusal::{
    Attempt, Guard, ParentRefusal, ProfileError, RefusalJournal,
};
use filesquid_api::canonical::{
    commit_file_original, commit_snapshot, create_storage_root, file_object_id, file_object_root,
    new_upload_record, operation_message, read_file_original, snapshot_object_id, ItemKind,
    OperationRecord, OwnerReadable, SnapshotDelta, UploadInput, SNAPSHOT_ROOT,
};
use filesquid_api::history::{commit_meta, CommitOperation, CommitRecorder, ProvenanceContext};
use filesquid_api::journal::{JournalEntry, Outcome};
use filesquid_core::{FileId, InstallationId, LibraryId, OperationId, OperationKind};
use filesquid_metadata::aggregate::{
    AggregateRecord, Creation, MAX_MEMBERS, TYPE_COLLECTION, TYPE_FOLDER, TYPE_LIBRARY,
    TYPE_VIRTUAL_COLLECTION,
};
use filesquid_metadata::file_record::FileRecord;
use filesquid_metadata::import::NameForm;
use filesquid_metadata::store::ocfl::CommitOptions;
use filesquid_ocfl::change::{ChangeModel, StagingArea, VersionMeta};
use filesquid_ocfl::read::Object;
use filesquid_ocfl::storage::{
    complete_immediately, read_verified, MemoryBackend, StorageBackend, StorageKey,
};
use filesquid_ocfl::write::{Clock, CommitReceipt, LeaseConfig, LeaseStore, SystemClock};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

const LIB: &str = "0b0f8a52-3f0e-4c4b-9a59-5b3c0e7d1a01";
const INSTALLATION: &str = "6f1d2c3b-4a5e-4f60-8a7b-9c0d1e2f3a4b";
const OTHER_LIBRARY_AGGREGATE: &str = "99999999-9999-4999-8999-999999999999";
const DELETED_AT: &str = "2026-12-12T10:00:00Z";
const PURGE_AFTER: &str = "2027-01-11T10:00:00Z";
const BYTES: &[u8] = b"jpeg bytes";

type Leases = LeaseStore<MemoryBackend, SystemClock>;

/// Drive a backend future that never waits.
fn ready<F: std::future::Future>(future: F) -> F::Output {
    complete_immediately(future).expect("memory futures complete at once")
}

/// A fixed clock: 2026-12-12T00:00:00Z.
#[derive(Clone, Copy)]
struct TestClock;

impl Clock for TestClock {
    fn now_millis(&self) -> Option<u64> {
        Some(1_797_033_600_000)
    }
}

/// The journal entries the profile recorded.
#[derive(Default)]
struct Recorded(Mutex<Vec<JournalEntry>>);

impl RefusalJournal for Recorded {
    fn record(&self, entry: JournalEntry) {
        self.0.lock().expect("journal").push(entry);
    }
}

impl Recorded {
    /// The entries recorded so far, emptying the list.
    fn take(&self) -> Vec<JournalEntry> {
        std::mem::take(&mut self.0.lock().expect("journal"))
    }
}

/// A library storage root, a staging backend outside it, a lease store and a journal.
struct Rig {
    root: MemoryBackend,
    staging: MemoryBackend,
    leases: Leases,
    journal: Recorded,
}

/// Whether `id` names an aggregate of another library this host knows.
fn elsewhere(id: &str) -> bool {
    id == OTHER_LIBRARY_AGGREGATE
}

impl Rig {
    /// An empty storage root with its declaration.
    fn new() -> Self {
        let root = MemoryBackend::new();
        ready(create_storage_root(&root)).expect("root");
        let leases = LeaseStore::new(
            MemoryBackend::new(),
            "leases",
            SystemClock,
            LeaseConfig::default(),
        )
        .expect("leases");
        Self {
            root,
            staging: MemoryBackend::new(),
            leases,
            journal: Recorded::default(),
        }
    }

    /// The profile of the library over this rig's storage.
    fn profile(&self) -> Profile<'_, MemoryBackend, Leases, MemoryBackend, TestClock> {
        Profile {
            storage: &self.root,
            reservations: &self.leases,
            staging: &self.staging,
            staging_prefix: "staging".into(),
            holder: "desktop".into(),
            clock: TestClock,
            library_id: LibraryId::new(LIB).expect("library id"),
        }
    }

    /// The guard of the operation `operation_id`, journaling into this rig.
    fn guard<'g>(&'g self, operation_id: &'g str) -> Guard<'g> {
        Guard {
            attempt: Attempt {
                operation: "library.item.write",
                operation_id,
                actor: "system",
            },
            journal: &self.journal,
            elsewhere: &elsewhere,
        }
    }

    /// A new library named "Family archive", with its index.
    fn library(&self) -> LibraryIndex {
        let options = CommitOptions::default();
        ready(
            self.profile()
                .create_library("Family archive", creation(), &options, &self.guard("op-create")),
        )
        .expect("library")
    }

    /// How many versions the object at `object_root` has; 0 when there is none.
    fn versions(&self, object_root: &str) -> usize {
        match ready(Object::open(&self.root, object_root)) {
            Ok(object) => object.inventory().versions.len(),
            Err(_) => 0,
        }
    }

    /// The logical paths at the head of the object at `object_root`.
    fn head_paths(&self, object_root: &str) -> Vec<String> {
        let object = ready(Object::open(&self.root, object_root)).expect("object");
        let state = object.state(object.head()).expect("state");
        state.paths().map(str::to_string).collect()
    }

    /// Every stored key of `backend` with its bytes.
    fn dump(backend: &MemoryBackend) -> BTreeMap<String, Vec<u8>> {
        let mut out = BTreeMap::new();
        let mut after = None;
        for _ in 0..1_000 {
            let page = ready(backend.list("", after.as_ref(), 1_000)).expect("list");
            for key in &page.keys {
                let bytes = ready(read_verified(backend, key, 1 << 20)).expect("read");
                out.insert(key.as_str().to_string(), bytes);
            }
            match page.next {
                Some(next) => after = Some(next),
                None => break,
            }
        }
        out
    }

    /// The entity files at the head of the snapshot object: logical path to bytes.
    fn snapshot_files(&self) -> BTreeMap<String, Vec<u8>> {
        ready(self.profile().read_derived())
            .expect("read")
            .map(|snapshot| snapshot.files)
            .unwrap_or_default()
    }

    /// Delete every stored key under `prefix`.
    fn delete_prefix(&self, prefix: &str) {
        for key in Self::dump(&self.root).keys().filter(|k| k.starts_with(prefix)) {
            ready(self.root.delete(&StorageKey::new(key).expect("key"))).expect("delete");
        }
    }
}

fn creation() -> Creation {
    Creation {
        created_at: "2026-12-12T00:00:00Z".into(),
        filesquid_version: "0.1.0".into(),
        filesquid_build: "test".into(),
        distribution: "filesquid".into(),
    }
}

/// A canonical UUID v4 made of `group` and `n`.
fn uuid(group: u32, n: u32) -> String {
    format!("{group:08x}-0000-4000-8000-{n:012x}")
}

fn provenance() -> ProvenanceContext {
    ProvenanceContext {
        installation: InstallationId::parse(INSTALLATION).expect("installation"),
        host: filesquid_prov::HostFacts {
            product: "filesquid".into(),
            distribution: "filesquid".into(),
            version: "0.1.0".into(),
        },
    }
}

/// An aggregate record of `kind` titled `title` under `parent`.
fn aggregate(id: &str, kind: &str, title: &str, parent: Option<&str>) -> AggregateRecord {
    let mut record = AggregateRecord::new(id, kind, title).expect("aggregate");
    record.item_mut().set_parent_id(parent).expect("parent");
    record
}

/// Write `item` through the profile under `operation_id`: its object version, the index
/// and the snapshot.
fn write(
    rig: &Rig,
    index: &mut LibraryIndex,
    item: &ItemRecord,
    operation_id: &str,
) -> Result<Option<CommitReceipt>, ProfileError> {
    let options = CommitOptions {
        message: Some(message(operation_id)),
        ..CommitOptions::default()
    };
    ready(
        rig.profile()
            .write_item(index, item, &options, &rig.guard(operation_id)),
    )
}

/// The operation message of `operation_id`, as every object version carries it.
fn message(operation_id: &str) -> String {
    operation_message(&OperationRecord {
        operation_id: operation_id.into(),
        kind: None,
        revision: "1".into(),
        created_id: None,
        deletion: None,
    })
}

/// A collection, a folder in it and a virtual collection, written through the profile.
fn organised(rig: &Rig) -> (LibraryIndex, String, String, String) {
    let mut index = rig.library();
    let (collection, folder, list) = (uuid(1, 1), uuid(2, 1), uuid(3, 1));
    let items = [
        aggregate(&collection, TYPE_COLLECTION, "Summer", None),
        aggregate(&folder, TYPE_FOLDER, "Letters", Some(&collection)),
        aggregate(&list, TYPE_VIRTUAL_COLLECTION, "Best", None),
    ];
    for (n, record) in items.into_iter().enumerate() {
        write(rig, &mut index, &ItemRecord::Aggregate(record), &format!("op-org-{n}"))
            .expect("write")
            .expect("a version");
    }
    (index, collection, folder, list)
}

/// The record of a first upload of [`BYTES`] named `name` under `parent`.
fn upload_record(file: &FileId, name: &str, parent: Option<&str>) -> FileRecord {
    let input = UploadInput {
        name,
        name_normalization: NameForm::Nfc,
        declared_size: BYTES.len() as u64,
        media_type: "image/jpeg",
        last_modified: None,
        operation_id: Some("op-upload"),
        started: "2026-12-12T00:00:00Z",
        finished: "2026-12-12T00:00:01Z",
        object_version: "v1",
    };
    let mut record = new_upload_record(file, &input, BYTES).expect("record");
    record.item_mut().set_parent_id(parent).expect("parent");
    record
}

/// Upload a file named `name` into `parent`: the parent check, the file object's first
/// version, the index and the snapshot.
fn upload(rig: &Rig, index: &mut LibraryIndex, n: u32, name: &str, parent: &str) -> FileId {
    let file = FileId::new(uuid(4, n)).expect("file id");
    let record = upload_record(&file, name, Some(parent));
    let guard = rig.guard("op-upload");
    guard
        .checked_parent(index, file.as_str(), &EntryKind::File, Some(parent))
        .expect("parent allowed");
    let root = file_object_root(&file).expect("root");
    let area = StagingArea::new(&rig.staging, &format!("uploads/{root}")).expect("staging");
    let model = ChangeModel::new(
        &rig.root,
        &rig.leases,
        "desktop",
        &root,
        file_object_id(&file),
        area,
    );
    let meta = VersionMeta::new("2026-12-12T00:00:01Z").with_message(message("op-upload"));
    let receipt = ready(commit_file_original(
        &model,
        &OwnerReadable,
        &file,
        &record,
        None,
        BYTES,
        meta,
    ))
    .expect("commit")
    .expect("a version");
    let entry = Entry::of_file(file.as_str(), &record, &receipt.version.to_string());
    let changed = index.apply(entry);
    ready(rig.profile().sync_snapshot(index, &changed, &guard.stamp(None))).expect("snapshot");
    file
}

/// The record at the head of `file`'s object.
fn file_record(rig: &Rig, file: &FileId) -> FileRecord {
    ready(read_file_original(&rig.root, &OwnerReadable, file))
        .expect("read")
        .expect("an original")
        .record
}

/// `record` of `file` as an item to write.
fn file_item(file: &FileId, record: FileRecord) -> ItemRecord {
    ItemRecord::File {
        id: file.as_str().to_string(),
        record,
    }
}

/// The aggregate record at the head of `id`'s object.
fn aggregate_record(rig: &Rig, id: &str) -> AggregateRecord {
    ready(rig.profile().read_aggregate(id))
        .expect("read")
        .expect("an aggregate")
        .0
}

/// The derived entity of `id` in the snapshot.
fn derived(rig: &Rig, kind: &EntryKind, id: &str) -> DerivedEntity {
    let files = rig.snapshot_files();
    let path = entity_path(kind, id).expect("path");
    let bytes = files.get(&path).unwrap_or_else(|| panic!("no entity {path}"));
    DerivedEntity::decode(&path, bytes).expect("entity")
}

fn deleted() -> DeletedState {
    DeletedState {
        deleted_at: DELETED_AT.into(),
        purge_after: PURGE_AFTER.into(),
    }
}

#[test]
fn the_layout_names_aggregates_and_the_snapshot_apart() {
    let library = LibraryId::new(LIB).unwrap();
    assert_eq!(aggregate_object_root(LIB).unwrap(), format!("aggregates/{LIB}"));
    assert_eq!(aggregate_object_id(LIB), format!("urn:uuid:{LIB}"));
    assert_eq!(
        aggregate_record_path(LIB).unwrap(),
        format!("metadata/{LIB}.metadata.md")
    );
    assert_eq!(
        snapshot_object_id(&library),
        format!("urn:filesquid:snapshot:{LIB}")
    );
    assert_ne!(snapshot_object_id(&library), aggregate_object_id(LIB));
    assert_eq!(
        snapshot_library_of(&snapshot_object_id(&library)).as_deref(),
        Some(LIB)
    );
    assert_eq!(snapshot_library_of(&format!("urn:uuid:{LIB}")), None);
    assert!(aggregate_object_root("../x").is_err());
    assert_eq!(MAX_PARENT_DEPTH, 16);
}

#[test]
fn a_new_library_has_exactly_one_library_aggregate_and_a_snapshot_derived_from_it() {
    let rig = Rig::new();
    let index = rig.library();
    assert_eq!(index.len(), 1);
    let record = aggregate_record(&rig, LIB);
    assert_eq!(record.kind(), TYPE_LIBRARY);
    assert_eq!(record.title(), "Family archive");
    assert_eq!(record.creation(), Some(&creation()));
    assert_eq!(record.retention_days(), None);
    assert_eq!(record.item().parent_id(), None);
    let stored = RigKeys::object_roots(&rig);
    assert_eq!(stored, [format!("aggregates/{LIB}"), "snapshot".to_string()]);
    let snapshot = ready(Object::open(&rig.root, SNAPSHOT_ROOT)).unwrap();
    assert_eq!(snapshot.id(), format!("urn:filesquid:snapshot:{LIB}"));
    assert_eq!(
        rig.snapshot_files().keys().collect::<Vec<_>>(),
        ["library.json"]
    );
    let rebuilt = ready(rig.profile().read_objects()).unwrap();
    assert_eq!(rebuilt.index.snapshot_files().unwrap(), rig.snapshot_files());
    assert!(rig.journal.take().is_empty());
}

/// Reads of a rig's stored keys.
struct RigKeys;

impl RigKeys {
    /// The object roots of the storage root: every directory holding an object declaration.
    fn object_roots(rig: &Rig) -> Vec<String> {
        Rig::dump(&rig.root)
            .keys()
            .filter_map(|key| key.strip_suffix("/0=ocfl_object_1.1"))
            .map(str::to_string)
            .collect()
    }
}

#[test]
fn the_library_type_is_reserved_and_a_library_is_created_once() {
    let rig = Rig::new();
    let mut index = rig.library();
    let second = AggregateRecord::library(&uuid(9, 1), "Another", creation()).unwrap();
    let refused = write(&rig, &mut index, &ItemRecord::Aggregate(second), "op-2");
    assert!(matches!(refused, Err(ProfileError::TypeReserved)), "{refused:?}");
    assert_eq!(rig.versions(&format!("aggregates/{}", uuid(9, 1))), 0);
    let journaled = rig.journal.take();
    assert_eq!(journaled.len(), 1);
    assert_eq!(journaled[0].error_code.as_deref(), Some("aggregate_type_reserved"));
    let again = ready(rig.profile().create_library(
        "Again",
        creation(),
        &CommitOptions::default(),
        &rig.guard("op-3"),
    ));
    assert!(matches!(again, Err(ProfileError::LibraryExists)), "{again:?}");
    assert_eq!(rig.versions(&format!("aggregates/{LIB}")), 1);
}

#[test]
fn the_library_aggregate_keeps_the_name_and_the_retention_period() {
    let rig = Rig::new();
    let mut index = rig.library();
    let mut record = aggregate_record(&rig, LIB);
    record.set_retention_days(Some(45)).unwrap();
    record.set_title("Family").unwrap();
    write(&rig, &mut index, &ItemRecord::Aggregate(record), "op-retain")
        .unwrap()
        .unwrap();
    assert_eq!(rig.versions(&format!("aggregates/{LIB}")), 2);
    rig.delete_prefix("snapshot/");
    let read = ready(rig.profile().read_objects()).unwrap();
    let library = read.index.get(LIB).unwrap();
    assert_eq!(library.retention_days, Some(45));
    assert_eq!(library.name, "Family");
    assert_eq!(library.creation.as_ref(), Some(&creation()));
}

#[test]
fn a_collection_a_folder_and_a_virtual_collection_are_each_an_aggregate_object() {
    let rig = Rig::new();
    let mut index = rig.library();
    let (collection, folder, list) = (uuid(1, 1), uuid(2, 1), uuid(3, 1));
    let records = [
        aggregate(&collection, TYPE_COLLECTION, "Summer", None),
        aggregate(&folder, TYPE_FOLDER, "Letters", Some(&collection)),
        aggregate(&list, TYPE_VIRTUAL_COLLECTION, "Best", None),
    ];
    for (n, record) in records.iter().enumerate() {
        let operation = CommitOperation::new(
            OperationId::new(format!("op-{n}")).unwrap(),
            OperationKind::CatalogOrganisation,
            "2026-12-12T00:00:00Z",
        );
        let recorder = CommitRecorder::new(provenance(), operation.clone(), n as i64 + 1);
        let meta = commit_meta(&provenance(), &operation, "2026-12-12T00:00:00Z");
        let options = CommitOptions {
            user: meta.user.clone(),
            message: meta.message.clone(),
            bound: Some(&recorder),
        };
        let item = ItemRecord::Aggregate(record.clone());
        let guard = rig.guard("op");
        let receipt = ready(rig.profile().write_item(&mut index, &item, &options, &guard))
            .unwrap()
            .unwrap();
        assert_eq!(receipt.object_id, format!("urn:uuid:{}", record.identifier()));
    }
    for record in &records {
        let id = record.identifier();
        let root = format!("aggregates/{id}");
        let paths = rig.head_paths(&root);
        assert!(paths.contains(&format!("metadata/{id}.metadata.md")), "{paths:?}");
        assert!(paths.contains(&"provenance/v1.jsonld".to_string()), "{paths:?}");
        let only = |p: &String| p.starts_with("metadata/") || p.starts_with("provenance/");
        assert!(paths.iter().all(only), "{paths:?}");
        assert_eq!(&aggregate_record(&rig, id), record);
    }
    assert_eq!(rig.versions(&format!("aggregates/{collection}")), 1);
    let snapshot_paths = rig.head_paths(SNAPSHOT_ROOT);
    assert!(
        snapshot_paths.iter().all(|p| !p.starts_with("provenance/")),
        "a snapshot version carries no PROV-O record: {snapshot_paths:?}"
    );
}

#[test]
fn an_upload_writes_the_file_object_with_its_parent_and_no_version_of_its_folder() {
    let rig = Rig::new();
    let (mut index, collection, folder, _) = organised(&rig);
    let file = upload(&rig, &mut index, 1, "a.jpg", &folder);
    assert_eq!(file_record(&rig, &file).item().parent_id(), Some(folder.as_str()));
    assert_eq!(rig.versions(&format!("aggregates/{folder}")), 1);
    assert_eq!(rig.versions(&format!("aggregates/{collection}")), 1);
    assert_eq!(rig.versions(&file_object_root(&file).unwrap()), 1);
    assert_eq!(index.home_collection(file.as_str()), Some(collection.as_str()));
    assert_eq!(index.logical_path(file.as_str()).as_deref(), Some("Letters/a.jpg"));
    let DerivedEntity::File(entity) = derived(&rig, &EntryKind::File, file.as_str()) else {
        panic!("not a file entity");
    };
    assert_eq!(entity.parent_id.as_deref(), Some(folder.as_str()));
    assert_eq!(entity.version, "v1");
}

/// What a refused write must leave: no staged key, no new version, one journal entry.
fn assert_refused(
    rig: &Rig,
    result: Result<Option<CommitReceipt>, ProfileError>,
    refusal: ParentRefusal,
    before: &BTreeMap<String, Vec<u8>>,
) {
    assert!(
        matches!(&result, Err(ProfileError::Parent(found)) if *found == refusal),
        "{result:?}"
    );
    let error = result.unwrap_err();
    assert_eq!(error.kind(), "invalid_request");
    assert_eq!(error.code(), refusal.code());
    assert!(Rig::dump(&rig.staging).is_empty(), "nothing is staged");
    assert_eq!(&Rig::dump(&rig.root), before, "nothing is written");
    let journaled = rig.journal.take();
    assert_eq!(journaled.len(), 1, "{journaled:?}");
    assert_eq!(journaled[0].outcome, Outcome::Failed);
    assert_eq!(journaled[0].error_code.as_deref(), Some(refusal.code()));
    assert_eq!(journaled[0].operation_id.as_deref(), Some("op-refused"));
}

#[test]
fn each_parent_refusal_stages_nothing_and_is_journaled_once() {
    let rig = Rig::new();
    let (mut index, collection, folder, list) = organised(&rig);
    let inner = uuid(2, 2);
    let item = ItemRecord::Aggregate(aggregate(&inner, TYPE_FOLDER, "Inner", Some(&folder)));
    write(&rig, &mut index, &item, "op-inner").unwrap().unwrap();
    let before = Rig::dump(&rig.root);
    let new_folder = |parent: Option<&str>| {
        ItemRecord::Aggregate(aggregate(&uuid(2, 9), TYPE_FOLDER, "New", parent))
    };
    let cases: Vec<(ItemRecord, ParentRefusal)> = vec![
        (new_folder(Some(&uuid(2, 404))), ParentRefusal::NotFound),
        (new_folder(Some(OTHER_LIBRARY_AGGREGATE)), ParentRefusal::NotAllowed),
        (new_folder(Some(LIB)), ParentRefusal::NotAllowed),
        (new_folder(Some(&list)), ParentRefusal::NotAllowed),
        (new_folder(Some(&uuid(2, 9))), ParentRefusal::NotAllowed),
        (new_folder(None), ParentRefusal::NotAllowed),
        (
            ItemRecord::Aggregate(aggregate(&uuid(1, 9), TYPE_COLLECTION, "C", Some(&collection))),
            ParentRefusal::NotAllowed,
        ),
        (
            ItemRecord::Aggregate(aggregate(&folder, TYPE_FOLDER, "Letters", Some(&inner))),
            ParentRefusal::Cycle,
        ),
    ];
    for (item, refusal) in cases {
        let result = write(&rig, &mut index, &item, "op-refused");
        assert_refused(&rig, result, refusal, &before);
    }
    assert_eq!(ParentRefusal::NotFound.code(), "parent_not_found");
    assert_eq!(ParentRefusal::NotAllowed.code(), "parent_not_allowed");
    assert_eq!(ParentRefusal::Cycle.code(), "parent_cycle");
    assert_eq!(ParentRefusal::TooDeep.code(), "parent_too_deep");
}

#[test]
fn a_file_may_not_have_a_file_or_no_parent() {
    let rig = Rig::new();
    let (mut index, _, folder, _) = organised(&rig);
    let file = upload(&rig, &mut index, 1, "a.jpg", &folder);
    let other = upload(&rig, &mut index, 2, "b.jpg", &folder);
    let before = Rig::dump(&rig.root);
    for parent in [Some(other.as_str()), None] {
        let mut record = file_record(&rig, &file);
        record.item_mut().set_parent_id(parent).unwrap();
        let result = write(&rig, &mut index, &file_item(&file, record), "op-refused");
        assert_refused(&rig, result, ParentRefusal::NotAllowed, &before);
    }
}

#[test]
fn a_chain_of_seventeen_parents_is_refused_as_too_deep() {
    let rig = Rig::new();
    let (mut index, collection, _, _) = organised(&rig);
    let mut parent = collection.clone();
    for n in 0..15 {
        let id = uuid(5, n);
        let item = ItemRecord::Aggregate(aggregate(&id, TYPE_FOLDER, "Deep", Some(&parent)));
        write(&rig, &mut index, &item, "op-deep").unwrap().unwrap();
        parent = id;
    }
    let sixteen = upload(&rig, &mut index, 16, "sixteen.jpg", &parent);
    assert_eq!(index.parents(sixteen.as_str()).len(), 16);
    let before = Rig::dump(&rig.root);
    let file = FileId::new(uuid(4, 17)).unwrap();
    let deepest = uuid(5, 99);
    let item = ItemRecord::Aggregate(aggregate(&deepest, TYPE_FOLDER, "Deeper", Some(&parent)));
    write(&rig, &mut index, &item, "op-deeper").unwrap().unwrap();
    let guard = rig.guard("op-refused");
    let refused =
        guard.checked_parent(&index, file.as_str(), &EntryKind::File, Some(deepest.as_str()));
    assert!(
        matches!(refused, Err(ProfileError::Parent(ParentRefusal::TooDeep))),
        "{refused:?}"
    );
    assert_eq!(rig.journal.take().len(), 1);
    assert_eq!(rig.versions(&file_object_root(&file).unwrap()), 0);
    // Moving a folder is refused when what is beneath it would end up too deep.
    let mut top = aggregate_record(&rig, &uuid(5, 0));
    let shallow = uuid(5, 200);
    let item = ItemRecord::Aggregate(aggregate(&shallow, TYPE_FOLDER, "Shallow", Some(&collection)));
    write(&rig, &mut index, &item, "op-shallow").unwrap().unwrap();
    top.item_mut().set_parent_id(Some(&shallow)).unwrap();
    let after_setup = Rig::dump(&rig.root);
    assert_ne!(before, after_setup);
    let result = write(&rig, &mut index, &ItemRecord::Aggregate(top), "op-refused");
    assert_refused(&rig, result, ParentRefusal::TooDeep, &after_setup);
}

#[test]
fn moving_a_file_or_a_folder_writes_exactly_one_object_version() {
    let rig = Rig::new();
    let (mut index, collection, folder, _) = organised(&rig);
    let file = upload(&rig, &mut index, 1, "a.jpg", &folder);
    let other = uuid(2, 2);
    let item = ItemRecord::Aggregate(aggregate(&other, TYPE_FOLDER, "Other", Some(&collection)));
    write(&rig, &mut index, &item, "op-other").unwrap().unwrap();
    let count = |rig: &Rig| -> BTreeMap<String, usize> {
        RigKeys::object_roots(rig)
            .into_iter()
            .filter(|root| root != SNAPSHOT_ROOT)
            .map(|root| (root.clone(), rig.versions(&root)))
            .collect()
    };
    let before = count(&rig);
    let mut record = file_record(&rig, &file);
    record.item_mut().set_parent_id(Some(&other)).unwrap();
    let receipt = write(&rig, &mut index, &file_item(&file, record), "op-move-file")
        .unwrap()
        .unwrap();
    assert!(receipt.written.iter().all(|path| path.ends_with(".metadata.md")));
    let mut expected = before.clone();
    *expected.get_mut(&file_object_root(&file).unwrap()).unwrap() += 1;
    assert_eq!(count(&rig), expected, "one version, of the moved file only");
    assert_eq!(index.logical_path(file.as_str()).as_deref(), Some("Other/a.jpg"));
    // Moving the folder that now holds the file writes one version of that folder.
    let mut moved = aggregate_record(&rig, &other);
    moved.item_mut().set_parent_id(Some(&folder)).unwrap();
    write(&rig, &mut index, &ItemRecord::Aggregate(moved), "op-move-folder")
        .unwrap()
        .unwrap();
    *expected.get_mut(&format!("aggregates/{other}")).unwrap() += 1;
    assert_eq!(count(&rig), expected, "one version, of the moved folder only");
    assert_eq!(
        index.logical_path(file.as_str()).as_deref(),
        Some("Letters/Other/a.jpg")
    );
    assert_eq!(file_record(&rig, &file).item().parent_id(), Some(other.as_str()));
    // A rename is one version of the renamed object too.
    let mut renamed = aggregate_record(&rig, &other);
    renamed.set_title("Renamed").unwrap();
    write(&rig, &mut index, &ItemRecord::Aggregate(renamed), "op-rename")
        .unwrap()
        .unwrap();
    *expected.get_mut(&format!("aggregates/{other}")).unwrap() += 1;
    assert_eq!(count(&rig), expected);
    // Writing the same record again writes nothing.
    let same = aggregate_record(&rig, &other);
    let none = write(&rig, &mut index, &ItemRecord::Aggregate(same), "op-same").unwrap();
    assert!(none.is_none());
    assert_eq!(count(&rig), expected);
}

#[test]
fn hide_delete_restore_and_reorder_each_write_one_version_of_that_object() {
    let rig = Rig::new();
    let (mut index, _, folder, _) = organised(&rig);
    let file = upload(&rig, &mut index, 1, "a.jpg", &folder);
    let root = file_object_root(&file).unwrap();
    let folder_root = format!("aggregates/{folder}");
    let steps: [&dyn Fn(&mut FileRecord); 5] = [
        &|r| r.item_mut().set_hidden(true),
        &|r| r.item_mut().set_hidden(false),
        &|r| r.item_mut().set_deleted(DELETED_AT, PURGE_AFTER).unwrap(),
        &|r| r.item_mut().clear_deleted(),
        &|r| r.item_mut().set_order_key(Some("V")).unwrap(),
    ];
    for (n, step) in steps.iter().enumerate() {
        let mut record = file_record(&rig, &file);
        step(&mut record);
        write(&rig, &mut index, &file_item(&file, record), &format!("op-{n}"))
            .unwrap()
            .unwrap();
        assert_eq!(rig.versions(&root), n + 2);
        assert_eq!(rig.versions(&folder_root), 1);
    }
    let record = file_record(&rig, &file);
    assert_eq!(record.item().order_key(), Some("V"));
    assert_eq!(record.item().parent_id(), Some(folder.as_str()));
    // The same five changes of a folder each write one version of that folder.
    for (n, change) in ["hide", "unhide", "delete", "restore", "reorder"].iter().enumerate() {
        let mut record = aggregate_record(&rig, &folder);
        match *change {
            "hide" => record.item_mut().set_hidden(true),
            "unhide" => record.item_mut().set_hidden(false),
            "delete" => record.item_mut().set_deleted(DELETED_AT, PURGE_AFTER).unwrap(),
            "restore" => record.item_mut().clear_deleted(),
            _ => record.item_mut().set_order_key(Some("b")).unwrap(),
        }
        write(&rig, &mut index, &ItemRecord::Aggregate(record), change)
            .unwrap()
            .unwrap();
        assert_eq!(rig.versions(&folder_root), n + 2);
        assert_eq!(rig.versions(&root), 6);
    }
}

#[test]
fn items_beneath_a_deleted_folder_read_as_deleted_with_its_dates() {
    let rig = Rig::new();
    let (mut index, _, folder, _) = organised(&rig);
    let inner = uuid(2, 2);
    let item = ItemRecord::Aggregate(aggregate(&inner, TYPE_FOLDER, "Inner", Some(&folder)));
    write(&rig, &mut index, &item, "op-inner").unwrap().unwrap();
    let kept = upload(&rig, &mut index, 1, "kept.jpg", &inner);
    let early = upload(&rig, &mut index, 2, "early.jpg", &inner);
    let mut record = file_record(&rig, &early);
    let own = ("2026-12-01T00:00:00Z", "2026-12-31T00:00:00Z");
    record.item_mut().set_deleted(own.0, own.1).unwrap();
    write(&rig, &mut index, &file_item(&early, record), "op-early")
        .unwrap()
        .unwrap();
    let versions_before = (
        rig.versions(&file_object_root(&kept).unwrap()),
        rig.versions(&file_object_root(&early).unwrap()),
        rig.versions(&format!("aggregates/{inner}")),
    );
    let mut deleted_folder = aggregate_record(&rig, &folder);
    deleted_folder.item_mut().set_deleted(DELETED_AT, PURGE_AFTER).unwrap();
    write(&rig, &mut index, &ItemRecord::Aggregate(deleted_folder), "op-delete")
        .unwrap()
        .unwrap();
    let versions_after = (
        rig.versions(&file_object_root(&kept).unwrap()),
        rig.versions(&file_object_root(&early).unwrap()),
        rig.versions(&format!("aggregates/{inner}")),
    );
    assert_eq!(versions_before, versions_after, "no version of a descendant");
    assert_eq!(index.effective_deleted(kept.as_str()), Some(deleted()));
    assert_eq!(index.effective_deleted(&inner), Some(deleted()));
    let own_state = DeletedState {
        deleted_at: own.0.into(),
        purge_after: own.1.into(),
    };
    assert_eq!(index.effective_deleted(early.as_str()), Some(own_state.clone()));
    // The effective state is in the snapshot and never in a descendant's record.
    let DerivedEntity::File(entity) = derived(&rig, &EntryKind::File, kept.as_str()) else {
        panic!("not a file entity");
    };
    assert_eq!(entity.deleted, None);
    assert_eq!(entity.effective_deleted, Some(deleted()));
    assert_eq!(file_record(&rig, &kept).item().deleted(), None);
    assert_eq!(aggregate_record(&rig, &inner).item().deleted(), None);
    // Restoring the ancestor clears only the ancestor's own state.
    let mut restored = aggregate_record(&rig, &folder);
    restored.item_mut().clear_deleted();
    write(&rig, &mut index, &ItemRecord::Aggregate(restored), "op-restore")
        .unwrap()
        .unwrap();
    assert_eq!(index.effective_deleted(kept.as_str()), None);
    assert_eq!(index.effective_deleted(early.as_str()), Some(own_state));
    let DerivedEntity::File(entity) = derived(&rig, &EntryKind::File, kept.as_str()) else {
        panic!("not a file entity");
    };
    assert_eq!(entity.effective_deleted, None);
    let rebuilt = ready(rig.profile().read_objects()).unwrap();
    assert_eq!(rebuilt.index.snapshot_files().unwrap(), rig.snapshot_files());
}

#[test]
fn a_deleted_file_keeps_its_parent_after_the_parent_is_deleted() {
    let rig = Rig::new();
    let (mut index, _, folder, _) = organised(&rig);
    let file = upload(&rig, &mut index, 1, "a.jpg", &folder);
    let mut record = file_record(&rig, &file);
    record.item_mut().set_deleted(DELETED_AT, PURGE_AFTER).unwrap();
    write(&rig, &mut index, &file_item(&file, record), "op-delete-file")
        .unwrap()
        .unwrap();
    let mut gone = aggregate_record(&rig, &folder);
    gone.item_mut()
        .set_deleted("2026-12-13T00:00:00Z", "2027-01-12T00:00:00Z")
        .unwrap();
    write(&rig, &mut index, &ItemRecord::Aggregate(gone), "op-delete-folder")
        .unwrap()
        .unwrap();
    let record = file_record(&rig, &file);
    assert_eq!(record.item().parent_id(), Some(folder.as_str()));
    assert_eq!(rig.versions(&file_object_root(&file).unwrap()), 2);
    assert_eq!(index.effective_deleted(file.as_str()), Some(deleted()));
}

#[test]
fn a_virtual_collection_lists_a_file_that_keeps_its_one_parent() {
    let rig = Rig::new();
    let (mut index, _, folder, list) = organised(&rig);
    let file = upload(&rig, &mut index, 1, "a.jpg", &folder);
    let gone = uuid(4, 404);
    let mut record = aggregate_record(&rig, &list);
    record
        .set_members(vec![gone.clone(), file.as_str().to_string()])
        .unwrap();
    write(&rig, &mut index, &ItemRecord::Aggregate(record), "op-list")
        .unwrap()
        .unwrap();
    assert_eq!(rig.versions(&format!("aggregates/{list}")), 2);
    assert_eq!(rig.versions(&file_object_root(&file).unwrap()), 1);
    assert_eq!(file_record(&rig, &file).item().parent_id(), Some(folder.as_str()));
    // A listed member whose object is gone is skipped, never a failure.
    assert_eq!(index.listed_members(&list), [file.as_str()]);
    let kind = EntryKind::Aggregate(TYPE_VIRTUAL_COLLECTION.into());
    let DerivedEntity::Aggregate(entity) = derived(&rig, &kind, &list) else {
        panic!("not an aggregate entity");
    };
    assert_eq!(entity.members, [file.as_str()]);
    let rebuilt = ready(rig.profile().read_objects()).unwrap();
    assert_eq!(rebuilt.index.snapshot_files().unwrap(), rig.snapshot_files());
    // The stale identifier is dropped the next time the record is written.
    let mut next = aggregate_record(&rig, &list);
    assert_eq!(next.members(), [gone.clone(), file.as_str().to_string()]);
    next.set_title("Best of").unwrap();
    let pruned = index.without_gone_members(next).unwrap();
    assert_eq!(pruned.members(), [file.as_str().to_string()]);
    assert_eq!(MAX_MEMBERS, 100_000);
}

#[test]
fn derived_facts_follow_the_parent_chain() {
    let rig = Rig::new();
    let (mut index, collection, folder, list) = organised(&rig);
    let file = upload(&rig, &mut index, 1, "photo.jpg", &folder);
    let top = upload(&rig, &mut index, 2, "top.jpg", &collection);
    assert_eq!(index.home_collection(file.as_str()), Some(collection.as_str()));
    assert_eq!(index.home_collection(&folder), Some(collection.as_str()));
    assert_eq!(index.home_collection(&collection), Some(collection.as_str()));
    assert_eq!(index.home_collection(&list), None);
    assert_eq!(index.logical_path(top.as_str()).as_deref(), Some("top.jpg"));
    assert_eq!(index.logical_path(&folder).as_deref(), Some("Letters"));
    // The same logical path is numbered among the children of one parent, deleted ones too.
    let free = |index: &LibraryIndex, name: &str, kind| index.free_name(Some(&folder), name, kind);
    assert_eq!(free(&index, "new.jpg", ItemKind::File).unwrap(), "new.jpg");
    assert_eq!(free(&index, "photo.jpg", ItemKind::File).unwrap(), "photo-1.jpg");
    let mut record = file_record(&rig, &file);
    record.item_mut().set_deleted(DELETED_AT, PURGE_AFTER).unwrap();
    write(&rig, &mut index, &file_item(&file, record), "op-delete").unwrap();
    assert_eq!(free(&index, "photo.jpg", ItemKind::File).unwrap(), "photo-1.jpg");
    upload(&rig, &mut index, 3, "photo-1.jpg", &folder);
    assert_eq!(free(&index, "photo.jpg", ItemKind::File).unwrap(), "photo-2.jpg");
    assert_eq!(
        index.free_name(Some(&collection), "Letters", ItemKind::Folder).unwrap(),
        "Letters-1"
    );
    assert_eq!(
        index.free_name(Some(&collection), "photo.jpg", ItemKind::File).unwrap(),
        "photo.jpg",
        "another parent's children do not count"
    );
}

#[test]
fn a_snapshot_deleted_or_altered_is_rebuilt_from_the_objects_alone() {
    let rig = Rig::new();
    let (mut index, _, folder, list) = organised(&rig);
    let file = upload(&rig, &mut index, 1, "a.jpg", &folder);
    let mut record = aggregate_record(&rig, &list);
    record.set_members(vec![file.as_str().to_string()]).unwrap();
    write(&rig, &mut index, &ItemRecord::Aggregate(record), "op-list").unwrap();
    let before = rig.snapshot_files();
    assert_eq!(before.len(), 5);
    // Unchanged: nothing is written and nothing is journaled.
    let same = ready(rig.profile().rebuild_snapshot(&rig.guard("op-rebuild-0"))).unwrap();
    assert!(same.receipt.is_none() && !same.disagreed);
    assert!(rig.journal.take().is_empty());
    // Altered: a stale entity, a missing one and one of no object.
    let model = snapshot_model(&rig);
    let mut delta = SnapshotDelta::default();
    let path = entity_path(&EntryKind::File, file.as_str()).unwrap();
    delta.puts.insert(path.clone(), b"{\"schema\":2}".to_vec());
    delta.puts.insert(format!("files/{}.json", uuid(4, 404)), before[&path].clone());
    delta.removes.insert(format!("aggregates/{folder}.json"));
    let meta = VersionMeta::new("2026-12-12T00:00:02Z");
    ready(commit_snapshot(&model, &OwnerReadable, &delta, meta)).unwrap().unwrap();
    assert_ne!(rig.snapshot_files(), before);
    let rebuilt = ready(rig.profile().rebuild_snapshot(&rig.guard("op-rebuild-1"))).unwrap();
    assert!(rebuilt.disagreed && rebuilt.receipt.is_some());
    assert_eq!(rig.snapshot_files(), before, "the object wins");
    assert_eq!(rebuilt.index, index);
    let journaled = rig.journal.take();
    assert_eq!(journaled.len(), 1, "{journaled:?}");
    assert_eq!(journaled[0].operation, "library.snapshot.rebuild");
    assert_eq!(journaled[0].operation_id.as_deref(), Some("op-rebuild-1"));
    // Deleted: the snapshot object is made again and equals the one before.
    rig.delete_prefix("snapshot/");
    assert!(ready(rig.profile().read_derived()).unwrap().is_none());
    let remade = ready(rig.profile().rebuild_snapshot(&rig.guard("op-rebuild-2"))).unwrap();
    assert!(remade.disagreed);
    assert_eq!(rig.snapshot_files(), before);
    assert_eq!(rig.journal.take().len(), 1);
    assert_eq!(rig.versions(&file_object_root(&file).unwrap()), 1);
}

/// The change model of the rig's snapshot object.
fn snapshot_model(rig: &Rig) -> ChangeModel<'_, MemoryBackend, Leases, MemoryBackend> {
    let area = StagingArea::new(&rig.staging, "test/snapshot").expect("staging");
    let id = snapshot_object_id(&LibraryId::new(LIB).unwrap());
    ChangeModel::new(&rig.root, &rig.leases, "desktop", SNAPSHOT_ROOT, id, area)
}

#[test]
fn a_crash_between_the_object_and_the_snapshot_resumes_once_under_the_same_operation() {
    let rig = Rig::new();
    let (index, collection, folder, _) = organised(&rig);
    let before = rig.snapshot_files();
    let snapshot_versions = rig.versions(SNAPSHOT_ROOT);
    // The object version is committed; the host stops before the snapshot.
    let mut moved = aggregate_record(&rig, &folder);
    moved.set_title("Moved").unwrap();
    let options = CommitOptions {
        message: Some(message("op-crashed")),
        ..CommitOptions::default()
    };
    let item = ItemRecord::Aggregate(moved);
    ready(rig.profile().commit_item(&index, &item, &options, &rig.guard("op-crashed")))
        .unwrap()
        .unwrap();
    let created = uuid(2, 7);
    let item = ItemRecord::Aggregate(aggregate(&created, TYPE_FOLDER, "New", Some(&collection)));
    ready(rig.profile().commit_item(&index, &item, &options, &rig.guard("op-crashed")))
        .unwrap()
        .unwrap();
    assert_eq!(rig.snapshot_files(), before, "the snapshot is stale");
    let pending = ready(rig.profile().pending()).unwrap();
    assert_eq!(pending.len(), 1, "{pending:?}");
    assert_eq!(pending[0].operation_id.as_deref(), Some("op-crashed"));
    let ids: BTreeSet<&str> = pending[0].objects.iter().map(String::as_str).collect();
    assert_eq!(ids, BTreeSet::from([folder.as_str(), created.as_str()]));
    // The resume writes one snapshot version, under the same operation ID.
    let resumed = ready(rig.profile().resume(None)).unwrap();
    assert_eq!(resumed.len(), 1);
    assert_eq!(rig.versions(SNAPSHOT_ROOT), snapshot_versions + 1);
    let snapshot = ready(Object::open(&rig.root, SNAPSHOT_ROOT)).unwrap();
    let message = snapshot.history().last().unwrap().message.clone().unwrap();
    assert!(message.contains("\"operation_id\":\"op-crashed\""), "{message}");
    let rebuilt = ready(rig.profile().read_objects()).unwrap();
    assert_eq!(rebuilt.index.snapshot_files().unwrap(), rig.snapshot_files());
    assert_eq!(rebuilt.index.get(&folder).unwrap().name, "Moved");
    // Once: a second resume has nothing to do.
    assert!(ready(rig.profile().pending()).unwrap().is_empty());
    assert!(ready(rig.profile().resume(None)).unwrap().is_empty());
    assert_eq!(rig.versions(SNAPSHOT_ROOT), snapshot_versions + 1);
}

#[test]
fn a_snapshot_only_storage_root_is_refused_and_left_unchanged() {
    let rig = Rig::new();
    // The earlier layout: a snapshot object and no library aggregate.
    let area = StagingArea::new(&rig.staging, "old/snapshot").unwrap();
    let model = ChangeModel::new(
        &rig.root,
        &rig.leases,
        "desktop",
        SNAPSHOT_ROOT,
        format!("urn:uuid:{LIB}"),
        area,
    );
    let mut delta = SnapshotDelta::default();
    delta.puts.insert("library.json".into(), b"{\"schema\":1}".to_vec());
    let meta = VersionMeta::new("2026-10-19T00:00:00Z");
    ready(commit_snapshot(&model, &OwnerReadable, &delta, meta)).unwrap().unwrap();
    let before = Rig::dump(&rig.root);
    let refused = ready(rig.profile().check_layout(&rig.guard("op-open")));
    let error = refused.unwrap_err();
    assert!(matches!(error, ProfileError::LayoutUnsupported), "{error:?}");
    assert_eq!(error.kind(), "conflict");
    assert_eq!(error.code(), "library_layout_unsupported");
    assert!(error.message().contains("development build"), "{}", error.message());
    assert!(error.message().contains("created again"), "{}", error.message());
    assert_eq!(Rig::dump(&rig.root), before, "byte for byte unchanged");
    let journaled = rig.journal.take();
    assert_eq!(journaled.len(), 1, "{journaled:?}");
    assert_eq!(journaled[0].error_code.as_deref(), Some("library_layout_unsupported"));
    assert_eq!(journaled[0].outcome, Outcome::Failed);
    // Nothing reads, converts or repairs it: every other entry point refuses it too.
    let create = ready(rig.profile().create_library(
        "New",
        creation(),
        &CommitOptions::default(),
        &rig.guard("op-create"),
    ));
    assert!(matches!(create, Err(ProfileError::LayoutUnsupported)), "{create:?}");
    let rebuild = ready(rig.profile().rebuild_snapshot(&rig.guard("op-rebuild")));
    assert!(matches!(rebuild, Err(ProfileError::LayoutUnsupported)), "{rebuild:?}");
    let resume = ready(rig.profile().resume(None));
    assert!(matches!(resume, Err(ProfileError::LayoutUnsupported)), "{resume:?}");
    assert_eq!(Rig::dump(&rig.root), before, "byte for byte unchanged");
    // A new root and a root in the new layout are accepted.
    let fresh = Rig::new();
    ready(fresh.profile().check_layout(&fresh.guard("op-open"))).unwrap();
    fresh.library();
    ready(fresh.profile().check_layout(&fresh.guard("op-open"))).unwrap();
    assert!(fresh.journal.take().is_empty());
}

#[test]
fn the_index_alone_answers_the_hierarchy_rules() {
    let mut index = LibraryIndex::new(LIB);
    let entry = |id: &str, kind: &str, parent: Option<&str>| Entry {
        id: id.into(),
        kind: EntryKind::Aggregate(kind.into()),
        name: kind.into(),
        parent_id: parent.map(str::to_string),
        hidden: false,
        deleted: None,
        order: None,
        members: Vec::new(),
        creation: None,
        retention_days: None,
        version: "v1".into(),
    };
    index.apply(entry("c", TYPE_COLLECTION, None));
    index.apply(entry("series", "series", Some("c")));
    index.apply(entry("album", "album", Some("series")));
    let none = |_: &str| false;
    let folder = EntryKind::Aggregate(TYPE_FOLDER.into());
    // The vocabulary of types is open: an aggregate of a further type may be a parent of one.
    let album = EntryKind::Aggregate("album".into());
    assert_eq!(index.check_parent("x", &album, Some("series"), &none), Ok(()));
    // A file's and a folder's parent is a collection or a folder.
    assert_eq!(
        index.check_parent("f", &EntryKind::File, Some("album"), &none),
        Err(ParentRefusal::NotAllowed)
    );
    assert_eq!(
        index.check_parent("d", &folder, Some("series"), &none),
        Err(ParentRefusal::NotAllowed)
    );
    assert_eq!(index.check_parent("d", &folder, Some("c"), &none), Ok(()));
    assert_eq!(
        index.check_parent("series", &EntryKind::Aggregate("series".into()), Some("album"), &none),
        Err(ParentRefusal::Cycle)
    );
    assert_eq!(index.home_collection("album"), Some("c"));
    assert_eq!(index.children(Some("c")), ["series"]);
    assert_eq!(index.subtree("c"), ["series", "album"]);
    // A chain that loops in stored data stops at the bound.
    index.apply(entry("loop-a", TYPE_FOLDER, Some("loop-b")));
    index.apply(entry("loop-b", TYPE_FOLDER, Some("loop-a")));
    assert!(index.parents("loop-a").len() <= MAX_PARENT_DEPTH + 1);
    assert_eq!(index.home_collection("loop-a"), None);
    assert_eq!(index.effective_deleted("loop-a"), None);
}
