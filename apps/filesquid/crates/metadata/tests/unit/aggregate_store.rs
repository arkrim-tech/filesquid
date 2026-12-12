//! The `ocfl` store keeps an aggregate's record and a file's item state
//! (MD-0.11; MD-S-015, MD-S-014, ADR 042 Decisions 7 and 8): every change is
//! exactly one OCFL version with the caller's commit options, a moved head is
//! rebased, a concurrent change of the same record is a conflict that
//! overwrites nothing, and neither an outgoing copy with its title withheld
//! nor a record of the earlier layout is saved.

use std::sync::atomic::{AtomicBool, Ordering};

use filesquid_metadata::aggregate::{
    AggregateError, AggregateRecord, TYPE_COLLECTION, TYPE_FOLDER, TYPE_VIRTUAL_COLLECTION,
};
use filesquid_metadata::file_record::{FileRecord, RecordError};
use filesquid_metadata::file_ref::FileRef;
use filesquid_metadata::import::scrub::IdentityClass;
use filesquid_metadata::import::NameForm;
use filesquid_metadata::raw::Raw;
use filesquid_metadata::store::ocfl::{CommitOptions, OcflStore};
use filesquid_metadata::store::{MetadataStore, StoreError};
use filesquid_metadata::MetadataNamespace;
use filesquid_ocfl::inventory::User;
use filesquid_ocfl::read::Object;
use filesquid_ocfl::storage::MemoryBackend;
use filesquid_ocfl::validate::validate_object;
use filesquid_ocfl::write::{Clock, SystemClock};

#[path = "../support/import_rig.rs"]
mod import;
#[path = "../support/ocfl_rig.rs"]
mod rig;

use rig::{object_root, ready, Leases, Rig};

/// The aggregate.
const ID: &str = "0f3e9a52-aaaa-4bbb-8ccc-0123456789ab";

/// Its OCFL object.
const OBJECT: &str = "urn:uuid:0f3e9a52-aaaa-4bbb-8ccc-0123456789ab";

/// Its record's logical path (ADR 042 Decision 1).
const RECORD: &str = "metadata/0f3e9a52-aaaa-4bbb-8ccc-0123456789ab.metadata.md";

/// A parent aggregate.
const PARENT: &str = "7b0c2f8e-1111-4222-8333-444455556666";

/// The reference to the aggregate's record.
fn aggregate() -> FileRef {
    FileRef::new(OBJECT, RECORD)
        .unwrap()
        .with_record_path(RECORD)
        .unwrap()
}

/// The folder "Letters".
fn folder() -> AggregateRecord {
    AggregateRecord::new(ID, TYPE_FOLDER, "Letters").unwrap()
}

/// Commit `record` with the default options; the new version's name.
fn commit(rig: &Rig<MemoryBackend>, record: &AggregateRecord) -> Option<String> {
    let store = rig.store();
    let receipt =
        ready(store.commit_aggregate_record_with(&aggregate(), record, &CommitOptions::default()))
            .expect("commit");
    receipt.map(|receipt| receipt.version.to_string())
}

/// The aggregate record at the head.
fn read(rig: &Rig<MemoryBackend>) -> AggregateRecord {
    ready(rig.store().read_aggregate_record(&aggregate()))
        .expect("read")
        .expect("a record")
}

#[test]
fn an_aggregate_object_holds_only_its_record_and_is_valid_ocfl() {
    let rig = Rig::memory();
    assert_eq!(commit(&rig, &folder()).as_deref(), Some("v1"));
    assert_eq!(read(&rig), folder());
    let content: Vec<String> = rig
        .snapshot(&format!("{}/", object_root(OBJECT)))
        .into_keys()
        .filter(|key| key.contains("/content/"))
        .collect();
    assert_eq!(
        content,
        [format!("{}/v1/content/{RECORD}", object_root(OBJECT))],
        "metadata only, no content bytes"
    );
    let report = ready(validate_object(&rig.storage, &object_root(OBJECT))).unwrap();
    assert!(report.is_valid(), "{:?}", report.errors());
    assert_eq!(
        ready(
            rig.store().read_aggregate_record(
                &FileRef::new("urn:uuid:11111111-1111-4111-8111-111111111111", RECORD)
                    .unwrap()
                    .with_record_path(RECORD)
                    .unwrap()
            )
        )
        .unwrap(),
        None,
        "no object, no record"
    );
}

