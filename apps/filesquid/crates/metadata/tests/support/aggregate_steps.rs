//! Steps of the MD-S-015 scenarios (MD-0.11; ADR 042): the file record's
//! item state under `filesquid.original.v2`, the aggregate record, the
//! listing order of siblings, rebase and conflict in the `ocfl` store, and
//! the `OriginalName` scrub of an aggregate's title.

use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};

use cucumber::{given, then, when};
use filesquid_metadata::aggregate::{
    AggregateError, AggregateRecord, Creation, MAX_MEMBERS, MAX_TITLE_BYTES, TYPE_FOLDER,
    TYPE_LIBRARY, TYPE_VIRTUAL_COLLECTION,
};
use filesquid_metadata::file_record::{FileRecord, RecordError};
use filesquid_metadata::file_ref::FileRef;
use filesquid_metadata::import::scrub::IdentityClass;
use filesquid_metadata::import::NameForm;
use filesquid_metadata::item::{compare_siblings, order_key_between, ItemError, Sibling};
use filesquid_metadata::raw::Raw;
use filesquid_metadata::store::ocfl::{CommitOptions, OcflStore};
use filesquid_metadata::store::{MetadataStore, StoreError};
use filesquid_ocfl::storage::MemoryBackend;
use filesquid_ocfl::validate::validate_object;
use filesquid_ocfl::write::{Clock, SystemClock};

use super::import_rig::{entry, OBJECT as FILE_OBJECT, RECORD as FILE_RECORD, STORED};
use super::rig::{object_root, ready, Leases, Rig};
use super::MetadataWorld;

/// The aggregate of the scenarios.
const ID: &str = "0f3e9a52-aaaa-4bbb-8ccc-0123456789ab";

/// Its OCFL object.
const OBJECT: &str = "urn:uuid:0f3e9a52-aaaa-4bbb-8ccc-0123456789ab";

/// Its record's logical path.
const RECORD: &str = "metadata/0f3e9a52-aaaa-4bbb-8ccc-0123456789ab.metadata.md";

/// A parent aggregate.
const PARENT: &str = "7b0c2f8e-1111-4222-8333-444455556666";

/// The three members a virtual collection lists, in this order.
const MEMBERS: [&str; 3] = [
    "00000000-0000-4000-8000-000000000003",
    "00000000-0000-4000-8000-000000000001",
    "00000000-0000-4000-8000-000000000002",
];

/// What the MD-S-015 scenarios keep between steps.
#[derive(Default)]
pub struct Scene {
    /// The storage root, leases and staging of the scenario.
    rig: Option<Rig<MemoryBackend>>,
    /// The versions each change of the file record published.
    versions: Vec<String>,
    /// The refusals of the earlier-layout scenario: read, then write.
    layout_refusals: Vec<String>,
    /// The refusal of the malformed-record scenario.
    refusal: Option<String>,
    /// Identifiers of the sorted siblings.
    sorted: Vec<String>,
    /// The version the rebased edit published.
    rebased: Option<String>,
    /// Whether the concurrent retitle was reported as a conflict.
    conflict: bool,
    /// The outgoing copy.
    outgoing: Option<AggregateRecord>,
}

impl fmt::Debug for Scene {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Scene")
            .field("versions", &self.versions)
            .field("refusal", &self.refusal)
            .finish_non_exhaustive()
    }
}

/// The scenario's rig, created on first use.
fn rig(world: &mut MetadataWorld) -> &Rig<MemoryBackend> {
    world.aggregates.rig.get_or_insert_with(Rig::memory)
}

/// The reference to the aggregate's record.
fn aggregate() -> FileRef {
    FileRef::new(OBJECT, RECORD)
        .expect("reference")
        .with_record_path(RECORD)
        .expect("record path")
}

/// The reference to the imported file and its record.
fn file() -> FileRef {
    FileRef::new(FILE_OBJECT, STORED)
        .expect("reference")
        .with_record_path(FILE_RECORD)
        .expect("record path")
}

/// The standard file record.
fn file_record() -> FileRecord {
    FileRecord::new(
        Raw::from_bytes(b"Holiday 2023.JPG"),
        NameForm::Nfc,
        Some("JPG".to_string()),
        None,
        Some("image/jpeg".to_string()),
        entry(),
    )
    .expect("file record")
}

/// The folder "Letters".
fn folder() -> AggregateRecord {
    AggregateRecord::new(ID, TYPE_FOLDER, "Letters").expect("folder")
}

