//! Step definitions of `aggregate_objects_and_derived_snapshot_API-S-039.feature` (Task
//! API-F2.36; API-S-039, ADR 042): the aggregate layout of the `canonical` profile on the
//! in-memory storage backend. Each scenario writes a library through the profile, as a
//! command will (Task API-F2.37), and reads back the objects, the index and the snapshot.

use crate::aggregate_fixture::*;
use crate::MonitorWorld;
use cucumber::{given, then, when};
use filesquid_api::canonical::profile::PendingOperation;
use filesquid_api::canonical::refusal::{
    REBUILD_OPERATION, SNAPSHOT_DISAGREED, SNAPSHOT_STALE, STALE_OPERATION,
};

/// The operation ID of the step under test.
const STEP_OPERATION: &str = "op-step";
/// The operation ID of the host that stopped before its snapshot.
const CRASHED_OPERATION: &str = "op-crashed";
/// The dates of the file that was deleted before its folder.
const EARLIER: (&str, &str) = ("2026-12-01T00:00:00Z", "2026-12-31T00:00:00Z");

/// What a step answered: a write's receipt or its refusal.
type StepOutcome = Result<Option<CommitReceipt>, ProfileError>;

/// Per-scenario state of the aggregate-layout steps.
#[derive(Default)]
pub struct AggregateWorld {
    /// The storage rig.
    rig: Option<Rig>,
    /// The library's index, as the host keeps it.
    index: Option<LibraryIndex>,
    /// The aggregates of the scenario by the name the feature gives them.
    ids: BTreeMap<String, String>,
    /// The scenario's file.
    file: Option<FileId>,
    /// What the step under test answered.
    outcome: Option<StepOutcome>,
    /// The storage root before the step under test.
    before: BTreeMap<String, Vec<u8>>,
    /// The versions of every object but the snapshot before the step under test.
    counts: BTreeMap<String, usize>,
    /// The snapshot's entities before it was deleted.
    snapshot: BTreeMap<String, DerivedEntity>,
    /// The operations the resume finished.
    resumed: Vec<PendingOperation>,
}

impl AggregateWorld {
    fn rig(&self) -> &Rig {
        self.rig.as_ref().expect("a storage rig")
    }

    fn id(&self, name: &str) -> String {
        self.ids
            .get(name)
            .cloned()
            .unwrap_or_else(|| panic!("no {name}"))
    }

    fn file(&self) -> &FileId {
        self.file.as_ref().expect("a file")
    }

    /// The versions of every object of the storage root but the snapshot.
    fn object_versions(&self) -> BTreeMap<String, usize> {
        let rig = self.rig();
        RigKeys::object_roots(rig)
            .into_iter()
            .filter(|root| root != SNAPSHOT_ROOT)
            .map(|root| (root.clone(), rig.versions(&root)))
            .collect()
    }

    /// Remember the storage as it is before the step under test, with an empty journal.
    fn begin(&mut self) {
        self.rig().journal.take();
        self.before = Rig::dump(&self.rig().root);
        self.counts = self.object_versions();
    }

    /// Write `record` as the step under test.
    fn write_aggregate(&mut self, record: AggregateRecord, operation_id: &str) {
        let mut index = self.index.take().expect("an index");
        let item = ItemRecord::Aggregate(record);
        self.outcome = Some(write(self.rig(), &mut index, &item, operation_id));
        self.index = Some(index);
    }

    /// Write `record` of the scenario's file as the step under test.
    fn write_file(&mut self, record: FileRecord, operation_id: &str) {
        let mut index = self.index.take().expect("an index");
        let item = file_item(self.file(), record);
        self.outcome = Some(write(self.rig(), &mut index, &item, operation_id));
        self.index = Some(index);
    }

    /// Add a folder titled `title` under `parent`, named `name` in the scenario.
    fn add_folder(&mut self, name: &str, n: u32, title: &str, parent: &str) -> String {
        let id = uuid(2, n);
        self.write_aggregate(aggregate(&id, TYPE_FOLDER, title, Some(parent)), "op-setup");
        self.outcome.take().expect("an outcome").expect("a folder");
        self.ids.insert(name.to_string(), id.clone());
        id
    }