#[test]
fn every_change_is_exactly_one_version_and_an_unchanged_record_publishes_nothing() {
    let rig = Rig::memory();
    commit(&rig, &folder());
    assert_eq!(commit(&rig, &folder()), None, "unchanged");
    let mut moved = folder();
    moved.item_mut().set_parent_id(Some(PARENT)).unwrap();
    assert_eq!(commit(&rig, &moved).as_deref(), Some("v2"), "a move");
    let mut hidden = moved.clone();
    hidden.item_mut().set_hidden(true);
    assert_eq!(commit(&rig, &hidden).as_deref(), Some("v3"), "hiding");
    let mut deleted = hidden.clone();
    deleted
        .item_mut()
        .set_deleted("2026-12-11T10:00:00Z", "2027-01-10T10:00:00Z")
        .unwrap();
    assert_eq!(commit(&rig, &deleted).as_deref(), Some("v4"), "deleting");
    let mut placed = deleted.clone();
    placed.item_mut().set_order_key(Some("V")).unwrap();
    assert_eq!(commit(&rig, &placed).as_deref(), Some("v5"), "reordering");
    let mut renamed = placed.clone();
    renamed.set_title("Postcards").unwrap();
    assert_eq!(commit(&rig, &renamed).as_deref(), Some("v6"), "renaming");
    assert_eq!(read(&rig), renamed);
    assert_eq!(rig.versions(OBJECT).len(), 6);
    let v1 = ready(
        rig.store()
            .read_aggregate_record(&aggregate().with_version("v1")),
    )
    .unwrap()
    .unwrap();
    assert_eq!(v1, folder(), "an earlier version is never rewritten");
}

#[test]
fn a_commit_uses_the_callers_user_and_message_and_returns_its_receipt() {
    let rig = Rig::memory();
    let options = CommitOptions {
        user: Some(User {
            name: "FileSquid installation".to_string(),
            address: Some("urn:uuid:0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d".to_string()),
        }),
        message: Some("filesquid.operation.v1 {}".to_string()),
        bound: None,
    };
    let receipt = ready(rig.store().commit_aggregate_record_with(
        &aggregate(),
        &folder(),
        &options,
    ))
    .unwrap()
    .expect("a receipt to journal");
    assert_eq!(receipt.object_id, OBJECT);
    assert_eq!(receipt.version.to_string(), "v1");
    let object = ready(Object::open(&rig.storage, &object_root(OBJECT))).unwrap();
    let last = object.history().pop().unwrap();
    assert_eq!(last.message.as_deref(), Some("filesquid.operation.v1 {}"));
    assert_eq!(last.user.unwrap().name, "FileSquid installation");
}

/// A clock that, the first time the store asks it for the time, has another
/// writer commit `path` with `bytes` to the aggregate's object.
struct OtherWriterOnFirstTick<'r> {
    rig: &'r Rig<MemoryBackend>,
    path: &'static str,
    bytes: Vec<u8>,
    fired: AtomicBool,
}

impl Clock for OtherWriterOnFirstTick<'_> {
    fn now_millis(&self) -> Option<u64> {
        if !self.fired.swap(true, Ordering::SeqCst) {
            self.rig.seed(OBJECT, &[(self.path, &self.bytes)]);
        }
        SystemClock.now_millis()
    }
}

/// The store type of the racing tests.
type RacingStore<'r> = OcflStore<
    'r,
    MemoryBackend,
    Leases,
    MemoryBackend,
    OtherWriterOnFirstTick<'r>,
    fn(&str) -> String,
>;

/// A store over `rig` during whose commit another writer commits `path`.
fn racing_store<'r>(
    rig: &'r Rig<MemoryBackend>,
    path: &'static str,
    bytes: Vec<u8>,
) -> RacingStore<'r> {
    OcflStore {
        clock: OtherWriterOnFirstTick {
            rig,
            path,
            bytes,
            fired: AtomicBool::new(false),
        },
        storage: &rig.storage,
        reservations: &rig.leases,
        staging: &rig.staging,
        staging_prefix: "metadata-changes".to_string(),
        holder: "metadata-test".to_string(),
        object_root: object_root as fn(&str) -> String,
    }
}

