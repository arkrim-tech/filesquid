//! The aggregate record `<aggregate-uuid>.metadata.md` and the item state of
//! the file record (MD-0.11; MD-S-015, ADR 042): the two schemas, their
//! fields and limits, the parent link as `dcterms:isPartOf`, the byte-exact
//! round trip, and the `OriginalName` scrub of an aggregate's title.

use filesquid_metadata::aggregate::{
    AggregateError, AggregateRecord, Creation, BUILT_IN_TYPES, MAX_MEMBERS, MAX_RETENTION_DAYS,
    MAX_TITLE_BYTES, MIN_RETENTION_DAYS, SCHEMA, TYPE_COLLECTION, TYPE_FOLDER, TYPE_LIBRARY,
    TYPE_VIRTUAL_COLLECTION,
};
use filesquid_metadata::file_record::{FileRecord, RecordError};
use filesquid_metadata::import::scrub::IdentityClass;
use filesquid_metadata::import::NameForm;
use filesquid_metadata::item::ItemError;
use filesquid_metadata::raw::Raw;
use filesquid_metadata::record::Statement;
use filesquid_metadata::MetadataNamespace;

#[path = "../support/import_rig.rs"]
mod import;

/// The aggregate of most tests.
const ID: &str = "0f3e9a52-aaaa-4bbb-8ccc-0123456789ab";

/// Its parent.
const PARENT: &str = "7b0c2f8e-1111-4222-8333-444455556666";