    /// The identifier the outline's `parent` wording names, made first where it has to exist.
    fn parent_named(&mut self, parent: &str) -> String {
        let letters = self.id("Letters");
        match parent {
            "an aggregate that does not exist" => uuid(2, 404),
            "an aggregate of another library" => OTHER_LIBRARY_AGGREGATE.to_string(),
            "the library aggregate" => LIB.to_string(),
            "a virtual collection" => self.id("list"),
            "itself" => letters,
            "a folder beneath it" => self.add_folder("Inner", 50, "Inner", &letters),
            _ => self.deep_folder(),
        }
    }

    /// A folder with sixteen parents: the end of a chain of sixteen folders in the collection.
    fn deep_folder(&mut self) -> String {
        let mut parent = self.id("collection");
        for n in 0..16 {
            parent = self.add_folder(&format!("deep-{n}"), 100 + n, "Deep", &parent);
        }
        parent
    }
}

fn state(world: &mut MonitorWorld) -> &mut AggregateWorld {
    &mut world.aggregates
}

#[given(expr = "aggregate-layout library {string} was just created")]
fn library_created(world: &mut MonitorWorld, name: String) {
    let w = state(world);
    let rig = Rig::new();
    assert_eq!(name, "Family archive");
    w.index = Some(rig.library());
    w.rig = Some(rig);
    w.begin();
}

#[given(
    expr = "aggregate-layout library with a collection, the folders {string} and {string} and a file in {string}"
)]
fn library_organised(world: &mut MonitorWorld, first: String, second: String, home: String) {
    let w = state(world);
    let rig = Rig::new();
    let (index, collection, folder, list) = organised(&rig);
    w.rig = Some(rig);
    w.index = Some(index);
    w.ids.insert("collection".into(), collection.clone());
    w.ids.insert(first, folder);
    w.ids.insert("list".into(), list);
    let other = w.add_folder(&second, 2, &second, &collection);
    assert_eq!(w.id(&home), other);
    let mut index = w.index.take().expect("an index");
    w.file = Some(upload(w.rig(), &mut index, 1, "a.jpg", &other));
    w.index = Some(index);
    w.begin();
}

#[given("aggregate-layout owner deleted the file earlier")]
fn file_deleted_earlier(world: &mut MonitorWorld) {
    let w = state(world);
    let mut record = file_record(w.rig(), w.file());
    record
        .item_mut()
        .set_deleted(EARLIER.0, EARLIER.1)
        .expect("deleted");
    w.write_file(record, "op-earlier");
    w.outcome.take().expect("an outcome").expect("a version");
}

#[given(
    expr = "aggregate-layout host stopped after renaming the folder {string} and before the snapshot"
)]
fn host_stopped(world: &mut MonitorWorld, folder: String) {
    let w = state(world);
    let mut record = aggregate_record(w.rig(), &w.id(&folder));
    record.set_title("Renamed").expect("title");
    let options = CommitOptions {
        message: Some(message(CRASHED_OPERATION)),
        ..CommitOptions::default()
    };
    let item = ItemRecord::Aggregate(record);
    let index = w.index.as_ref().expect("an index");
    let guard = w.rig().guard(CRASHED_OPERATION);
    ready(
        w.rig()
            .profile()
            .commit_item(index, &item, &options, &guard),
    )
    .expect("commit")
    .expect("a version");
}

#[given("aggregate-layout snapshot directory was deleted")]
fn snapshot_deleted(world: &mut MonitorWorld) {
    let w = state(world);
    w.snapshot = w.rig().snapshot_entities();
    w.rig().delete_prefix("extensions/filesquid-snapshot/");
    assert!(w.rig().snapshot_entities().is_empty());
}

#[given("aggregate-layout storage root also has a snapshot OCFL object")]
fn snapshot_object_beside_aggregate(world: &mut MonitorWorld) {
    let w = state(world);
    let rig = w.rig();
    let area = StagingArea::new(&rig.staging, "old/snap-beside").expect("staging");
    let id = format!("urn:filesquid:snapshot:{LIB}");
    let model = ChangeModel::new(&rig.root, &rig.leases, "desktop", SNAPSHOT_ROOT, id, area);
    let mut delta = SnapshotDelta::default();
    delta
        .puts
        .insert("library.json".into(), b"{\"schema\":2}".to_vec());
    let meta = VersionMeta::new("2026-12-12T00:00:00Z");
    ready(commit_snapshot(&model, &OwnerReadable, &delta, meta))
        .expect("commit")
        .expect("a version");
    w.begin();
}