#[test]
fn an_edit_whose_base_head_moved_is_rebased() {
    let rig = Rig::memory();
    commit(&rig, &folder());
    let store = racing_store(&rig, "provenance/other.jsonld", b"{}".to_vec());
    let mut hidden = folder();
    hidden.item_mut().set_hidden(true);
    let receipt =
        ready(store.commit_aggregate_record_with(&aggregate(), &hidden, &CommitOptions::default()))
            .expect("the edit rebases")
            .expect("a version");
    assert_eq!(
        receipt.version.to_string(),
        "v3",
        "past the other writer's v2"
    );
    assert_eq!(read(&rig), hidden);
}

#[test]
fn a_concurrent_change_of_the_same_field_is_a_conflict_that_overwrites_nothing() {
    let rig = Rig::memory();
    commit(&rig, &folder());
    let mut theirs = folder();
    theirs.set_title("Postcards").unwrap();
    let store = racing_store(&rig, RECORD, theirs.to_markdown().into_bytes());
    let mut ours = folder();
    ours.set_title("Telegrams").unwrap();
    let result =
        ready(store.commit_aggregate_record_with(&aggregate(), &ours, &CommitOptions::default()));
    assert!(
        matches!(result, Err(StoreError::Conflict { .. })),
        "{:?}",
        result.err()
    );
    assert_eq!(read(&rig), theirs, "the other writer's title stands");
    assert_eq!(rig.versions(OBJECT), ["v1", "v2"]);
}

#[test]
fn an_edit_made_from_a_version_that_is_no_longer_the_head_is_a_conflict() {
    let rig = Rig::memory();
    commit(&rig, &folder());
    let mut theirs = folder();
    theirs.item_mut().set_order_key(Some("A")).unwrap();
    commit(&rig, &theirs);
    let mut ours = folder();
    ours.item_mut().set_order_key(Some("B")).unwrap();
    let result = ready(rig.store().commit_aggregate_record_with(
        &aggregate().with_version("v1"),
        &ours,
        &CommitOptions::default(),
    ));
    assert!(
        matches!(result, Err(StoreError::Conflict { .. })),
        "{:?}",
        result.err()
    );
    assert_eq!(read(&rig), theirs);
}

#[test]
fn an_outgoing_copy_with_its_title_withheld_is_not_saved() {
    let rig = Rig::memory();
    commit(&rig, &folder());
    let copy = folder().scrubbed(&IdentityClass::ALL);
    let result = ready(rig.store().commit_aggregate_record_with(
        &aggregate(),
        &copy,
        &CommitOptions::default(),
    ));
    assert!(
        matches!(
            result,
            Err(StoreError::Aggregate(AggregateError::TitleWithheld))
        ),
        "{:?}",
        result.err()
    );
    assert_eq!(rig.versions(OBJECT), ["v1"]);
}

#[test]
fn a_save_cannot_change_the_identifier_and_an_aggregate_is_not_read_as_a_file() {
    let rig = Rig::memory();
    commit(&rig, &folder());
    let other = AggregateRecord::new(PARENT, TYPE_FOLDER, "Letters").unwrap();
    let result = ready(rig.store().commit_aggregate_record_with(
        &aggregate(),
        &other,
        &CommitOptions::default(),
    ));
    assert!(
        matches!(
            result,
            Err(StoreError::Aggregate(AggregateError::IdentifierChanged))
        ),
        "{:?}",
        result.err()
    );
    assert_eq!(rig.versions(OBJECT), ["v1"]);
    let read_as_file = ready(rig.store().read_file_record(&aggregate()));
    assert!(
        matches!(
            read_as_file,
            Err(StoreError::Record(RecordError::UnsupportedSchema))
        ),
        "{:?}",
        read_as_file.err()
    );
}