/// A library's creation record.
fn creation() -> Creation {
    Creation {
        created_at: "2026-12-11T09:00:00Z".to_string(),
        filesquid_version: "0.1.0".to_string(),
        filesquid_build: "abc1234".to_string(),
        distribution: "filesquid".to_string(),
    }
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

#[test]
fn a_file_record_is_written_as_filesquid_original_v2_with_its_item_state() {
    let mut record = file_record();
    record.item_mut().set_parent_id(Some(PARENT)).unwrap();
    record.item_mut().set_hidden(true);
    record
        .item_mut()
        .set_deleted("2026-12-11T10:00:00Z", "2027-01-10T10:00:00Z")
        .unwrap();
    record.item_mut().set_order_key(Some("V")).unwrap();
    let text = record.to_markdown();
    assert!(
        text.starts_with("---\nschema: filesquid.original.v2\n"),
        "{text}"
    );
    for line in [
        format!("parent_id: \"{PARENT}\""),
        "hidden: true".to_string(),
        "deleted_at: \"2026-12-11T10:00:00Z\"".to_string(),
        "purge_after: \"2027-01-10T10:00:00Z\"".to_string(),
        "order: \"V\"".to_string(),
        format!("  isPartOf: \"urn:uuid:{PARENT}\""),
    ] {
        assert!(text.lines().any(|l| l == line), "{line} in\n{text}");
    }
    let back = FileRecord::from_markdown(&text).unwrap();
    assert_eq!(back, record);
    assert_eq!(back.item().parent_id(), Some(PARENT));
    assert!(back.item().hidden());
    assert_eq!(back.to_markdown(), text, "byte for byte");
}

#[test]
fn a_file_record_without_a_parent_writes_an_empty_parent_and_no_is_part_of() {
    let text = file_record().to_markdown();
    assert!(text.lines().any(|l| l == "parent_id: \"\""), "{text}");
    assert!(text.lines().any(|l| l == "hidden: false"));
    assert!(text.lines().any(|l| l == "deleted_at: null"));
    assert!(text.lines().any(|l| l == "purge_after: null"));
    assert!(text.lines().any(|l| l == "order: null"));
    assert!(!text.contains("isPartOf"));
    assert_eq!(
        FileRecord::from_markdown(&text).unwrap().to_markdown(),
        text
    );
}

/// The three faults the owner named on 2026-12-12 ("treat those file
/// records as malformed"), applied to `text`: a front matter that is never
/// closed, carriage returns at every line end, and a byte order mark, alone
/// and next to white space.
fn faults_of(text: &str) -> Vec<(&'static str, String)> {
    let open = text.strip_suffix("---\n").expect("the closing line");
    vec![
        ("an unclosed front matter", open.to_string()),
        ("CRLF line endings", text.replace('\n', "\r\n")),
        ("a byte order mark", format!("\u{feff}{text}")),
        (
            "white space and a byte order mark",
            format!(" \u{feff}{text}"),
        ),
        (
            "a byte order mark and white space",
            format!("\u{feff}\n{text}"),
        ),
        (
            "an unclosed front matter with CRLF line endings",
            open.replace('\n', "\r\n"),
        ),
    ]
}

#[test]
fn a_file_record_that_is_unclosed_or_has_crlf_or_a_byte_order_mark_is_malformed() {
    let text = file_record().to_markdown();
    assert!(text.contains("schema: filesquid.original.v2\n"));
    for (name, broken) in faults_of(&text) {
        let parsed = FileRecord::from_markdown(&broken);
        assert!(
            matches!(parsed, Err(RecordError::Malformed(_))),
            "{name}: {parsed:?}"
        );
    }
}

#[test]
fn a_broken_text_that_names_no_file_record_schema_is_still_not_a_file_record() {
    let plain = "---\ndcterms:\n  title: Harbour\n---\n";
    let other = file_record()
        .to_markdown()
        .replace("filesquid.original.v2", "filesquid.original.v9");
    let aggregate = AggregateRecord::new(ID, TYPE_FOLDER, "Letters")
        .unwrap()
        .to_markdown();
    for text in [plain, &other, &aggregate] {
        for (name, broken) in faults_of(text) {
            assert_eq!(
                FileRecord::from_markdown(&broken),
                Err(RecordError::UnsupportedSchema),
                "{name}: {broken:?}"
            );
        }
    }
    let in_body = format!("\u{feff}{plain}\nschema: filesquid.original.v2\n");
    assert_eq!(
        FileRecord::from_markdown(&in_body),
        Err(RecordError::UnsupportedSchema),
        "a schema line in the body does not make a file record"
    );
}

#[test]
fn a_broken_record_of_the_earlier_layout_is_still_reported_as_the_earlier_layout() {
    let v1 = file_record()
        .to_markdown()
        .replace("filesquid.original.v2", "filesquid.original.v1");
    for (name, broken) in faults_of(&v1) {
        assert_eq!(
            FileRecord::from_markdown(&broken),
            Err(RecordError::EarlierLayout),
            "{name}"
        );
    }
}

#[test]
fn a_filesquid_original_v1_record_is_reported_as_an_earlier_layout() {
    let v2 = file_record().to_markdown();
    let v1 = v2.replace("filesquid.original.v2", "filesquid.original.v1");
    assert_eq!(
        FileRecord::from_markdown(&v1),
        Err(RecordError::EarlierLayout)
    );
    let other = v2.replace("filesquid.original.v2", "filesquid.original.v9");
    assert_eq!(
        FileRecord::from_markdown(&other),
        Err(RecordError::UnsupportedSchema)
    );
}

#[test]
fn a_file_record_whose_parent_and_is_part_of_disagree_is_refused() {
    let mut record = file_record();
    record.item_mut().set_parent_id(Some(PARENT)).unwrap();
    let text = record.to_markdown();
    let other = text.replace(
        &format!("urn:uuid:{PARENT}"),
        "urn:uuid:99999999-9999-4999-8999-999999999999",
    );
    assert_eq!(
        FileRecord::from_markdown(&other),
        Err(RecordError::Item(ItemError::ParentLinkDisagrees))
    );
    let dropped: String = text
        .lines()
        .filter(|l| !l.contains("isPartOf"))
        .map(|l| format!("{l}\n"))
        .collect();
    assert_eq!(
        FileRecord::from_markdown(&dropped),
        Err(RecordError::Item(ItemError::ParentLinkDisagrees)),
        "a parent without its statement"
    );
    let orphan = file_record().to_markdown().replace(
        "import:\n",
        &format!("dcterms:\n  isPartOf: \"urn:uuid:{PARENT}\"\nimport:\n"),
    );
    assert_eq!(
        FileRecord::from_markdown(&orphan),
        Err(RecordError::Item(ItemError::ParentLinkDisagrees)),
        "a statement without a parent"
    );
    let mut edited = file_record();
    edited
        .statements_mut()
        .set(MetadataNamespace::Dcterms, "isPartOf", "urn:uuid:elsewhere")
        .unwrap();
    assert_eq!(
        edited.validate(),
        Err(RecordError::Item(ItemError::ParentLinkDisagrees))
    );
}

#[test]
fn a_file_record_with_half_a_deleted_state_is_refused() {
    let mut record = file_record();
    record
        .item_mut()
        .set_deleted("2026-12-11T10:00:00Z", "2027-01-10T10:00:00Z")
        .unwrap();
    let text = record.to_markdown();
    let half = text.replace("purge_after: \"2027-01-10T10:00:00Z\"", "purge_after: null");
    assert_eq!(
        FileRecord::from_markdown(&half),
        Err(RecordError::Item(ItemError::DeletedStateIncomplete))
    );
    let bad_key = file_record()
        .to_markdown()
        .replace("order: null", "order: \"a b\"");
    assert_eq!(
        FileRecord::from_markdown(&bad_key),
        Err(RecordError::Item(ItemError::InvalidOrderKey))
    );
}

#[test]
fn each_built_in_type_makes_a_record_with_its_required_title() {
    assert_eq!(
        BUILT_IN_TYPES,
        [
            TYPE_LIBRARY,
            TYPE_COLLECTION,
            TYPE_FOLDER,
            TYPE_VIRTUAL_COLLECTION
        ]
    );
    for kind in [TYPE_COLLECTION, TYPE_FOLDER, TYPE_VIRTUAL_COLLECTION] {
        let record = AggregateRecord::new(ID, kind, "Harbour").unwrap();
        assert_eq!(record.identifier(), ID);
        assert_eq!(record.kind(), kind);
        assert_eq!(record.title(), "Harbour");
        let text = record.to_markdown();
        assert!(
            text.starts_with(&format!("---\nschema: {SCHEMA}\n")),
            "{text}"
        );
        assert!(text.lines().any(|l| l == format!("type: \"{kind}\"")));
        assert!(text.lines().any(|l| l == "  title: Harbour"), "{text}");
        assert_eq!(AggregateRecord::from_markdown(&text).unwrap(), record);
    }
    let library = AggregateRecord::library(ID, "My library", creation()).unwrap();
    assert_eq!(library.kind(), TYPE_LIBRARY);
    assert_eq!(library.creation(), Some(&creation()));
    let text = library.to_markdown();
    assert_eq!(AggregateRecord::from_markdown(&text).unwrap(), library);
    assert_eq!(SCHEMA, "filesquid.aggregate.v1");
}

#[test]
fn a_later_type_name_is_accepted_and_a_malformed_one_refused() {
    assert!(AggregateRecord::new(ID, "series", "Letters").is_ok());
    assert!(AggregateRecord::new(ID, &"a".repeat(64), "Letters").is_ok());
    for bad in ["", "Series", "a b", "a_b", "é", &"a".repeat(65)] {
        assert_eq!(
            AggregateRecord::new(ID, bad, "Letters").err(),
            Some(AggregateError::InvalidType),
            "{bad:?}"
        );
    }
    assert_eq!(
        AggregateRecord::new("not-a-uuid", TYPE_FOLDER, "Letters").err(),
        Some(AggregateError::InvalidIdentifier)
    );
}

#[test]
fn the_title_is_required_1_to_1024_bytes_and_not_blank() {
    assert!(AggregateRecord::new(ID, TYPE_FOLDER, &"t".repeat(MAX_TITLE_BYTES)).is_ok());
    for bad in ["", "   ", "\t\n", &"t".repeat(MAX_TITLE_BYTES + 1)] {
        assert_eq!(
            AggregateRecord::new(ID, TYPE_FOLDER, bad).err(),
            Some(AggregateError::InvalidTitle),
            "{:?}",
            bad.len()
        );
    }
    let mut record = AggregateRecord::new(ID, TYPE_FOLDER, "Letters").unwrap();
    assert_eq!(record.set_title(" "), Err(AggregateError::InvalidTitle));
    record.set_title("Postcards").unwrap();
    assert_eq!(record.title(), "Postcards");
    let untitled: String = record
        .to_markdown()
        .lines()
        .filter(|l| !l.starts_with("dcterms:") && !l.starts_with("  title:"))
        .map(|l| format!("{l}\n"))
        .collect();
    assert_eq!(
        AggregateRecord::from_markdown(&untitled),
        Err(AggregateError::InvalidTitle)
    );
}

#[test]
fn an_aggregate_carries_the_same_item_state_as_a_file() {
    let mut record = AggregateRecord::new(ID, TYPE_FOLDER, "Letters").unwrap();
    record.item_mut().set_parent_id(Some(PARENT)).unwrap();
    record.item_mut().set_hidden(true);
    record
        .item_mut()
        .set_deleted("2026-12-11T10:00:00Z", "2027-01-10T10:00:00Z")
        .unwrap();
    record.item_mut().set_order_key(Some("V")).unwrap();
    let text = record.to_markdown();
    assert!(text
        .lines()
        .any(|l| l == format!("  isPartOf: \"urn:uuid:{PARENT}\"")));
    let back = AggregateRecord::from_markdown(&text).unwrap();
    assert_eq!(back, record);
    assert_eq!(back.to_markdown(), text, "byte for byte");
    let disagree = text.replace(
        &format!("urn:uuid:{PARENT}"),
        "urn:uuid:99999999-9999-4999-8999-999999999999",
    );
    assert_eq!(
        AggregateRecord::from_markdown(&disagree),
        Err(AggregateError::Item(ItemError::ParentLinkDisagrees))
    );
    let half = text.replace("deleted_at: \"2026-12-11T10:00:00Z\"", "deleted_at: null");
    assert_eq!(
        AggregateRecord::from_markdown(&half),
        Err(AggregateError::Item(ItemError::DeletedStateIncomplete))
    );
}

#[test]
fn a_library_keeps_its_creation_record_and_a_retention_of_1_to_3650_days() {
    assert_eq!((MIN_RETENTION_DAYS, MAX_RETENTION_DAYS), (1, 3650));
    let mut library = AggregateRecord::library(ID, "My library", creation()).unwrap();
    assert_eq!(library.retention_days(), None);
    for days in [MIN_RETENTION_DAYS, 30, MAX_RETENTION_DAYS] {
        library.set_retention_days(Some(days)).unwrap();
        assert_eq!(library.retention_days(), Some(days));
        let text = library.to_markdown();
        assert!(text.lines().any(|l| l == format!("retention_days: {days}")));
        assert_eq!(AggregateRecord::from_markdown(&text).unwrap(), library);
    }
    for days in [0, MAX_RETENTION_DAYS + 1] {
        assert_eq!(
            library.set_retention_days(Some(days)),
            Err(AggregateError::RetentionOutOfRange)
        );
    }
    let text = library.to_markdown();
    let out_of_range = text.replace("retention_days: 3650", "retention_days: 3651");
    assert_eq!(
        AggregateRecord::from_markdown(&out_of_range),
        Err(AggregateError::RetentionOutOfRange)
    );
    let fractional = text.replace("retention_days: 3650", "retention_days: 1.5");
    assert!(
        AggregateRecord::from_markdown(&fractional).is_err(),
        "whole days only"
    );
    let mut folder = AggregateRecord::new(ID, TYPE_FOLDER, "Letters").unwrap();
    assert_eq!(
        folder.set_retention_days(Some(30)),
        Err(AggregateError::RetentionNotAllowed)
    );
    assert_eq!(
        AggregateRecord::new(ID, TYPE_LIBRARY, "My library").err(),
        Some(AggregateError::CreationRequired)
    );
    let mut bad = creation();
    bad.created_at = "yesterday".to_string();
    assert_eq!(
        AggregateRecord::library(ID, "My library", bad).err(),
        Some(AggregateError::InvalidCreation)
    );
}

/// The `n`th member identifier: a distinct canonical UUID v4.
fn member(n: usize) -> String {
    format!("00000000-0000-4000-8000-{n:012x}")
}

#[test]
fn a_virtual_collection_keeps_its_members_in_order_without_duplicates() {
    let mut list = AggregateRecord::new(ID, TYPE_VIRTUAL_COLLECTION, "Favourites").unwrap();
    for n in [3, 1, 2] {
        list.push_member(&member(n)).unwrap();
    }
    assert_eq!(list.members(), [member(3), member(1), member(2)]);
    assert_eq!(
        list.push_member(&member(1)),
        Err(AggregateError::DuplicateMember)
    );
    assert_eq!(
        list.push_member("not-a-uuid"),
        Err(AggregateError::InvalidMember)
    );
    assert_eq!(list.members().len(), 3, "a refused member changes nothing");
    let text = list.to_markdown();
    let back = AggregateRecord::from_markdown(&text).unwrap();
    assert_eq!(back.members(), [member(3), member(1), member(2)]);
    assert_eq!(back.to_markdown(), text, "byte for byte");
    assert_eq!(
        list.set_members(vec![member(1), member(1)]),
        Err(AggregateError::DuplicateMember)
    );
    list.set_members(vec![member(2), member(3)]).unwrap();
    assert_eq!(list.members(), [member(2), member(3)]);
    let mut folder = AggregateRecord::new(ID, TYPE_FOLDER, "Letters").unwrap();
    assert_eq!(
        folder.push_member(&member(1)),
        Err(AggregateError::MembersNotAllowed)
    );
}

#[test]
fn member_100_001_of_a_virtual_collection_is_refused() {
    assert_eq!(MAX_MEMBERS, 100_000);
    let mut list = AggregateRecord::new(ID, TYPE_VIRTUAL_COLLECTION, "Everything").unwrap();
    list.set_members((0..MAX_MEMBERS).map(member).collect())
        .unwrap();
    assert_eq!(list.members().len(), MAX_MEMBERS);
    assert_eq!(
        list.push_member(&member(MAX_MEMBERS)),
        Err(AggregateError::TooManyMembers)
    );
    assert_eq!(
        list.set_members((0..=MAX_MEMBERS).map(member).collect()),
        Err(AggregateError::TooManyMembers)
    );
    let text = list.to_markdown();
    assert_eq!(AggregateRecord::from_markdown(&text).unwrap(), list);
    let extra = format!("  - \"{}\"\n---\n", member(MAX_MEMBERS));
    let pos = text.rfind("---\n").unwrap();
    let too_many = format!("{}{}", &text[..pos], extra);
    assert_eq!(
        AggregateRecord::from_markdown(&too_many),
        Err(AggregateError::TooManyMembers)
    );
}

#[test]
fn an_unchanged_aggregate_record_round_trips_byte_for_byte_with_statements_and_a_body() {
    let mut record = AggregateRecord::new(ID, TYPE_COLLECTION, "Harbour: 2023 \"north\"").unwrap();
    record.item_mut().set_parent_id(Some(PARENT)).unwrap();
    record
        .statements_mut()
        .set(
            MetadataNamespace::Dcterms,
            "description",
            "Boats\nand quays",
        )
        .unwrap();
    record
        .statements_mut()
        .set(MetadataNamespace::SchemaOrg, "keywords", "harbour")
        .unwrap();
    record.statements_mut().body = "Notes about the harbour.".to_string();
    let text = record.to_markdown();
    let back = AggregateRecord::from_markdown(&text).unwrap();
    assert_eq!(back, record);
    assert_eq!(back.to_markdown(), text);
    assert_eq!(
        AggregateRecord::from_markdown(&file_record().to_markdown()),
        Err(AggregateError::UnsupportedSchema),
        "a file record is not an aggregate record"
    );
    assert_eq!(
        FileRecord::from_markdown(&text),
        Err(RecordError::UnsupportedSchema),
        "an aggregate record is not a file record"
    );
}

#[test]
fn the_original_name_class_withholds_an_aggregates_title() {
    let mut record = AggregateRecord::new(ID, TYPE_COLLECTION, "Family 2023").unwrap();
    record
        .statements_mut()
        .set(MetadataNamespace::Dcterms, "description", "Summer")
        .unwrap();
    let kept = record.scrubbed(&[IdentityClass::Path, IdentityClass::Host]);
    assert_eq!(kept, record, "other classes leave the title");
    let copy = record.scrubbed(&IdentityClass::ALL);
    assert!(copy.title_withheld());
    assert_eq!(copy.title(), "");
    let text = copy.to_markdown();
    assert!(!text.contains("Family 2023"), "{text}");
    assert!(
        text.lines()
            .any(|l| l == "title: {\"unavailable\":\"withheld_by_policy\"}"),
        "{text}"
    );
    assert!(text.contains("description: Summer"), "the rest stays");
    let back = AggregateRecord::from_markdown(&text).unwrap();
    assert!(back.title_withheld());
    assert_eq!(back.to_markdown(), text);
    let mut copy = copy;
    assert_eq!(copy.set_title("Guess"), Err(AggregateError::TitleWithheld));
}

#[test]
fn an_uppercase_uuid_is_refused_for_an_aggregate_a_parent_and_a_member() {
    let upper = ID.to_uppercase();
    assert_eq!(
        AggregateRecord::new(&upper, TYPE_FOLDER, "Letters").err(),
        Some(AggregateError::InvalidIdentifier),
        "ADR 021: the stored string is lowercase"
    );
    let mut folder = AggregateRecord::new(ID, TYPE_FOLDER, "Letters").unwrap();
    assert_eq!(
        folder
            .item_mut()
            .set_parent_id(Some(&PARENT.to_uppercase())),
        Err(ItemError::InvalidParentId)
    );
    let mut file = file_record();
    assert_eq!(
        file.item_mut().set_parent_id(Some(&PARENT.to_uppercase())),
        Err(ItemError::InvalidParentId)
    );
    let mut list = AggregateRecord::new(ID, TYPE_VIRTUAL_COLLECTION, "Favourites").unwrap();
    assert_eq!(
        list.push_member(&PARENT.to_uppercase()),
        Err(AggregateError::InvalidMember)
    );
    assert_eq!(
        list.set_members(vec![PARENT.to_uppercase()]),
        Err(AggregateError::InvalidMember)
    );
    list.push_member(PARENT).unwrap();
    folder.item_mut().set_parent_id(Some(PARENT)).unwrap();
    let text = folder.to_markdown();
    assert_eq!(
        AggregateRecord::from_markdown(&text.replace(ID, &upper)),
        Err(AggregateError::InvalidIdentifier)
    );
    assert_eq!(
        AggregateRecord::from_markdown(&text.replace(PARENT, &PARENT.to_uppercase())),
        Err(AggregateError::Item(ItemError::InvalidParentId))
    );
    let listed = list.to_markdown();
    assert_eq!(
        AggregateRecord::from_markdown(&listed.replace(PARENT, &PARENT.to_uppercase())),
        Err(AggregateError::InvalidMember)
    );
}

#[test]
fn a_virtual_collection_text_without_its_member_list_is_refused() {
    let list = AggregateRecord::new(ID, TYPE_VIRTUAL_COLLECTION, "Favourites").unwrap();
    let text = list.to_markdown();
    assert!(text.contains("\nmembers:\n---\n"), "{text}");
    assert_eq!(AggregateRecord::from_markdown(&text).unwrap(), list);
    let without = text.replace("\nmembers:\n---\n", "\n---\n");
    assert_eq!(
        AggregateRecord::from_markdown(&without),
        Err(AggregateError::MissingField("members")),
        "it would be written back with the list, so not byte for byte"
    );
}

#[test]
fn a_library_text_without_its_retention_line_is_refused() {
    let library = AggregateRecord::library(ID, "My library", creation()).unwrap();
    let text = library.to_markdown();
    assert!(text.contains("\nretention_days: null\n"), "{text}");
    let without = text.replace("\nretention_days: null\n", "\n");
    assert_eq!(
        AggregateRecord::from_markdown(&without),
        Err(AggregateError::MissingField("retention_days"))
    );
    let no_creation: String = text
        .lines()
        .filter(|line| !line.starts_with("creation: "))
        .map(|line| format!("{line}\n"))
        .collect();
    assert_eq!(
        AggregateRecord::from_markdown(&no_creation),
        Err(AggregateError::CreationRequired)
    );
}

#[test]
fn a_field_of_another_type_is_refused_even_when_null_or_empty() {
    let folder = AggregateRecord::new(ID, TYPE_FOLDER, "Letters").unwrap();
    let text = folder.to_markdown();
    let with = |line: &str| text.replace("order: null\n", &format!("order: null\n{line}\n"));
    assert_eq!(
        AggregateRecord::from_markdown(&with("creation: null")),
        Err(AggregateError::CreationNotAllowed)
    );
    assert_eq!(
        AggregateRecord::from_markdown(&with("retention_days: null")),
        Err(AggregateError::RetentionNotAllowed)
    );
    let pos = text.rfind("---\n").unwrap();
    let listed = format!("{}members:\n{}", &text[..pos], &text[pos..]);
    assert_eq!(
        AggregateRecord::from_markdown(&listed),
        Err(AggregateError::MembersNotAllowed)
    );
    let library = AggregateRecord::library(ID, "My library", creation()).unwrap();
    let text = library.to_markdown();
    let pos = text.rfind("---\n").unwrap();
    let listed = format!("{}members:\n{}", &text[..pos], &text[pos..]);
    assert_eq!(
        AggregateRecord::from_markdown(&listed),
        Err(AggregateError::MembersNotAllowed)
    );
}

#[test]
fn the_setters_refuse_a_field_of_another_type_even_to_clear_it() {
    let mut folder = AggregateRecord::new(ID, TYPE_FOLDER, "Letters").unwrap();
    assert_eq!(
        folder.set_retention_days(None),
        Err(AggregateError::RetentionNotAllowed)
    );
    assert_eq!(
        folder.set_members(Vec::new()),
        Err(AggregateError::MembersNotAllowed)
    );
    let mut library = AggregateRecord::library(ID, "My library", creation()).unwrap();
    assert_eq!(
        library.set_members(Vec::new()),
        Err(AggregateError::MembersNotAllowed)
    );
    library.set_retention_days(Some(30)).unwrap();
    library.set_retention_days(None).unwrap();
    assert_eq!(library.retention_days(), None);
    let mut list = AggregateRecord::new(ID, TYPE_VIRTUAL_COLLECTION, "Favourites").unwrap();
    assert_eq!(
        list.set_retention_days(None),
        Err(AggregateError::RetentionNotAllowed)
    );
    list.push_member(PARENT).unwrap();
    list.set_members(Vec::new()).unwrap();
    assert!(list.members().is_empty());
    assert_eq!(folder.validate(), Ok(()));
}

/// A `dcterms:isPartOf` statement naming `parent`.
fn is_part_of(parent: &str) -> Statement {
    Statement {
        namespace: MetadataNamespace::Dcterms,
        term: "isPartOf".to_string(),
        value: format!("urn:uuid:{parent}"),
    }
}

#[test]
fn every_is_part_of_statement_must_name_the_parent() {
    let other = "99999999-9999-4999-8999-999999999999";
    let mut folder = AggregateRecord::new(ID, TYPE_FOLDER, "Letters").unwrap();
    folder.item_mut().set_parent_id(Some(PARENT)).unwrap();
    folder.statements_mut().statements.push(is_part_of(PARENT));
    assert_eq!(folder.validate(), Ok(()), "the same parent, said again");
    folder.statements_mut().statements.push(is_part_of(other));
    assert_eq!(
        folder.validate(),
        Err(AggregateError::Item(ItemError::ParentLinkDisagrees)),
        "a later statement that names another parent"
    );
    let mut file = file_record();
    file.item_mut().set_parent_id(Some(PARENT)).unwrap();
    file.statements_mut().statements.push(is_part_of(PARENT));
    file.statements_mut().statements.push(is_part_of(other));
    assert_eq!(
        file.validate(),
        Err(RecordError::Item(ItemError::ParentLinkDisagrees))
    );
}

#[test]
fn a_record_whose_purge_time_precedes_its_deletion_time_is_refused_on_read() {
    let mut folder = AggregateRecord::new(ID, TYPE_FOLDER, "Letters").unwrap();
    folder
        .item_mut()
        .set_deleted("2026-12-11T10:00:00Z", "2027-01-10T10:00:00Z")
        .unwrap();
    let swapped = folder
        .to_markdown()
        .replace("purge_after: \"2027-01-10", "purge_after: \"2026-01-10");
    assert_eq!(
        AggregateRecord::from_markdown(&swapped),
        Err(AggregateError::Item(ItemError::PurgeBeforeDeletion))
    );
    let mut file = file_record();
    file.item_mut()
        .set_deleted("2026-12-11T10:00:00Z", "2027-01-10T10:00:00Z")
        .unwrap();
    let swapped = file
        .to_markdown()
        .replace("purge_after: \"2027-01-10", "purge_after: \"2026-01-10");
    assert_eq!(
        FileRecord::from_markdown(&swapped),
        Err(RecordError::Item(ItemError::PurgeBeforeDeletion))
    );
}

/// `text` with `line` added as a top-level line after its `order` line.
fn with_line(text: &str, line: &str) -> String {
    text.replace("order: null\n", &format!("order: null\n{line}\n"))
}

#[test]
fn an_aggregate_record_with_an_unknown_or_repeated_top_level_line_is_refused() {
    let folder = AggregateRecord::new(ID, TYPE_FOLDER, "Letters").unwrap();
    let text = folder.to_markdown();
    for line in [
        "colour: \"red\"",
        "display_name: \"Letters\"",
        "Notes:",
        "import:",
        "hidden: false",
        "type: \"collection\"",
    ] {
        let result = AggregateRecord::from_markdown(&with_line(&text, line));
        assert!(
            matches!(result, Err(AggregateError::Malformed(_))),
            "{line}: {result:?}"
        );
    }
    let twice = text.replace("dcterms:\n", "dcterms:\n  description: one\ndcterms:\n");
    let result = AggregateRecord::from_markdown(&twice);
    assert!(
        matches!(result, Err(AggregateError::Malformed(_))),
        "a map given twice: {result:?}"
    );
    let extended = with_line(&text, "rico:\n  scopeAndContent: Family letters");
    let read = AggregateRecord::from_markdown(&extended).expect("a namespace map is not a field");
    assert_eq!(
        read.statements().get("rico:scopeAndContent").unwrap().value,
        "Family letters"
    );
    assert!(read
        .to_markdown()
        .contains("rico:\n  scopeAndContent: Family letters\n"));
}

#[test]
fn a_file_record_with_an_unknown_or_repeated_top_level_line_is_refused() {
    let text = file_record().to_markdown();
    for line in [
        "colour: \"red\"",
        "identifier: \"0f3e9a52-aaaa-4bbb-8ccc-0123456789ab\"",
        "Notes:",
        "members:",
        "hidden: false",
        "format: null",
    ] {
        let result = FileRecord::from_markdown(&with_line(&text, line));
        assert!(
            matches!(result, Err(RecordError::Malformed(_))),
            "{line}: {result:?}"
        );
    }
    let extended = with_line(&text, "rico:\n  scopeAndContent: Holiday");
    let read = FileRecord::from_markdown(&extended).expect("a namespace map is not a field");
    assert_eq!(
        read.statements().get("rico:scopeAndContent").unwrap().value,
        "Holiday"
    );
    let schema_org = with_line(&text, "schema:\n  keywords: harbour");
    let read = FileRecord::from_markdown(&schema_org).expect("MD-S-008: read from `schema:` too");
    assert_eq!(
        read.statements().get("schema:keywords").unwrap().value,
        "harbour"
    );
    assert_eq!(
        FileRecord::from_markdown(&text).unwrap().to_markdown(),
        text
    );
}

#[test]
fn a_text_that_gives_is_part_of_twice_is_refused_whichever_comes_last() {
    let other = "99999999-9999-4999-8999-999999999999";
    let mut folder = AggregateRecord::new(ID, TYPE_FOLDER, "Letters").unwrap();
    folder.item_mut().set_parent_id(Some(PARENT)).unwrap();
    let right = format!("  isPartOf: \"urn:uuid:{PARENT}\"\n");
    let wrong = format!("  isPartOf: \"urn:uuid:{other}\"\n");
    let text = folder.to_markdown();
    assert!(text.contains(&right), "{text}");
    for twice in [
        format!("{wrong}{right}"),
        format!("{right}{wrong}"),
        format!("{right}{right}"),
    ] {
        let result = AggregateRecord::from_markdown(&text.replace(&right, &twice));
        assert!(
            matches!(result, Err(AggregateError::Malformed(_))),
            "{twice}: {result:?}"
        );
    }
    let mut file = file_record();
    file.item_mut().set_parent_id(Some(PARENT)).unwrap();
    let text = file.to_markdown();
    let result = FileRecord::from_markdown(&text.replace(&right, &format!("{wrong}{right}")));
    assert!(
        matches!(result, Err(RecordError::Malformed(_))),
        "a parent that disagrees, hidden behind the right one: {result:?}"
    );
    let described = text.replace(&right, &format!("{right}rico:\n  isPartOf: a fonds\n"));
    assert!(
        FileRecord::from_markdown(&described).is_ok(),
        "another namespace's term of the same name is not the parent link"
    );
}

#[test]
fn the_two_spellings_of_the_schema_org_map_are_one_map() {
    let text = file_record().to_markdown();
    let both = with_line(
        &text,
        "schema:\n  keywords: harbour\nschemaorg:\n  keywords: quay",
    );
    let result = FileRecord::from_markdown(&both);
    assert!(
        matches!(result, Err(RecordError::Malformed(_))),
        "one would overwrite the other: {result:?}"
    );
    let folder = AggregateRecord::new(ID, TYPE_FOLDER, "Letters").unwrap();
    let both = with_line(
        &folder.to_markdown(),
        "schema:\n  keywords: harbour\nschemaorg:\n  keywords: quay",
    );
    let result = AggregateRecord::from_markdown(&both);
    assert!(
        matches!(result, Err(AggregateError::Malformed(_))),
        "{result:?}"
    );
}