/// A record of `kind` titled `title`; a library gets a creation record.
fn of_type(kind: &str, title: &str) -> Result<AggregateRecord, AggregateError> {
    if kind != TYPE_LIBRARY {
        return AggregateRecord::new(ID, kind, title);
    }
    let creation = Creation {
        created_at: "2026-12-11T09:00:00Z".to_string(),
        filesquid_version: "0.1.0".to_string(),
        filesquid_build: "abc1234".to_string(),
        distribution: "filesquid".to_string(),
    };
    AggregateRecord::library(ID, title, creation)
}

/// Commit `record` as the aggregate's record; the new version's name.
fn commit(
    rig: &Rig<MemoryBackend>,
    record: &AggregateRecord,
) -> Result<Option<String>, StoreError> {
    let store = rig.store();
    let options = CommitOptions::default();
    let receipt = ready(store.commit_aggregate_record_with(&aggregate(), record, &options))?;
    Ok(receipt.map(|receipt| receipt.version.to_string()))
}

/// The aggregate record at the head.
fn head(rig: &Rig<MemoryBackend>) -> AggregateRecord {
    ready(rig.store().read_aggregate_record(&aggregate()))
        .expect("read")
        .expect("a record")
}

#[given("an imported file whose record I can change")]
fn imported_file(world: &mut MetadataWorld) {
    let rig = rig(world);
    let store = rig.store();
    let model = store.change_model(FILE_OBJECT).expect("model");
    ready(model.reset()).expect("reset");
    ready(model.stage_bytes(STORED, b"pixels")).expect("stage");
    ready(store.commit_import_with(&file(), &file_record(), &CommitOptions::default()))
        .expect("import")
        .expect("a version");
}

#[when("I move the file under a parent, hide it, delete it and place it")]
fn change_file_state(world: &mut MetadataWorld) {
    let rig = rig(world);
    let store = rig.store();
    let mut record = ready(store.read_file_record(&file()))
        .expect("read")
        .expect("record");
    let mut versions = Vec::new();
    let mut save = |record: &FileRecord| {
        let version = ready(store.commit_file_record(&file(), record)).expect("commit");
        versions.push(version.expect("a version").to_string());
    };
    record
        .item_mut()
        .set_parent_id(Some(PARENT))
        .expect("parent");
    save(&record);
    record.item_mut().set_hidden(true);
    save(&record);
    record
        .item_mut()
        .set_deleted("2026-12-11T10:00:00Z", "2027-01-10T10:00:00Z")
        .expect("deleted");
    save(&record);
    record.item_mut().set_order_key(Some("V")).expect("order");
    save(&record);
    world.aggregates.versions = versions;
}

#[then("each of those changes should be one new OCFL version of the file's object")]
fn one_version_per_change(world: &mut MetadataWorld) {
    assert_eq!(world.aggregates.versions, ["v2", "v3", "v4", "v5"]);
    let versions = rig(world).versions(FILE_OBJECT);
    assert_eq!(versions.len(), 5);
}

#[then("the file record should open with the schema identifier filesquid.original.v2")]
fn opens_with_v2(world: &mut MetadataWorld) {
    let record = ready(rig(world).store().read_file_record(&file()))
        .expect("read")
        .expect("record");
    let text = record.to_markdown();
    assert_eq!(text.lines().nth(1), Some("schema: filesquid.original.v2"));
    assert!(record.item().hidden());
    assert_eq!(record.item().order_key(), Some("V"));
    assert!(record.item().deleted().is_some());
}

#[then("the parent link should read as dcterms:isPartOf")]
fn parent_reads_as_statement(world: &mut MetadataWorld) {
    let statements = ready(rig(world).store().load(&file())).expect("load");
    let statement = statements.get("dcterms:isPartOf").expect("isPartOf");
    assert_eq!(statement.value, format!("urn:uuid:{PARENT}"));
}

#[given("a file object whose record is a filesquid.original.v1 record")]
fn earlier_layout_object(world: &mut MetadataWorld) {
    let v1 = file_record()
        .to_markdown()
        .replace("filesquid.original.v2", "filesquid.original.v1");
    rig(world).seed(
        FILE_OBJECT,
        &[(STORED, b"pixels"), (FILE_RECORD, v1.as_bytes())],
    );
}