#[test]
fn a_statements_only_save_keeps_the_aggregates_header_and_members() {
    let rig = Rig::memory();
    let mut list = AggregateRecord::new(ID, TYPE_VIRTUAL_COLLECTION, "Favourites").unwrap();
    list.push_member(PARENT).unwrap();
    commit(&rig, &list);
    let store = rig.store();
    let mut statements = ready(store.load(&aggregate())).unwrap();
    assert_eq!(statements.get("dcterms:title").unwrap().value, "Favourites");
    statements
        .set(MetadataNamespace::Dcterms, "description", "Hand picked")
        .unwrap();
    ready(store.save(&aggregate(), &statements)).unwrap();
    let now = read(&rig);
    assert_eq!(now.members(), [PARENT]);
    assert_eq!(now.kind(), TYPE_VIRTUAL_COLLECTION);
    assert_eq!(
        now.statements().get("dcterms:description").unwrap().value,
        "Hand picked"
    );
    let mut untitled = statements.clone();
    untitled.statements.retain(|s| s.term != "title");
    let result = ready(store.save(&aggregate(), &untitled));
    assert!(
        matches!(
            result,
            Err(StoreError::Aggregate(AggregateError::InvalidTitle))
        ),
        "{:?}",
        result.err()
    );
    assert_eq!(rig.versions(OBJECT), ["v1", "v2"]);
}

/// The object of the file-record tests.
const FILE_OBJECT: &str = import::OBJECT;

/// The reference to the stored original and its record.
fn file() -> FileRef {
    FileRef::new(FILE_OBJECT, import::STORED)
        .unwrap()
        .with_record_path(import::RECORD)
        .unwrap()
}

/// The standard file record.
fn file_record() -> FileRecord {
    FileRecord::new(
        Raw::from_bytes(b"Holiday 2023.JPG"),
        NameForm::Nfc,
        Some("JPG".to_string()),
        None,
        Some("image/jpeg".to_string()),
        import::entry(),
    )
    .unwrap()
}

/// Import the standard file: its bytes and its record in `v1`.
fn import_file(rig: &Rig<MemoryBackend>) {
    let store = rig.store();
    let model = store.change_model(FILE_OBJECT).unwrap();
    ready(model.reset()).unwrap();
    ready(model.stage_bytes(import::STORED, b"pixels")).unwrap();
    ready(store.commit_import_with(&file(), &file_record(), &CommitOptions::default()))
        .expect("import")
        .expect("a version");
}

#[test]
fn moving_hiding_deleting_or_placing_a_file_writes_one_version_of_its_record() {
    let rig = Rig::memory();
    import_file(&rig);
    let store = rig.store();
    let mut record = ready(store.read_file_record(&file())).unwrap().unwrap();
    record.item_mut().set_parent_id(Some(PARENT)).unwrap();
    let moved = ready(store.commit_file_record(&file(), &record)).unwrap();
    assert_eq!(moved.map(|v| v.to_string()).as_deref(), Some("v2"));
    record.item_mut().set_hidden(true);
    record
        .item_mut()
        .set_deleted("2026-12-11T10:00:00Z", "2027-01-10T10:00:00Z")
        .unwrap();
    record.item_mut().set_order_key(Some("V")).unwrap();
    let changed = ready(store.commit_file_record(&file(), &record)).unwrap();
    assert_eq!(changed.map(|v| v.to_string()).as_deref(), Some("v3"));
    let now = ready(store.read_file_record(&file())).unwrap().unwrap();
    assert_eq!(now, record);
    assert_eq!(
        now.imports(),
        file_record().imports(),
        "the import section stays"
    );
    let statements = ready(store.load(&file())).unwrap();
    assert_eq!(
        statements.get("dcterms:isPartOf").unwrap().value,
        format!("urn:uuid:{PARENT}"),
        "the parent link reads as a statement"
    );
    ready(store.save(&file(), &statements)).unwrap();
    assert_eq!(
        rig.versions(FILE_OBJECT).len(),
        3,
        "an unchanged save publishes nothing"
    );
}

