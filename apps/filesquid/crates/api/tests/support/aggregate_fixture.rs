//! The storage rig of the aggregate-layout tests (Task API-F2.36; API-S-039): a storage root,
//! staging and leases, in memory or (for the measurements) on the filesystem backend, a journal that keeps what the profile records, and the
//! helpers that write a library, its aggregates and its files through the profile. Shared by
//! `tests/unit/aggregate_profile.rs` and the steps of
//! `aggregate_objects_and_derived_snapshot_API-S-039.feature`.
#![allow(dead_code, unused_imports)]
pub use filesquid_api::canonical::aggregate::{
    aggregate_object_id, aggregate_object_root, aggregate_record_path,
};
pub use filesquid_api::canonical::derived::{
    shard_key, shard_prefix, DerivedEntity, SnapshotBounds, SnapshotManifest, SnapshotState,
    SNAPSHOT_DESCRIPTION, SNAPSHOT_DESCRIPTION_KEY, SNAPSHOT_EXTENSION_DIR, SNAPSHOT_MANIFEST_KEY,
    SNAPSHOT_SCHEMA,
};
pub use filesquid_api::canonical::hierarchy::{
    DeletedState, Entry, EntryKind, LibraryIndex, MAX_PARENT_DEPTH,
};
pub use filesquid_api::canonical::profile::{ItemRecord, Profile};
pub use filesquid_api::canonical::refusal::{
    Attempt, Guard, ParentRefusal, ProfileError, RefusalJournal,
};
pub use filesquid_api::canonical::{
    commit_file_original, commit_snapshot, create_storage_root, file_object_id, file_object_root,
    new_upload_record, operation_message, read_file_original, CanonicalError, ItemKind,
    OperationRecord, OwnerReadable, SnapshotDelta, UploadInput, SNAPSHOT_ROOT,
};
pub use filesquid_api::history::{commit_meta, CommitOperation, CommitRecorder, ProvenanceContext};
pub use filesquid_api::journal::{JournalEntry, Outcome};
pub use filesquid_core::{FileId, InstallationId, LibraryId, OperationId, OperationKind};
pub use filesquid_metadata::aggregate::{
    AggregateRecord, Creation, MAX_MEMBERS, TYPE_COLLECTION, TYPE_FOLDER, TYPE_LIBRARY,
    TYPE_VIRTUAL_COLLECTION,
};
pub use filesquid_metadata::file_record::FileRecord;
pub use filesquid_metadata::import::NameForm;
pub use filesquid_metadata::store::ocfl::CommitOptions;
pub use filesquid_ocfl::change::{ChangeModel, StagingArea, VersionMeta};
pub use filesquid_ocfl::read::Object;
pub use filesquid_ocfl::storage::{
    complete_immediately, read_verified, FsBackend, MemoryBackend, StorageBackend, StorageKey,
};
pub use filesquid_ocfl::write::{Clock, CommitReceipt, LeaseConfig, LeaseStore, SystemClock};
pub use std::collections::{BTreeMap, BTreeSet};
pub use std::sync::Mutex;

pub const LIB: &str = "0b0f8a52-3f0e-4c4b-9a59-5b3c0e7d1a01";
pub const INSTALLATION: &str = "6f1d2c3b-4a5e-4f60-8a7b-9c0d1e2f3a4b";
pub const OTHER_LIBRARY_AGGREGATE: &str = "99999999-9999-4999-8999-999999999999";
pub const DELETED_AT: &str = "2026-12-12T10:00:00Z";
pub const PURGE_AFTER: &str = "2027-01-11T10:00:00Z";
pub const BYTES: &[u8] = b"jpeg bytes";

pub type Leases<B = MemoryBackend> = LeaseStore<B, SystemClock>;

/// Drive a backend future that never waits.
pub fn ready<F: std::future::Future>(future: F) -> F::Output {
    complete_immediately(future).expect("memory futures complete at once")
}

/// A fixed clock: 2026-12-12T00:00:00Z.
#[derive(Clone, Copy)]
pub struct TestClock;