#[when("I read its record and then save a record over it")]
fn read_then_save_earlier_layout(world: &mut MetadataWorld) {
    let rig = rig(world);
    let store = rig.store();
    let read = ready(store.read_file_record(&file())).map(|_| ());
    let write = ready(store.commit_file_record(&file(), &file_record())).map(|_| ());
    let refusals = [read, write].map(|outcome| match outcome {
        Err(StoreError::Record(RecordError::EarlierLayout)) => "earlier layout".to_string(),
        other => format!("{other:?}"),
    });
    world.aggregates.layout_refusals = refusals.to_vec();
}

#[then("both should be refused as an unsupported earlier layout")]
fn refused_as_earlier_layout(world: &mut MetadataWorld) {
    assert_eq!(
        world.aggregates.layout_refusals,
        ["earlier layout", "earlier layout"]
    );
}

#[then("the file object should still have one version")]
fn still_one_version(world: &mut MetadataWorld) {
    assert_eq!(rig(world).versions(FILE_OBJECT), ["v1"]);
}

#[when(expr = "I commit an aggregate of type {word} titled {word}")]
fn commit_of_type(world: &mut MetadataWorld, kind: String, title: String) {
    let record = of_type(&kind, &title).expect("record");
    let version = commit(rig(world), &record).expect("commit");
    assert_eq!(version.as_deref(), Some("v1"));
}

#[then("the aggregate object should hold only its record and pass the OCFL validator")]
fn only_the_record(world: &mut MetadataWorld) {
    let rig = rig(world);
    let root = object_root(OBJECT);
    let content: Vec<String> = rig
        .snapshot(&format!("{root}/"))
        .into_keys()
        .filter(|key| key.contains("/content/"))
        .collect();
    assert_eq!(content, [format!("{root}/v1/content/{RECORD}")]);
    let report = ready(validate_object(&rig.storage, &root)).expect("validate");
    assert!(report.is_valid(), "{:?}", report.errors());
}

#[then(expr = "the aggregate record should read back with type {word} and the title {word}")]
fn reads_back(world: &mut MetadataWorld, kind: String, title: String) {
    let record = head(rig(world));
    assert_eq!(record.kind(), kind);
    assert_eq!(record.title(), title);
    assert_eq!(record.identifier(), ID);
    assert_eq!(record.creation().is_some(), kind == TYPE_LIBRARY);
}

/// The record text or constructor result of one fault of the outline.
fn faulty(fault: &str) -> Result<AggregateRecord, AggregateError> {
    let folder_text = || {
        let mut record = folder();
        record
            .item_mut()
            .set_parent_id(Some(PARENT))
            .expect("parent");
        record
            .item_mut()
            .set_deleted("2026-12-11T10:00:00Z", "2027-01-10T10:00:00Z")
            .expect("deleted");
        record.to_markdown()
    };
    let member = |n: usize| format!("00000000-0000-4000-8000-{n:012x}");
    let mut list = of_type(TYPE_VIRTUAL_COLLECTION, "Favourites")?;
    let mut library = of_type(TYPE_LIBRARY, "Library")?;
    match fault {
        "a type name with an uppercase letter" => AggregateRecord::new(ID, "Series", "Letters"),
        "a type name of 65 bytes" => AggregateRecord::new(ID, &"a".repeat(65), "Letters"),
        "a blank title" => AggregateRecord::new(ID, TYPE_FOLDER, "   "),
        "a title of 1,025 bytes" => {
            AggregateRecord::new(ID, TYPE_FOLDER, &"t".repeat(MAX_TITLE_BYTES + 1))
        }
        "a deleted time without a purge time" => AggregateRecord::from_markdown(
            &folder_text().replace("purge_after: \"2027-01-10T10:00:00Z\"", "purge_after: null"),
        ),
        "a parent link that disagrees with dcterms:isPartOf" => {
            AggregateRecord::from_markdown(&folder_text().replace(
                &format!("urn:uuid:{PARENT}"),
                "urn:uuid:99999999-9999-4999-8999-999999999999",
            ))
        }
        "a duplicate member" => list
            .set_members(vec![member(1), member(1)])
            .map(|()| list.clone()),
        "100,001 members" => list
            .set_members((0..=MAX_MEMBERS).map(member).collect())
            .map(|()| list.clone()),
        "a retention period of 3,651 days" => library
            .set_retention_days(Some(3651))
            .map(|()| library.clone()),
        "an order key with a space" => {
            AggregateRecord::from_markdown(&folder_text().replace("order: null", "order: \"a b\""))
        }
        other => layout_fault(other),
    }
}