#[test]
fn a_record_of_the_earlier_layout_is_reported_and_never_written_over() {
    let rig = Rig::memory();
    let v1 = file_record()
        .to_markdown()
        .replace("filesquid.original.v2", "filesquid.original.v1");
    rig.seed(
        FILE_OBJECT,
        &[(import::STORED, b"pixels"), (import::RECORD, v1.as_bytes())],
    );
    let store = rig.store();
    let read = ready(store.read_file_record(&file()));
    assert!(
        matches!(read, Err(StoreError::Record(RecordError::EarlierLayout))),
        "{:?}",
        read.err()
    );
    let write = ready(store.commit_file_record(&file(), &file_record()));
    assert!(
        matches!(write, Err(StoreError::Record(RecordError::EarlierLayout))),
        "{:?}",
        write.err()
    );
    let edit = ready(store.save(&file(), &Default::default()));
    assert!(
        matches!(edit, Err(StoreError::Record(RecordError::EarlierLayout))),
        "{:?}",
        edit.err()
    );
    assert_eq!(rig.versions(FILE_OBJECT), ["v1"]);
}

#[test]
fn a_collection_can_be_saved_where_no_record_was() {
    let rig = Rig::memory();
    let collection = AggregateRecord::new(ID, TYPE_COLLECTION, "Harbour").unwrap();
    assert_eq!(commit(&rig, &collection).as_deref(), Some("v1"));
    assert_eq!(read(&rig).kind(), TYPE_COLLECTION);
}

#[test]
fn a_save_cannot_replace_another_kind_of_record() {
    let rig = Rig::memory();
    let text = file_record().to_markdown();
    rig.seed(OBJECT, &[(RECORD, text.as_bytes())]);
    let result = ready(rig.store().commit_aggregate_record_with(
        &aggregate(),
        &folder(),
        &CommitOptions::default(),
    ));
    assert!(
        matches!(
            result,
            Err(StoreError::Aggregate(AggregateError::UnsupportedSchema))
        ),
        "{:?}",
        result.err()
    );
    assert_eq!(rig.versions(OBJECT), ["v1"], "the file record stands");
    let stored = rig.snapshot(&format!("{}/", object_root(OBJECT)));
    let key = format!("{}/v1/content/{RECORD}", object_root(OBJECT));
    assert_eq!(stored.get(&key).map(Vec::as_slice), Some(text.as_bytes()));
}

#[test]
fn a_first_save_binds_the_records_identifier_to_its_object() {
    let rig = Rig::memory();
    let other = AggregateRecord::new(PARENT, TYPE_FOLDER, "Letters").unwrap();
    let result = ready(rig.store().commit_aggregate_record_with(
        &aggregate(),
        &other,
        &CommitOptions::default(),
    ));
    assert!(
        matches!(
            result,
            Err(StoreError::Aggregate(AggregateError::BoundToOtherObject))
        ),
        "{:?}",
        result.err()
    );
    assert!(!rig.storage_has_object(OBJECT), "nothing was published");
    assert_eq!(commit(&rig, &folder()).as_deref(), Some("v1"));
}

#[test]
fn a_stored_record_that_names_another_object_is_refused_on_read_and_never_extended() {
    let rig = Rig::memory();
    let other = AggregateRecord::new(PARENT, TYPE_FOLDER, "Letters").unwrap();
    rig.seed(OBJECT, &[(RECORD, other.to_markdown().as_bytes())]);
    let read = ready(rig.store().read_aggregate_record(&aggregate()));
    assert!(
        matches!(
            read,
            Err(StoreError::Aggregate(AggregateError::BoundToOtherObject))
        ),
        "{:?}",
        read.err()
    );
    let load = ready(rig.store().load(&aggregate()));
    assert!(
        matches!(
            load,
            Err(StoreError::Aggregate(AggregateError::BoundToOtherObject))
        ),
        "the statements-only read checks it too: {:?}",
        load.err()
    );
    for record in [&other, &folder()] {
        let write = ready(rig.store().commit_aggregate_record_with(
            &aggregate(),
            record,
            &CommitOptions::default(),
        ));
        assert!(
            matches!(
                write,
                Err(StoreError::Aggregate(AggregateError::BoundToOtherObject))
            ),
            "{:?}",
            write.err()
        );
    }
    assert_eq!(rig.versions(OBJECT), ["v1"]);
}