impl Clock for TestClock {
    fn now_millis(&self) -> Option<u64> {
        Some(1_797_033_600_000)
    }
}

/// The journal entries the profile recorded.
#[derive(Default)]
pub struct Recorded(Mutex<Vec<JournalEntry>>);

impl RefusalJournal for Recorded {
    fn record(&self, entry: JournalEntry) {
        self.0.lock().expect("journal").push(entry);
    }
}

impl Recorded {
    /// The entries recorded so far, emptying the list.
    pub fn take(&self) -> Vec<JournalEntry> {
        std::mem::take(&mut self.0.lock().expect("journal"))
    }
}

/// A library storage root, a staging backend outside it, a lease store and a journal.
pub struct Rig<B = MemoryBackend> {
    pub root: B,
    pub staging: B,
    pub leases: Leases<B>,
    pub journal: Recorded,
}

/// Whether `id` names an aggregate of another library this host knows.
pub fn elsewhere(id: &str) -> bool {
    id == OTHER_LIBRARY_AGGREGATE
}

impl Rig<MemoryBackend> {
    /// An empty storage root with its declaration.
    pub fn new() -> Self {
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
}

impl Rig<FsBackend> {
    /// An empty storage root with its declaration in the new directory `dir`, on the
    /// filesystem backend the desktop host uses, with staging and leases beside it.
    pub fn on_disk(dir: &std::path::Path) -> Self {
        let backend = |name: &str| {
            let scratch = dir.join(format!("{name}-scratch"));
            FsBackend::new(dir.join(name), scratch).expect("backend")
        };
        let root = backend("root");
        ready(create_storage_root(&root)).expect("root");
        let config = LeaseConfig::default();
        let leases = LeaseStore::new(backend("leases"), "leases", SystemClock, config);
        Self {
            root,
            staging: backend("staging"),
            leases: leases.expect("leases"),
            journal: Recorded::default(),
        }
    }
}

impl<B: StorageBackend> Rig<B> {
    /// The profile of the library over this rig's storage.
    pub fn profile(&self) -> Profile<'_, B, Leases<B>, B, TestClock> {
        Profile {
            storage: &self.root,
            reservations: &self.leases,
            staging: &self.staging,
            staging_prefix: "staging".into(),
            holder: "desktop".into(),
            clock: TestClock,
            library_id: LibraryId::new(LIB).expect("library id"),
            bounds: SnapshotBounds::DEFAULT,
        }
    }