#[given("aggregate-layout storage root in the snapshot-only layout")]
fn snapshot_only_root(world: &mut MonitorWorld) {
    let w = state(world);
    let rig = Rig::new();
    let area = StagingArea::new(&rig.staging, "old/snapshot").expect("staging");
    let id = format!("urn:uuid:{LIB}");
    let model = ChangeModel::new(&rig.root, &rig.leases, "desktop", SNAPSHOT_ROOT, id, area);
    let mut delta = SnapshotDelta::default();
    delta
        .puts
        .insert("library.json".into(), b"{\"schema\":1}".to_vec());
    let meta = VersionMeta::new("2026-10-19T00:00:00Z");
    ready(commit_snapshot(&model, &OwnerReadable, &delta, meta))
        .expect("commit")
        .expect("a version");
    w.rig = Some(rig);
    w.begin();
}

#[when(expr = "aggregate-layout owner moves the folder {string} into the folder {string}")]
fn move_folder(world: &mut MonitorWorld, folder: String, parent: String) {
    let w = state(world);
    let mut record = aggregate_record(w.rig(), &w.id(&folder));
    let parent = w.id(&parent);
    record
        .item_mut()
        .set_parent_id(Some(&parent))
        .expect("parent");
    w.begin();
    w.write_aggregate(record, STEP_OPERATION);
}

#[when(
    regex = r#"^aggregate-layout owner moves the folder "Letters" into (an aggregate that does not exist|an aggregate of another library|the library aggregate|a virtual collection|itself|a folder beneath it|a chain sixteen parents deep)$"#
)]
fn move_into_refused_parent(world: &mut MonitorWorld, parent: String) {
    let w = state(world);
    let parent = w.parent_named(&parent);
    let mut record = aggregate_record(w.rig(), &w.id("Letters"));
    record
        .item_mut()
        .set_parent_id(Some(&parent))
        .expect("parent");
    w.begin();
    w.write_aggregate(record, STEP_OPERATION);
}

#[when(expr = "aggregate-layout owner deletes the folder {string}")]
fn delete_folder(world: &mut MonitorWorld, folder: String) {
    let w = state(world);
    let mut record = aggregate_record(w.rig(), &w.id(&folder));
    record
        .item_mut()
        .set_deleted(DELETED_AT, PURGE_AFTER)
        .expect("deleted");
    w.begin();
    w.write_aggregate(record, STEP_OPERATION);
}

#[when(expr = "aggregate-layout owner restores the folder {string}")]
fn restore_folder(world: &mut MonitorWorld, folder: String) {
    let w = state(world);
    let mut record = aggregate_record(w.rig(), &w.id(&folder));
    record.item_mut().clear_deleted();
    w.begin();
    w.write_aggregate(record, STEP_OPERATION);
}

#[when("aggregate-layout owner lists the file and a purged file in a virtual collection")]
fn list_members(world: &mut MonitorWorld) {
    let w = state(world);
    let mut record = aggregate_record(w.rig(), &w.id("list"));
    let members = vec![uuid(4, 404), w.file().as_str().to_string()];
    record.set_members(members).expect("members");
    w.begin();
    w.write_aggregate(record, STEP_OPERATION);
}

#[when("aggregate-layout host resumes")]
fn host_resumes(world: &mut MonitorWorld) {
    let w = state(world);
    w.resumed = ready(w.rig().profile().resume(&w.rig().guard("op-resume"))).expect("resume");
}

#[when("aggregate-layout owner creates a folder with a shard bound smaller than one entity")]
fn create_folder_small_shard_bound(world: &mut MonitorWorld) {
    let w = state(world);
    w.begin();
    let mut index = w.index.take().expect("an index");
    let collection = w.id("collection");
    // Choose a bound larger than the existing shard so pre-existing shards stay readable,
    // and add a folder sharing that shard prefix whose line pushes the shard over the bound.
    let existing_key = StorageKey::new(&shard_key(&collection).expect("key")).expect("key");
    let existing_len = ready(read_verified(&w.rig().root, &existing_key, 16 * 1024))
        .expect("shard")
        .len();
    let item = ItemRecord::Aggregate(aggregate(
        &uuid(1, 88),
        TYPE_FOLDER,
        "Overflow",
        Some(&collection),
    ));
    let mut profile = w.rig().profile();
    profile.bounds = SnapshotBounds {
        max_shard_bytes: existing_len + 32,
        ..SnapshotBounds::DEFAULT
    };
    let options = CommitOptions {
        message: Some(message(STEP_OPERATION)),
        ..CommitOptions::default()
    };
    w.outcome = Some(ready(profile.write_item(
        &mut index,
        &item,
        &options,
        &w.rig().guard(STEP_OPERATION),
    )));
    w.index = Some(index);
}