#[test]
fn a_concurrent_change_of_another_field_of_the_same_record_is_a_conflict() {
    let rig = Rig::memory();
    commit(&rig, &folder());
    let mut theirs = folder();
    theirs.set_title("Postcards").unwrap();
    let store = racing_store(&rig, RECORD, theirs.to_markdown().into_bytes());
    let mut ours = folder();
    ours.item_mut().set_hidden(true);
    let result =
        ready(store.commit_aggregate_record_with(&aggregate(), &ours, &CommitOptions::default()));
    assert!(
        matches!(result, Err(StoreError::Conflict { .. })),
        "per record, not per field: {:?}",
        result.err()
    );
    assert_eq!(read(&rig), theirs, "nothing is merged or overwritten");
    assert_eq!(rig.versions(OBJECT), ["v1", "v2"]);
}

#[test]
fn a_statements_only_read_reports_a_malformed_aggregate_record() {
    let rig = Rig::memory();
    let broken = folder()
        .to_markdown()
        .replace("order: null\n", "order: null\ncolour: \"red\"\n");
    rig.seed(OBJECT, &[(RECORD, broken.as_bytes())]);
    let load = ready(rig.store().load(&aggregate()));
    assert!(
        matches!(
            load,
            Err(StoreError::Aggregate(AggregateError::Malformed(_)))
        ),
        "not read as if it were a plain metadata.md: {:?}",
        load.err()
    );
    let plain = FileRef::new(
        "urn:uuid:11111111-1111-4111-8111-111111111111",
        "metadata.md",
    )
    .unwrap();
    rig.seed(
        plain.object_id(),
        &[("metadata.md", b"---\ndcterms:\n  title: Harbour\n---\n")],
    );
    let record = ready(rig.store().load(&plain)).expect("a plain metadata.md still loads");
    assert_eq!(record.get("dcterms:title").unwrap().value, "Harbour");
    import_file(&rig);
    let statements = ready(rig.store().load(&file())).expect("a file record still loads");
    assert!(statements.get("dcterms:title").is_none());
}

#[test]
fn an_aggregate_record_whose_front_matter_is_not_closed_is_reported_not_read_as_empty() {
    let rig = Rig::memory();
    let text = folder().to_markdown();
    let open = text.strip_suffix("---\n").expect("the closing line");
    assert!(open.contains("schema: filesquid.aggregate.v1\n"));
    assert_eq!(
        AggregateRecord::from_markdown(open),
        Err(AggregateError::Malformed(
            "the front matter of an aggregate record is not closed"
        ))
    );
    rig.seed(OBJECT, &[(RECORD, open.as_bytes())]);
    let load = ready(rig.store().load(&aggregate()));
    assert!(
        matches!(
            load,
            Err(StoreError::Aggregate(AggregateError::Malformed(_)))
        ),
        "not an empty record: {:?}",
        load.map(|record| record.statements.len())
    );
    let save = ready(rig.store().save(&aggregate(), &Default::default()));
    assert!(save.is_err(), "and never written over");
    assert_eq!(rig.versions(OBJECT), ["v1"]);
    assert_eq!(
        AggregateRecord::from_markdown("---\ndcterms:\n  title: x\n"),
        Err(AggregateError::UnsupportedSchema),
        "an unclosed text of no schema is still not an aggregate record"
    );
}

#[test]
fn an_aggregate_record_with_carriage_returns_or_a_byte_order_mark_is_not_read_as_plain() {
    let text = folder().to_markdown();
    let crlf = text.replace('\n', "\r\n");
    let bom = format!("\u{feff}{text}");
    for (name, broken) in [("CRLF", &crlf), ("BOM", &bom)] {
        let parsed = AggregateRecord::from_markdown(broken);
        assert!(
            matches!(parsed, Err(AggregateError::Malformed(_))),
            "{name}: {parsed:?}"
        );
        let rig = Rig::memory();
        rig.seed(OBJECT, &[(RECORD, broken.as_bytes())]);
        let load = ready(rig.store().load(&aggregate()));
        assert!(
            matches!(
                load,
                Err(StoreError::Aggregate(AggregateError::Malformed(_)))
            ),
            "{name}: read as a plain record with {:?} statements",
            load.map(|record| record.statements.len())
        );
        let save = ready(rig.store().save(&aggregate(), &Default::default()));
        assert!(save.is_err(), "{name}: never written over");
        assert_eq!(rig.versions(OBJECT), ["v1"], "{name}");
    }
}