    /// The guard of the operation `operation_id`, journaling into this rig.
    pub fn guard<'g>(&'g self, operation_id: &'g str) -> Guard<'g> {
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
    pub fn library(&self) -> LibraryIndex {
        let options = CommitOptions::default();
        ready(self.profile().create_library(
            "Family archive",
            creation(),
            &options,
            &self.guard("op-create"),
        ))
        .expect("library")
    }

    /// How many versions the object at `object_root` has; 0 when there is none.
    pub fn versions(&self, object_root: &str) -> usize {
        match ready(Object::open(&self.root, object_root)) {
            Ok(object) => object.inventory().versions.len(),
            Err(_) => 0,
        }
    }

    /// The logical paths at the head of the object at `object_root`.
    pub fn head_paths(&self, object_root: &str) -> Vec<String> {
        let object = ready(Object::open(&self.root, object_root)).expect("object");
        let state = object.state(object.head()).expect("state");
        state.paths().map(str::to_string).collect()
    }

    /// Every stored key of `backend` with its bytes.
    pub fn dump(backend: &B) -> BTreeMap<String, Vec<u8>> {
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

    /// The decoded entities of the current-state derived snapshot, keyed by UUID.
    pub fn snapshot_entities(&self) -> BTreeMap<String, DerivedEntity> {
        ready(self.profile().read_derived())
            .expect("read")
            .map(|snapshot| snapshot.entities)
            .unwrap_or_default()
    }

    /// Delete every stored key under `prefix`.
    pub fn delete_prefix(&self, prefix: &str) {
        for key in Self::dump(&self.root)
            .keys()
            .filter(|k| k.starts_with(prefix))
        {
            ready(self.root.delete(&StorageKey::new(key).expect("key"))).expect("delete");
        }
    }
}

pub fn creation() -> Creation {
    Creation {
        created_at: "2026-12-12T00:00:00Z".into(),
        filesquid_version: "0.1.0".into(),
        filesquid_build: "test".into(),
        distribution: "filesquid".into(),
    }
}

/// A canonical UUID v4 made of `group` and `n`.
pub fn uuid(group: u32, n: u32) -> String {
    format!("{group:08x}-0000-4000-8000-{n:012x}")
}

/// A canonical UUID v4 whose leading hex digits spread evenly across all 4,096 shards,
/// matching real UUID v4 identifiers (ADR 021, ADR 042 Assumptions).
pub fn spread_uuid(group: u32, n: u32) -> String {
    let mixed = n.wrapping_mul(0x9e37_79b9) ^ (group.wrapping_mul(0x85eb_ca6b));
    format!("{mixed:08x}-{group:04x}-4000-8000-{n:012x}")
}

pub fn provenance() -> ProvenanceContext {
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
pub fn aggregate(id: &str, kind: &str, title: &str, parent: Option<&str>) -> AggregateRecord {
    let mut record = AggregateRecord::new(id, kind, title).expect("aggregate");
    record.item_mut().set_parent_id(parent).expect("parent");
    record
}

/// Write `item` through the profile under `operation_id`: its object version, the index
/// and the snapshot.
pub fn write<B: StorageBackend>(
    rig: &Rig<B>,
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

/// [`write`] for a change that must publish a version.
pub fn write_ok<B: StorageBackend>(
    rig: &Rig<B>,
    index: &mut LibraryIndex,
    item: &ItemRecord,
    operation_id: &str,
) -> CommitReceipt {
    write(rig, index, item, operation_id)
        .expect("write")
        .expect("a version")
}

/// The versions of every object of the storage root but the snapshot, by object root.
pub fn object_versions<B: StorageBackend>(rig: &Rig<B>) -> BTreeMap<String, usize> {
    RigKeys::object_roots(rig)
        .into_iter()
        .filter(|root| root != SNAPSHOT_ROOT)
        .map(|root| (root.clone(), rig.versions(&root)))
        .collect()
}

/// The operation message of `operation_id`, as every object version carries it.
pub fn message(operation_id: &str) -> String {
    operation_message(&OperationRecord {
        operation_id: operation_id.into(),
        kind: None,
        revision: "1".into(),
        created_id: None,
        deletion: None,
    })
}

/// A collection, a folder in it and a virtual collection, written through the profile.
pub fn organised<B: StorageBackend>(rig: &Rig<B>) -> (LibraryIndex, String, String, String) {
    let mut index = rig.library();
    let (collection, folder, list) = (uuid(1, 1), uuid(2, 1), uuid(3, 1));
    let items = [
        aggregate(&collection, TYPE_COLLECTION, "Summer", None),
        aggregate(&folder, TYPE_FOLDER, "Letters", Some(&collection)),
        aggregate(&list, TYPE_VIRTUAL_COLLECTION, "Best", None),
    ];
    for (n, record) in items.into_iter().enumerate() {
        write(
            rig,
            &mut index,
            &ItemRecord::Aggregate(record),
            &format!("op-org-{n}"),
        )
        .expect("write")
        .expect("a version");
    }
    (index, collection, folder, list)
}

/// The record of a first upload of [`BYTES`] named `name` under `parent`, by the operation
/// `operation_id`.
pub fn upload_record(
    file: &FileId,
    name: &str,
    parent: Option<&str>,
    operation_id: &str,
) -> FileRecord {
    let input = UploadInput {
        name,
        name_normalization: NameForm::Nfc,
        declared_size: BYTES.len() as u64,
        media_type: "image/jpeg",
        last_modified: None,
        operation_id: Some(operation_id),
        started: "2026-12-12T00:00:00Z",
        finished: "2026-12-12T00:00:01Z",
        object_version: "v1",
    };
    let mut record = new_upload_record(file, &input, BYTES).expect("record");
    record.item_mut().set_parent_id(parent).expect("parent");
    record
}

/// Commit the first version of a file named `name` in `parent` under `operation_id`, after
/// the parent check, and put it in the index: the object half of an upload or an import.
/// Answers the file and the identifiers whose snapshot entity changed.
pub fn commit_upload<B: StorageBackend>(
    rig: &Rig<B>,
    index: &mut LibraryIndex,
    (n, name): (u32, &str),
    parent: &str,
    operation_id: &str,
) -> (FileId, BTreeSet<String>) {
    let file = FileId::new(uuid(4, n)).expect("file id");
    let record = upload_record(&file, name, Some(parent), operation_id);
    let guard = rig.guard(operation_id);
    guard
        .checked_parent(index, file.as_str(), &EntryKind::File, Some(parent))
        .expect("parent allowed");
    let root = file_object_root(&file).expect("root");
    let area = StagingArea::new(&rig.staging, &format!("uploads/{root}")).expect("staging");
    let id = file_object_id(&file);
    let model = ChangeModel::new(&rig.root, &rig.leases, "desktop", &root, id, area);
    let meta = VersionMeta::new("2026-12-12T00:00:01Z").with_message(message(operation_id));
    let commit = commit_file_original(&model, &OwnerReadable, &file, &record, None, BYTES, meta);
    let receipt = ready(commit).expect("commit").expect("a version");
    let entry = Entry::of_file(file.as_str(), &record, &receipt.version.to_string());
    let changed = index.apply(entry);
    (file, changed)
}

/// Upload a file named `name` into `parent`: the parent check, the file object's first
/// version, the index and the snapshot.
pub fn upload<B: StorageBackend>(
    rig: &Rig<B>,
    index: &mut LibraryIndex,
    n: u32,
    name: &str,
    parent: &str,
) -> FileId {
    let (file, changed) = commit_upload(rig, index, (n, name), parent, "op-upload");
    ready(
        rig.profile()
            .sync_snapshot(index, &changed, &rig.guard("op-upload")),
    )
    .expect("snapshot");
    file
}

/// The record at the head of `file`'s object.
pub fn file_record<B: StorageBackend>(rig: &Rig<B>, file: &FileId) -> FileRecord {
    ready(read_file_original(&rig.root, &OwnerReadable, file))
        .expect("read")
        .expect("an original")
        .record
}

/// `record` of `file` as an item to write.
pub fn file_item(file: &FileId, record: FileRecord) -> ItemRecord {
    ItemRecord::File {
        id: file.as_str().to_string(),
        record,
    }
}

/// The aggregate record at the head of `id`'s object.
pub fn aggregate_record<B: StorageBackend>(rig: &Rig<B>, id: &str) -> AggregateRecord {
    ready(rig.profile().read_aggregate(id))
        .expect("read")
        .expect("an aggregate")
        .0
}

/// The derived entity of `id` in the snapshot.
pub fn derived<B: StorageBackend>(rig: &Rig<B>, _kind: &EntryKind, id: &str) -> DerivedEntity {
    let entities = rig.snapshot_entities();
    entities
        .get(id)
        .cloned()
        .unwrap_or_else(|| panic!("no entity {id}"))
}

pub fn deleted() -> DeletedState {
    DeletedState {
        deleted_at: DELETED_AT.into(),
        purge_after: PURGE_AFTER.into(),
    }
}

/// Reads of a rig's stored keys.
pub struct RigKeys;

impl RigKeys {
    /// The object roots of the storage root: every directory holding an object declaration.
    pub fn object_roots<B: StorageBackend>(rig: &Rig<B>) -> Vec<String> {
        Rig::dump(&rig.root)
            .keys()
            .filter_map(|key| key.strip_suffix("/0=ocfl_object_1.1"))
            .map(str::to_string)
            .collect()
    }
}

/// What a refused write must leave: no staged key, no new version, one journal entry.
pub fn assert_refused<B: StorageBackend>(
    rig: &Rig<B>,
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