/// The faults of an identifier that is not canonical and of a line that
/// belongs to another type (ADR 021; MD-S-015).
fn layout_fault(fault: &str) -> Result<AggregateRecord, AggregateError> {
    let text = folder().to_markdown();
    let mut list = of_type(TYPE_VIRTUAL_COLLECTION, "Favourites")?;
    match fault {
        "an identifier in uppercase" => {
            AggregateRecord::new(&ID.to_uppercase(), TYPE_FOLDER, "Letters")
        }
        "a member in uppercase" => list
            .push_member(&PARENT.to_uppercase())
            .map(|()| list.clone()),
        "a folder with a retention line" => AggregateRecord::from_markdown(
            &text.replace("order: null\n", "order: null\nretention_days: null\n"),
        ),
        "a folder with a member list" => {
            AggregateRecord::from_markdown(&text.replacen("\n---\n", "\nmembers:\n---\n", 1))
        }
        "a virtual collection without its member list" => {
            AggregateRecord::from_markdown(&list.to_markdown().replace("\nmembers:\n", "\n"))
        }
        "a purge time before the deletion time" => {
            let mut record = folder();
            let deleted = record
                .item_mut()
                .set_deleted("2026-12-11T10:00:00Z", "2026-12-10T10:00:00Z");
            deleted.map(|()| record).map_err(AggregateError::Item)
        }
        "a header field the format does not have" => AggregateRecord::from_markdown(
            &text.replace("order: null\n", "order: null\ncolour: \"red\"\n"),
        ),
        "no closing line and a near miss of one before the schema line" => {
            let near = text.replacen("---\n", "---\nexif:\n--- \n", 1);
            let open = near.strip_suffix("---\n").expect("the closing line");
            AggregateRecord::from_markdown(open)
        }
        other => panic!("unknown fault: {other}"),
    }
}

#[when(expr = "I make an aggregate record with {}")]
fn make_faulty(world: &mut MetadataWorld, fault: String) {
    let refusal = match faulty(&fault) {
        Ok(_) => "accepted",
        Err(AggregateError::InvalidType) => "invalid type",
        Err(AggregateError::InvalidTitle) => "invalid title",
        Err(AggregateError::Item(ItemError::DeletedStateIncomplete)) => "incomplete deleted state",
        Err(AggregateError::Item(ItemError::ParentLinkDisagrees)) => "parent link disagrees",
        Err(AggregateError::Item(ItemError::InvalidOrderKey)) => "invalid order key",
        Err(AggregateError::DuplicateMember) => "duplicate member",
        Err(AggregateError::TooManyMembers) => "too many members",
        Err(AggregateError::RetentionOutOfRange) => "retention out of range",
        Err(AggregateError::InvalidIdentifier) => "invalid identifier",
        Err(AggregateError::InvalidMember) => "invalid member",
        Err(AggregateError::RetentionNotAllowed) => "retention not allowed",
        Err(AggregateError::MembersNotAllowed) => "members not allowed",
        Err(AggregateError::MissingField(_)) => "missing field",
        Err(AggregateError::Item(ItemError::PurgeBeforeDeletion)) => "purge before deletion",
        Err(AggregateError::Malformed(_)) => "malformed",
        Err(_) => "another refusal",
    };
    world.aggregates.refusal = Some(refusal.to_string());
}

#[then(expr = "the aggregate record should be refused as {}")]
fn refused_as(world: &mut MetadataWorld, refusal: String) {
    assert_eq!(world.aggregates.refusal.as_deref(), Some(refusal.as_str()));
}

#[when("I read a file record with a header field the format does not have")]
fn read_file_record_with_unknown_field(world: &mut MetadataWorld) {
    let text = file_record()
        .to_markdown()
        .replace("order: null\n", "order: null\ncolour: \"red\"\n");
    let refusal = match FileRecord::from_markdown(&text) {
        Err(RecordError::Malformed(_)) => "malformed",
        Err(_) => "another refusal",
        Ok(_) => "accepted",
    };
    world.aggregates.refusal = Some(refusal.to_string());
}

/// `text` with the fault the scenario names: one of the three the owner
/// decided on 2026-12-12 for the file record.
fn with_fault(text: &str, fault: &str) -> String {
    match fault {
        "a front matter that is never closed" => {
            let open = text.strip_suffix("---\n").expect("the closing line");
            open.to_string()
        }
        "CRLF line endings" => text.replace('\n', "\r\n"),
        "a byte order mark" => format!("\u{feff}{text}"),
        other => panic!("no such fault: {other}"),
    }
}