#[test]
fn a_text_that_does_not_name_the_aggregate_schema_in_its_front_matter_is_not_an_aggregate_record() {
    let plain = "---\ndcterms:\n  title: Harbour\n---\n";
    let in_body = format!("{plain}\nschema: filesquid.aggregate.v1\n");
    for text in [
        "",
        "no front matter",
        plain,
        &plain.replace('\n', "\r\n"),
        &format!("\u{feff}{plain}"),
        &in_body,
        &file_record().to_markdown(),
        &file_record().to_markdown().replace('\n', "\r\n"),
    ] {
        assert_eq!(
            AggregateRecord::from_markdown(text),
            Err(AggregateError::UnsupportedSchema),
            "{text:?}"
        );
    }
    let rig = Rig::memory();
    let reference = FileRef::new(OBJECT, "metadata.md").unwrap();
    rig.seed(OBJECT, &[("metadata.md", in_body.as_bytes())]);
    let record = ready(rig.store().load(&reference)).expect("a plain metadata.md");
    assert_eq!(record.get("dcterms:title").unwrap().value, "Harbour");
}

#[test]
fn only_a_line_that_is_exactly_three_hyphens_ends_the_search_for_the_schema_line() {
    let plain = "---\ndcterms:\n  title: Harbour\n---\n";
    let in_body = format!("{plain}\nschema: filesquid.aggregate.v1\n");
    assert_eq!(
        AggregateRecord::from_markdown(&in_body),
        Err(AggregateError::UnsupportedSchema),
        "after a closing line that is exactly `---` the line is in the body"
    );
    let near_close = in_body.replace("\n---\n", "\n--- \n");
    let crlf = in_body.replace('\n', "\r\n");
    for (name, text) in [("`--- `", &near_close), ("CRLF", &crlf)] {
        let parsed = AggregateRecord::from_markdown(text);
        assert!(
            matches!(parsed, Err(AggregateError::Malformed(_))),
            "{name}: no line closes the front matter, so the schema line is in it: {parsed:?}"
        );
    }
}

/// The three faults of a file record the owner named on 2026-12-12 ("treat
/// those file records as malformed").
fn broken_file_records() -> Vec<(&'static str, String)> {
    let text = file_record().to_markdown();
    vec![
        ("an unclosed front matter", unclosed(&text)),
        ("CRLF line endings", text.replace('\n', "\r\n")),
        ("a byte order mark", format!("\u{feff}{text}")),
    ]
}

#[test]
fn a_broken_file_record_is_reported_as_malformed_and_never_written_over() {
    for (name, broken) in broken_file_records() {
        let rig = Rig::memory();
        rig.seed(
            FILE_OBJECT,
            &[
                (import::STORED, b"pixels".as_slice()),
                (import::RECORD, broken.as_bytes()),
            ],
        );
        let store = rig.store();
        let read = ready(store.read_file_record(&file()));
        assert!(
            matches!(read, Err(StoreError::Record(RecordError::Malformed(_)))),
            "{name}: {:?}",
            read.err()
        );
        let write = ready(store.commit_file_record_with(
            &file(),
            &file_record(),
            &CommitOptions::default(),
        ));
        assert!(
            matches!(write, Err(StoreError::Record(RecordError::Malformed(_)))),
            "{name}: {:?}",
            write.err()
        );
        let save = ready(store.save(&file(), &Default::default()));
        assert!(
            matches!(save, Err(StoreError::Record(RecordError::Malformed(_)))),
            "{name}: {:?}",
            save.err()
        );
        assert_eq!(rig.versions(FILE_OBJECT), ["v1"], "{name}");
    }
}

#[test]
fn a_broken_file_record_at_the_default_path_is_not_replaced_by_plain_statements() {
    for (name, broken) in broken_file_records() {
        let rig = Rig::memory();
        let plain = FileRef::new(FILE_OBJECT, "metadata.md").unwrap();
        rig.seed(FILE_OBJECT, &[("metadata.md", broken.as_bytes())]);
        let save = ready(rig.store().save(&plain, &Default::default()));
        assert!(
            matches!(save, Err(StoreError::Record(RecordError::Malformed(_)))),
            "{name}: {:?}",
            save.err()
        );
        assert_eq!(rig.versions(FILE_OBJECT), ["v1"], "{name}");
    }
}