#[when("aggregate-layout owner creates a folder at the library entity limit")]
fn create_folder_at_entity_limit(world: &mut MonitorWorld) {
    let w = state(world);
    w.begin();
    let mut index = w.index.take().expect("an index");
    let collection = w.id("collection");
    let item = ItemRecord::Aggregate(aggregate(
        &uuid(2, 89),
        TYPE_FOLDER,
        "TooMany",
        Some(&collection),
    ));
    let mut profile = w.rig().profile();
    profile.bounds = SnapshotBounds {
        max_entities: index.len(),
        ..SnapshotBounds::DEFAULT
    };
    w.outcome = Some(ready(profile.write_item(
        &mut index,
        &item,
        &CommitOptions::default(),
        &w.rig().guard(STEP_OPERATION),
    )));
    w.index = Some(index);
}

#[when("aggregate-layout host rebuilds the snapshot")]
fn host_rebuilds(world: &mut MonitorWorld) {
    let w = state(world);
    w.rig().journal.take();
    let rebuilt = ready(
        w.rig()
            .profile()
            .rebuild_snapshot(&w.rig().guard("op-rebuild")),
    );
    assert!(rebuilt.expect("rebuild").disagreed);
}

#[when(expr = "aggregate-layout request writes an aggregate of the type {string}")]
fn write_reserved_type(world: &mut MonitorWorld, kind: String) {
    let w = state(world);
    assert_eq!(kind, TYPE_LIBRARY);
    let record = AggregateRecord::library(&uuid(9, 1), "Another", creation()).expect("record");
    w.begin();
    w.write_aggregate(record, STEP_OPERATION);
}

#[when("aggregate-layout host opens the storage root")]
fn host_opens(world: &mut MonitorWorld) {
    let w = state(world);
    w.begin();
    let checked = ready(
        w.rig()
            .profile()
            .check_layout(&w.rig().guard(STEP_OPERATION)),
    );
    w.outcome = Some(checked.map(|()| None));
}

#[then(
    expr = "aggregate-layout storage root should hold exactly one library aggregate named {string}"
)]
fn one_library_aggregate(world: &mut MonitorWorld, name: String) {
    let w = state(world);
    let roots = RigKeys::object_roots(w.rig());
    assert_eq!(roots, [format!("aggregates/{LIB}")]);
    let record = aggregate_record(w.rig(), LIB);
    assert_eq!(record.kind(), TYPE_LIBRARY);
    assert_eq!(record.title(), name);
}

#[then(
    "aggregate-layout snapshot should live outside OCFL versioning under extensions/filesquid-snapshot/"
)]
fn snapshot_outside_ocfl(world: &mut MonitorWorld) {
    let w = state(world);
    assert!(!RigKeys::object_roots(w.rig()).contains(&SNAPSHOT_ROOT.to_string()));
    let snap = ready(w.rig().profile().read_derived())
        .expect("read")
        .expect("complete snapshot");
    assert_eq!(snap.manifest.schema, SNAPSHOT_SCHEMA);
    assert_eq!(snap.manifest.library_id, LIB);
    assert_eq!(snap.manifest.state, SnapshotState::Complete);
}

#[then("aggregate-layout storage root should hold the fixed snapshot description file")]
fn has_description_file(world: &mut MonitorWorld) {
    let w = state(world);
    let stored = Rig::dump(&w.rig().root);
    assert_eq!(
        stored.get(SNAPSHOT_DESCRIPTION_KEY).map(Vec::as_slice),
        Some(SNAPSHOT_DESCRIPTION.as_bytes())
    );
}

#[then("aggregate-layout snapshot should equal a rebuild from the objects alone")]
fn snapshot_equals_rebuild(world: &mut MonitorWorld) {
    let w = state(world);
    let read = ready(w.rig().profile().read_objects()).expect("objects");
    let derived = read.index.derived_entities().expect("entities");
    assert_eq!(derived, w.rig().snapshot_entities());
}