/// How the file record reader refuses `text`, in the words of the feature.
fn file_record_refusal(text: &str) -> &'static str {
    match FileRecord::from_markdown(text) {
        Err(RecordError::Malformed(_)) => "malformed",
        Err(RecordError::UnsupportedSchema) => "an unsupported schema",
        Err(_) => "another refusal",
        Ok(_) => "accepted",
    }
}

#[when(expr = "I read a file record written with {}")]
fn read_broken_file_record(world: &mut MetadataWorld, fault: String) {
    let text = with_fault(&file_record().to_markdown(), &fault);
    world.aggregates.refusal = Some(file_record_refusal(&text).to_string());
}

#[when(expr = "I read {} with {} as a file record")]
fn read_other_text_as_file_record(world: &mut MetadataWorld, text: String, fault: String) {
    let text = match text.as_str() {
        "a plain metadata.md" => "---\ndcterms:\n  title: Harbour\n---\n".to_string(),
        "an aggregate record" => folder().to_markdown(),
        other => panic!("no such text: {other}"),
    };
    let broken = with_fault(&text, &fault);
    world.aggregates.refusal = Some(file_record_refusal(&broken).to_string());
}

#[then(expr = "the file record should be refused as {}")]
fn file_record_refused_as(world: &mut MetadataWorld, refusal: String) {
    assert_eq!(world.aggregates.refusal.as_deref(), Some(refusal.as_str()));
}

#[when("I commit an aggregate record whose identifier names another object")]
fn commit_under_another_object(world: &mut MetadataWorld) {
    let other = AggregateRecord::new(PARENT, TYPE_FOLDER, "Letters").expect("record");
    let result = commit(rig(world), &other);
    let bound = matches!(
        result,
        Err(StoreError::Aggregate(AggregateError::BoundToOtherObject))
    );
    assert!(bound, "{:?}", result.err());
    world.aggregates.refusal = Some("bound to another object".to_string());
}

#[then(expr = "the save should be refused as {}")]
fn save_refused_as(world: &mut MetadataWorld, refusal: String) {
    assert_eq!(world.aggregates.refusal.as_deref(), Some(refusal.as_str()));
}

#[then("the aggregate object should not exist")]
fn no_aggregate_object(world: &mut MetadataWorld) {
    assert!(!rig(world).storage_has_object(OBJECT));
}

#[when("I commit a virtual collection that lists three members")]
fn commit_members(world: &mut MetadataWorld) {
    let mut list = of_type(TYPE_VIRTUAL_COLLECTION, "Favourites").expect("record");
    for member in MEMBERS {
        list.push_member(member).expect("member");
    }
    commit(rig(world), &list).expect("commit");
}

#[then("the aggregate record should read back with the three members in that order")]
fn members_in_order(world: &mut MetadataWorld) {
    assert_eq!(head(rig(world)).members(), MEMBERS);
}

#[then("the unchanged aggregate record should round-trip byte for byte")]
fn round_trips(world: &mut MetadataWorld) {
    let rig = rig(world);
    let record = head(rig);
    let text = record.to_markdown();
    let back = AggregateRecord::from_markdown(&text).expect("parse");
    assert_eq!(back.to_markdown(), text);
    assert_eq!(
        commit(rig, &back).expect("commit"),
        None,
        "nothing to publish"
    );
}

/// The siblings of the listing scenario: (order key, name, identifier).
const SIBLINGS: [(Option<&str>, &str, &str); 5] = [
    (None, "b", "1"),
    (Some("M"), "x", "5"),
    (None, "a", "9"),
    (Some("C"), "y", "4"),
    (Some("C"), "c", "3"),
];

#[given("siblings with different, equal and absent order keys")]
fn siblings_given(world: &mut MetadataWorld) {
    world.aggregates.sorted.clear();
}

#[when("I sort the siblings in listing order")]
fn sort_siblings(world: &mut MetadataWorld) {
    let mut items: Vec<Sibling<'_>> = SIBLINGS
        .iter()
        .map(|(order_key, name, identifier)| Sibling {
            order_key: *order_key,
            name: name.as_bytes(),
            identifier,
        })
        .collect();
    items.sort_by(compare_siblings);
    world.aggregates.sorted = items.iter().map(|s| s.identifier.to_string()).collect();
}

#[then("placed siblings should come first by key and the rest by name then identifier")]
fn sorted_as_listed(world: &mut MetadataWorld) {
    assert_eq!(world.aggregates.sorted, ["3", "4", "5", "9", "1"]);
}