/// The shapes of a record that is almost an aggregate record (owner
/// decision 2026-12-12: each is refused as malformed).
fn near_misses() -> Vec<(&'static str, String)> {
    let text = folder().to_markdown();
    let schema = "schema: filesquid.aggregate.v1\n";
    assert!(text.contains(schema));
    let mixed = text.replacen('\n', "\u{0}", 1).replace('\n', "\r\n");
    vec![
        (
            "white space after the schema line",
            text.replace(schema, "schema: filesquid.aggregate.v1 \n"),
        ),
        ("a blank line before the opening line", format!("\n{text}")),
        ("a space before the opening line", format!(" {text}")),
        (
            "carriage returns after the opening line",
            mixed.replace('\u{0}', "\n"),
        ),
        (
            "a carriage return on one header line",
            text.replace("hidden: false\n", "hidden: false\r\n"),
        ),
        (
            "the schema identifier in another letter case",
            text.replace(schema, "schema: Filesquid.Aggregate.V1\n"),
        ),
        (
            "the schema key in another letter case",
            text.replace(schema, "Schema: filesquid.aggregate.v1\n"),
        ),
        (
            "a line of four hyphens between two lines before the schema line",
            text.replacen("---\n", "---\nexif:\n----\n", 1),
        ),
        (
            "a line that only starts with three hyphens",
            text.replacen("---\n", "---\nexif:\n---notes\n", 1),
        ),
        (
            "white space and then a byte order mark",
            format!(" \u{feff}{text}"),
        ),
        (
            "a byte order mark and then white space",
            format!("\u{feff}\n{text}"),
        ),
        (
            "a closing line with trailing white space",
            text.replace("\n---\n", "\n--- \n"),
        ),
        (
            "no closing line, and three hyphens and a space before the schema line",
            unclosed(&text.replacen("---\n", "---\nexif:\n--- \n", 1)),
        ),
        (
            "no closing line, and three hyphens and a carriage return before the schema line",
            unclosed(&text.replacen("---\n", "---\nexif:\n---\r\n", 1)),
        ),
        (
            "CRLF line endings, and three hyphens and a space before the schema line",
            text.replacen("---\n", "---\nexif:\n--- \n", 1)
                .replace('\n', "\r\n"),
        ),
    ]
}

/// `text` without the line that closes its front matter.
fn unclosed(text: &str) -> String {
    let open = text.strip_suffix("---\n").expect("the closing line");
    open.to_string()
}

#[test]
fn a_near_miss_of_an_aggregate_record_is_malformed_and_never_read_as_another_record() {
    for (name, broken) in near_misses() {
        let parsed = AggregateRecord::from_markdown(&broken);
        assert!(
            matches!(parsed, Err(AggregateError::Malformed(_))),
            "{name}: {parsed:?}"
        );
        let rig = Rig::memory();
        rig.seed(OBJECT, &[(RECORD, broken.as_bytes())]);
        let store = rig.store();
        let read = ready(store.read_aggregate_record(&aggregate()));
        assert!(
            matches!(
                read,
                Err(StoreError::Aggregate(AggregateError::Malformed(_)))
            ),
            "{name}: {:?}",
            read.err()
        );
        let load = ready(store.load(&aggregate()));
        assert!(
            matches!(
                load,
                Err(StoreError::Aggregate(AggregateError::Malformed(_)))
            ),
            "{name}: read as a plain record with {:?} statements",
            load.map(|record| record.statements.len())
        );
        let write = ready(store.commit_aggregate_record_with(
            &aggregate(),
            &folder(),
            &CommitOptions::default(),
        ));
        assert!(
            matches!(
                write,
                Err(StoreError::Aggregate(AggregateError::Malformed(_)))
            ),
            "{name}: {:?}",
            write.err()
        );
        let save = ready(store.save(&aggregate(), &Default::default()));
        assert!(save.is_err(), "{name}: never written over");
        assert_eq!(rig.versions(OBJECT), ["v1"], "{name}");
    }
}