/// Assert the step under test wrote one version, of the object at `object_root` only.
fn assert_one_version(w: &mut AggregateWorld, object_root: &str) {
    let outcome = w.outcome.take().expect("an outcome");
    outcome.expect("committed").expect("a version");
    let mut expected = w.counts.clone();
    *expected.get_mut(object_root).expect("the object") += 1;
    assert_eq!(w.object_versions(), expected);
}

#[then(
    expr = "aggregate-layout change should write exactly one object version, of the folder {string}"
)]
fn one_version_of_folder(world: &mut MonitorWorld, folder: String) {
    let w = state(world);
    let root = format!("aggregates/{}", w.id(&folder));
    assert_one_version(w, &root);
}

#[then(
    "aggregate-layout change should write exactly one object version, of the virtual collection"
)]
fn one_version_of_list(world: &mut MonitorWorld) {
    let w = state(world);
    let root = format!("aggregates/{}", w.id("list"));
    assert_one_version(w, &root);
}

#[then(expr = "aggregate-layout file should have the collection logical path {string}")]
fn file_path(world: &mut MonitorWorld, path: String) {
    let w = state(world);
    let index = w.index.as_ref().expect("an index");
    assert_eq!(index.logical_path(w.file().as_str()), Some(path));
    let home = index.home_collection(w.file().as_str());
    assert_eq!(home.map(str::to_string), Some(w.id("collection")));
}

/// The effective deleted state of the scenario's file in the index and in the snapshot.
fn effective_states(w: &AggregateWorld) -> (Option<DeletedState>, Option<DeletedState>) {
    let index = w.index.as_ref().expect("an index");
    let entity = derived(w.rig(), &EntryKind::File, w.file().as_str());
    let DerivedEntity::File(entity) = entity else {
        panic!("not a file entity");
    };
    (
        index.effective_deleted(w.file().as_str()),
        entity.effective_deleted,
    )
}

#[then("aggregate-layout file should read as deleted with the folder's dates")]
fn file_reads_deleted(world: &mut MonitorWorld) {
    let w = state(world);
    assert_eq!(effective_states(w), (Some(deleted()), Some(deleted())));
}

#[then("aggregate-layout file's own record should hold no deleted state")]
fn file_record_not_deleted(world: &mut MonitorWorld) {
    let w = state(world);
    assert_eq!(file_record(w.rig(), w.file()).item().deleted(), None);
    assert_eq!(w.counts[&file_object_root(w.file()).expect("root")], 1);
    assert_eq!(
        w.rig().versions(&file_object_root(w.file()).expect("root")),
        1
    );
}

#[then("aggregate-layout file should still read as deleted with its own earlier dates")]
fn file_keeps_own_dates(world: &mut MonitorWorld) {
    let w = state(world);
    let own = Some(DeletedState {
        deleted_at: EARLIER.0.into(),
        purge_after: EARLIER.1.into(),
    });
    assert_eq!(effective_states(w), (own.clone(), own));
}

#[then(expr = "aggregate-layout file should still name the folder {string} as its parent")]
fn file_keeps_parent(world: &mut MonitorWorld, folder: String) {
    let w = state(world);
    let record = file_record(w.rig(), w.file());
    assert_eq!(
        record.item().parent_id().map(str::to_string),
        Some(w.id(&folder))
    );
}

#[then("aggregate-layout virtual collection should list the file only")]
fn list_shows_file_only(world: &mut MonitorWorld) {
    let w = state(world);
    let list = w.id("list");
    let index = w.index.as_ref().expect("an index");
    assert_eq!(index.listed_members(&list), [w.file().as_str()]);
    assert_eq!(aggregate_record(w.rig(), &list).members().len(), 2);
}

#[then("aggregate-layout resume should bring the snapshot up to date under the same operation ID")]
fn resume_wrote_one(world: &mut MonitorWorld) {
    let w = state(world);
    assert_eq!(w.resumed.len(), 1);
    assert_eq!(
        w.resumed[0].operation_id.as_deref(),
        Some(CRASHED_OPERATION)
    );
}