#[then("a key chosen between two neighbours should sort between them")]
fn key_between(_world: &mut MetadataWorld) {
    let key = order_key_between(Some("C"), Some("M")).expect("a key");
    assert!("C".as_bytes() < key.as_bytes() && key.as_bytes() < "M".as_bytes());
    let tight = order_key_between(Some("C"), Some("D")).expect("a longer key");
    assert!("C".as_bytes() < tight.as_bytes() && tight.as_bytes() < "D".as_bytes());
}

#[given("a committed folder aggregate")]
fn committed_folder(world: &mut MetadataWorld) {
    let version = commit(rig(world), &folder()).expect("commit");
    assert_eq!(version.as_deref(), Some("v1"));
}

/// A clock that, the first time the store asks it for the time, has another
/// writer commit `path` with `bytes` to the aggregate's object.
struct OtherWriter<'r> {
    rig: &'r Rig<MemoryBackend>,
    path: &'static str,
    bytes: Vec<u8>,
    fired: AtomicBool,
}

impl Clock for OtherWriter<'_> {
    fn now_millis(&self) -> Option<u64> {
        if !self.fired.swap(true, AtomicOrdering::SeqCst) {
            self.rig.seed(OBJECT, &[(self.path, &self.bytes)]);
        }
        SystemClock.now_millis()
    }
}

/// The store type of the racing steps.
type RacingStore<'r> =
    OcflStore<'r, MemoryBackend, Leases, MemoryBackend, OtherWriter<'r>, fn(&str) -> String>;

/// Commit `record` while another writer commits `path` with `bytes`.
fn commit_racing(
    rig: &Rig<MemoryBackend>,
    record: &AggregateRecord,
    path: &'static str,
    bytes: Vec<u8>,
) -> Result<Option<String>, StoreError> {
    let store: RacingStore<'_> = OcflStore {
        clock: OtherWriter {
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
    };
    let options = CommitOptions::default();
    let receipt = ready(store.commit_aggregate_record_with(&aggregate(), record, &options))?;
    Ok(receipt.map(|receipt| receipt.version.to_string()))
}

#[when("another writer commits an unrelated file while I hide the folder")]
fn hide_while_head_moves(world: &mut MetadataWorld) {
    let mut hidden = folder();
    hidden.item_mut().set_hidden(true);
    let other = b"{}".to_vec();
    let version = commit_racing(rig(world), &hidden, "provenance/other.jsonld", other);
    world.aggregates.rebased = version.expect("the edit rebases");
}

#[then("my aggregate edit should be rebased onto the new head")]
fn edit_rebased(world: &mut MetadataWorld) {
    assert_eq!(world.aggregates.rebased.as_deref(), Some("v3"));
    assert!(head(rig(world)).item().hidden());
}

#[when("another writer retitles the folder while I retitle it")]
fn retitle_concurrently(world: &mut MetadataWorld) {
    let rig = rig(world);
    let mut theirs = head(rig);
    theirs.set_title("Postcards").expect("title");
    let mut ours = head(rig);
    ours.set_title("Telegrams").expect("title");
    let result = commit_racing(rig, &ours, RECORD, theirs.to_markdown().into_bytes());
    world.aggregates.conflict = matches!(result, Err(StoreError::Conflict { .. }));
}

#[then("my aggregate edit should be reported as a conflict and the other title should stand")]
fn conflict_reported(world: &mut MetadataWorld) {
    assert!(world.aggregates.conflict);
    assert_eq!(head(rig(world)).title(), "Postcards");
}

#[when("I make the folder's outgoing copy with every identity class scrubbed")]
fn make_outgoing(world: &mut MetadataWorld) {
    let copy = head(rig(world)).scrubbed(&IdentityClass::ALL);
    world.aggregates.outgoing = Some(copy);
}

#[then("the outgoing copy should list the title as withheld by policy")]
fn title_withheld(world: &mut MetadataWorld) {
    let copy = world.aggregates.outgoing.as_ref().expect("copy");
    let text = copy.to_markdown();
    assert!(copy.title_withheld());
    assert!(!text.contains("Letters"), "{text}");
    assert!(text
        .lines()
        .any(|line| line == "title: {\"unavailable\":\"withheld_by_policy\"}"));
}

#[then("the store should refuse to save the outgoing aggregate copy")]
fn copy_refused(world: &mut MetadataWorld) {
    let copy = world.aggregates.outgoing.clone().expect("copy");
    let result = commit(rig(world), &copy);
    assert!(
        matches!(
            result,
            Err(StoreError::Aggregate(AggregateError::TitleWithheld))
        ),
        "{:?}",
        result.err()
    );
}