#[then("aggregate-layout second resume should write nothing")]
fn second_resume(world: &mut MonitorWorld) {
    let w = state(world);
    assert!(ready(w.rig().profile().pending())
        .expect("pending")
        .is_empty());
    assert!(
        ready(w.rig().profile().resume(&w.rig().guard("op-resume-2")))
            .expect("resume")
            .is_empty()
    );
}

#[then("aggregate-layout snapshot should equal the one before")]
fn snapshot_as_before(world: &mut MonitorWorld) {
    let w = state(world);
    assert!(!w.snapshot.is_empty());
    assert_eq!(w.rig().snapshot_entities(), w.snapshot);
}

#[then("aggregate-layout rebuild should be journaled once")]
fn rebuild_journaled(world: &mut MonitorWorld) {
    let w = state(world);
    let journaled = w.rig().journal.take();
    assert_eq!(journaled.len(), 1, "{journaled:?}");
    assert_eq!(journaled[0].operation, REBUILD_OPERATION);
    assert_eq!(journaled[0].error_code.as_deref(), Some(SNAPSHOT_DISAGREED));
    assert_eq!(journaled[0].operation_id.as_deref(), Some("op-rebuild"));
}

#[then("aggregate-layout storage root should hold no snapshot OCFL object")]
fn no_snapshot_ocfl_object(world: &mut MonitorWorld) {
    let w = state(world);
    assert!(!RigKeys::object_roots(w.rig()).contains(&SNAPSHOT_ROOT.to_string()));
}

#[then("aggregate-layout command should succeed and mark the snapshot stale")]
fn command_succeeded_and_stale(world: &mut MonitorWorld) {
    let w = state(world);
    let outcome = w.outcome.take().expect("an outcome");
    outcome.expect("must not refuse").expect("a version");
    let raw: SnapshotManifest = serde_json::from_slice(
        &ready(read_verified(
            &w.rig().root,
            &StorageKey::new(SNAPSHOT_MANIFEST_KEY).expect("key"),
            16 * 1024,
        ))
        .expect("manifest"),
    )
    .expect("json");
    assert_eq!(raw.state, SnapshotState::Stale);
}

#[then("aggregate-layout stale transition should be journaled once")]
fn stale_journaled(world: &mut MonitorWorld) {
    let w = state(world);
    let journaled = w.rig().journal.take();
    assert_eq!(journaled.len(), 1, "{journaled:?}");
    assert_eq!(journaled[0].operation, STALE_OPERATION);
    assert_eq!(journaled[0].error_code.as_deref(), Some(SNAPSHOT_STALE));
    assert_eq!(journaled[0].operation_id.as_deref(), Some(STEP_OPERATION));
}

#[then(expr = "aggregate-layout change should be refused as {word} with the code {string}")]
fn change_refused(world: &mut MonitorWorld, kind: String, code: String) {
    let w = state(world);
    let outcome = w.outcome.as_ref().expect("an outcome");
    let error = outcome.as_ref().expect_err("a refusal");
    assert_eq!((error.kind(), error.code()), (kind.as_str(), code.as_str()));
}

#[then("aggregate-layout refusal should say the library has to be created again")]
fn refusal_message(world: &mut MonitorWorld) {
    let w = state(world);
    let outcome = w.outcome.as_ref().expect("an outcome");
    let message = outcome.as_ref().expect_err("a refusal").message();
    assert!(message.contains("development build"), "{message}");
    assert!(message.contains("created again"), "{message}");
}

#[then("aggregate-layout storage should be unchanged with nothing staged")]
fn storage_unchanged(world: &mut MonitorWorld) {
    let w = state(world);
    assert_eq!(
        Rig::dump(&w.rig().root),
        w.before,
        "byte for byte unchanged"
    );
    assert!(Rig::dump(&w.rig().staging).is_empty(), "nothing is staged");
}

#[then("aggregate-layout refusal should be journaled once")]
fn refusal_journaled(world: &mut MonitorWorld) {
    let w = state(world);
    let journaled = w.rig().journal.take();
    assert_eq!(journaled.len(), 1, "{journaled:?}");
    let outcome = w.outcome.as_ref().expect("an outcome");
    let code = outcome.as_ref().expect_err("a refusal").code();
    assert_eq!(journaled[0].error_code.as_deref(), Some(code));
    assert_eq!(journaled[0].operation_id.as_deref(), Some(STEP_OPERATION));
}
