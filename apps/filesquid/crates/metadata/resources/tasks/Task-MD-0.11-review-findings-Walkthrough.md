# Task MD-0.11 review findings Walkthrough: the 16 findings left open on pull request 218

Task row: [MD-0.11](../plan.md), part of global Task FS-2.12 ([implementation plan](../../../../../../resources/implementation-plan.md#task-fs-2.12)). Earlier walkthrough: [Task MD-0.11](./Task-MD-0.11-Walkthrough.md). Decisions: [ADR 042](../../../../../../resources/architecture/042-aggregate-objects-and-parent-links.md), [ADR 021](../../../../../../resources/architecture/021-uuid-v4-identifiers.md). Scenarios: [`reusable_metadata_engine_F-052.feature`](../../tests/features/reusable_metadata_engine_F-052.feature).

Pull request 218 was merged seconds after the reviewer posted its first review: 16 findings in 16 threads, none answered. The owner asked for each to be fixed (2026-12-12, verbatim: "I merged 218 while there were still open Cubic comments. Lets go back and fix each of those"). This branch, `fix/md-0.11-review-findings`, does that. It has no plan row of its own: [task-workflow.md](../../../../../../.agents/rules/task-workflow.md) asks a bug fix for a branch and a walkthrough, and the work belongs to row MD-0.11, whose Status line now names it.

## MD-S-015 Parent link, item state and the aggregate record

Every finding is against [MD-S-015](../srs.md). The table gives what was done with each. "Fixed" means a failing test was written first and the code or document was then changed; "answered" means no change was made and the thread carries the reason.

| # | Finding (reviewer's priority, place) | Outcome | Test or evidence |
|---|---|---|---|
| 1 | P1 `store/ocfl.rs`: a first save can store a record whose identifier is not the object's | Fixed. `AggregateRecord::check_object` and `AggregateError::BoundToOtherObject`; the store checks on every save, every read and every statements-only save (ADR 042 Decision 1, ADR 021) | `unit_aggregate_store::a_first_save_binds_the_records_identifier_to_its_object`, `a_stored_record_that_names_another_object_is_refused_on_read_and_never_extended`; scenario "An aggregate record is kept only in the object its identifier names" |
| 2 | P2 `item.rs`: `purge_after` earlier than `deleted_at` is accepted | Fixed, by owner decision (below). `ItemError::PurgeBeforeDeletion`, in the setter and on read, for file and aggregate records; equal times are allowed | `unit_item_state::a_purge_time_earlier_than_the_deletion_time_is_refused`, `unit_aggregate_record::a_record_whose_purge_time_precedes_its_deletion_time_is_refused_on_read` |
| 3 | P2 `aggregate.rs`: unknown top-level header fields are accepted and dropped | Fixed, by owner decision (below), in the aggregate record and, wider than the finding, in the file record | `unit_aggregate_record::an_aggregate_record_with_an_unknown_or_repeated_top_level_line_is_refused`, `a_file_record_with_an_unknown_or_repeated_top_level_line_is_refused`; `unit_import_record::file_record::a_missing_header_field_or_a_broken_entry_is_refused` |
| 4 | P2 `aggregate.rs`: a virtual collection without `members:` is accepted | Fixed: `MissingField("members")`; likewise a `library` without its `retention_days` line | `unit_aggregate_record::a_virtual_collection_text_without_its_member_list_is_refused`, `a_library_text_without_its_retention_line_is_refused` |
| 5 | P2 `aggregate.rs`: `creation`, `retention_days`, `members` accepted as null or empty on another type | Fixed: the line itself is refused on a type that does not have the field | `unit_aggregate_record::a_field_of_another_type_is_refused_even_when_null_or_empty` |
| 6 | P2 `aggregate.rs`: uppercase UUIDs accepted | Fixed: `item::is_uuid_v4` accepts lowercase only (ADR 021, "Canonical stored string"), so the aggregate's identifier, `parent_id` of both record kinds and every member are covered | `unit_aggregate_record::an_uppercase_uuid_is_refused_for_an_aggregate_a_parent_and_a_member`; two more values in `unit_item_state::a_parent_is_a_uuid_v4_or_empty_and_reads_as_is_part_of` |
| 7 | P2 `namespace.rs`: the newly reserved header names make an existing `namespaces.md` with such a prefix fail to load | Answered, no code change. See "The reserved prefixes" below | No release exists; ADR 042 Decision 13 |
| 8 | P2 `file_record.rs`: only the first `dcterms:isPartOf` is checked | Fixed: every occurrence must name the parent | `unit_aggregate_record::every_is_part_of_statement_must_name_the_parent` |
| 9 | P2 `tests/unit/aggregate_store.rs`: the test does not do what its name says | Fixed: the test was renamed to what it checks, and a new one seeds a file record at the aggregate's path and asserts the refusal and the single version | `unit_aggregate_store::a_save_cannot_replace_another_kind_of_record`, `a_save_cannot_change_the_identifier_and_an_aggregate_is_not_read_as_a_file` |
| 10 | P2 walkthrough: MD-S-015 says "a registered type name" but no registry exists | Fixed in the documents: "registered" is dropped from MD-S-015; the row, the README and the earlier walkthrough say the vocabulary is open (owner decision; ADR 042 Decision 2) | `unit_aggregate_record::a_later_type_name_is_accepted_and_a_malformed_one_refused` (unchanged) |
| 11 | P2 walkthrough: raw test output missing | Fixed here: the sections below hold the complete output of every run this walkthrough reports. The runs of the merged head `2488677` cannot be reproduced as they were, so the earlier walkthrough is not rewritten | This file |
| 12 | P3 `aggregate.rs`: `set_retention_days(None)` succeeds on another type | Fixed: the type is checked first | `unit_aggregate_record::the_setters_refuse_a_field_of_another_type_even_to_clear_it` |
| 13 | P3 `aggregate.rs`: `set_members(Vec::new())` succeeds on another type | Fixed: the type is checked first | the same test |
| 14 | P3 `plan.md`: cites ADR 041 Decision 10 for bounds the ADR still calls proposed | Fixed in the row, MD-S-015 and the two constants' comments: the owner's confirmation stays, and the text says that ADR 041 Decision 10 defines the period, still words the bounds as proposed, and is the owner's to update. ADR 041 is not edited here | Wording only |
| 15 | P3 walkthrough: the conflict row speaks of fields, the store conflicts per record | Fixed: MD-S-015, the row, the README, the scenario title and the earlier walkthrough say "the same record"; a test of a change to another field was added (owner decision: conflicts stay per record) | `unit_aggregate_store::a_concurrent_change_of_another_field_of_the_same_record_is_a_conflict` |
| 16 | P3 walkthrough: no coverage report | Not met, left open for the owner. See "Coverage" below | None |

## Review round 1 on pull request 221

The reviewer's first review of pull request 221 (head `81bdc43`) had 10 findings.

| Finding | Outcome | Test or evidence |
|---|---|---|
| P2 `store/ocfl.rs`: an aggregate already stored under another object's identifier is stranded; add a repair path | Answered, no code change. No such record can exist: the aggregate record was merged on 2026-12-12, no crate creates aggregates yet (the API row that will is API-F2.36), and there is no release. A repair path would be a way to write a record under an identifier that is not its object's, which is what the check forbids | The thread |
| P2 `aggregate.rs`: `read_record` and `MetadataStore::load` read an aggregate without the identifier check | Fixed: the statements-only read checks an aggregate record too | `unit_aggregate_store::a_stored_record_that_names_another_object_is_refused_on_read_and_never_extended` |
| P2 `tests/unit/aggregate_record.rs`: an `is_err()` that passed for the wrong reason | Fixed: the test removes the `creation` line and asserts `CreationRequired` | `unit_aggregate_record::a_library_text_without_its_retention_line_is_refused` |
| P2 `srs.md`: the retention period is optional but the line is required | Fixed: MD-S-015 says the line is always written and holds `null` or a period | Wording |
| P2 `markdown.rs`: `schema:` and `schemaorg:` counted as two maps | Fixed: the two spellings are one map | `unit_aggregate_record::the_two_spellings_of_the_schema_org_map_are_one_map` |
| P2 `file_record.rs`: a repeated `isPartOf` in the text is collapsed before it is checked | Fixed: a text that gives `dcterms:isPartOf` twice is refused as malformed | `unit_aggregate_record::a_text_that_gives_is_part_of_twice_is_refused_whichever_comes_last` |
| P3 earlier walkthrough: stale test counts | Fixed: that walkthrough says its counts and output are those of the merged head and points here | Wording |
| P3 `item.rs`: ADR links one level short | Fixed in `item.rs`, `aggregate.rs` and the ADR 042 link of `file_record.rs`. Other modules of the crate have links of differing depth from before MD-0.11; they are not changed here | Wording |
| P3 `markdown.rs`: quadratic duplicate check | Fixed: a `HashSet` | The same tests |
| P3 `plan.md`: the row omits the new refusals | Fixed: the row's Description lists them | Wording |

A known gap that round 1 brought to light and that is left as it is: reading keeps one value per term, so any other term given twice in one map of a record (not `dcterms:isPartOf`) still reads as its last value. That is how the plain `metadata.md` codec has always read, for every record kind.

## Review round 2: the finding left open on pull request 221

The review of head `2052ecf` had one finding. Pull request 221 was merged at that head before the fix was pushed, so the fix is on its own branch, `fix/md-0.11-aggregate-read-errors`, with its own pull request.

| Finding | Outcome | Test |
|---|---|---|
| P2 `store/ocfl.rs`: the statements-only read discards the error of a malformed aggregate record and then reads it with the permissive plain reader | Fixed: only "not an aggregate record at all" falls through to the plain reader; a record under the aggregate schema that breaks a rule of the format is returned as `StoreError::Aggregate`. A plain `metadata.md` and a file record load as before | `unit_aggregate_store::a_statements_only_read_reports_a_malformed_aggregate_record` |

This changes one more input: `read_record` and `MetadataStore::load` used to return the statements of a malformed aggregate record; they now return its error, as `read_aggregate_record` and the statements-only save already did.

## Review round 3: the review of pull request 222

The review of head `8e087b7` had three findings.

| Finding | Outcome | Test or evidence |
|---|---|---|
| P2 `store/ocfl.rs`: a record that names the aggregate schema but never closes its front matter is still "not an aggregate record", so the plain reader returns an empty record | Fixed: `AggregateRecord::from_markdown` reports such a text as malformed; a text of no schema is still `UnsupportedSchema` | `unit_aggregate_store::an_aggregate_record_whose_front_matter_is_not_closed_is_reported_not_read_as_empty` |
| P2 walkthrough: no coverage report | Not met, left open for the owner, for the reason under "Coverage": no approved tool, none installed, no exemption recorded. It is the same finding as number 16 of pull request 218 | None |
| P3 `plan.md`: the Status line gave both branches to the findings of pull request 218 | Fixed: the line says which branch fixed which review | Wording |

## The classification follow-up (branch `fix/md-0.11-aggregate-classification`)

Pull request 222 was merged while the reviewer was still reviewing its last commit, `70024a2`, and that review was cancelled. The owner asked for a follow-up the reviewer would pick up (2026-12-12, verbatim: "I updated Cubic's account so do a followup pull request that Cubic should pick up and complete"). The code of `70024a2` was read again as a reviewer would read it, and it had a defect of the same kind it fixed.

**The defect.** `70024a2` made a text that names the aggregate schema but never closes its front matter malformed, so that a statements-only read does not take it for a plain record. Two other broken shapes still fell through:

- A record whose lines end in a carriage return and a line feed. It was "not an aggregate record", and the plain reader then returned its statements without its header, unchecked.
- A record that starts with a byte order mark. The plain reader returned the whole text as a body.

**The fix.** `aggregate::unreadable` and the new `aggregate::names_schema` decide the class of a text in which no front matter is found. A text that opens a front matter and names `schema: filesquid.aggregate.v1` in it, compared without trailing white space and after an optional byte order mark, is a broken aggregate record: `AggregateError::Malformed`. Every other text is `AggregateError::UnsupportedSchema`: an empty text, a text without a front matter, a plain `metadata.md` (also with carriage returns or a byte order mark), a file record, a schema line in the body, and a schema line that names another identifier (not the same identifier in another letter case, which is case 4 below). The rustdoc of the two functions states this.

| Case | Before | Now | Test |
|---|---|---|---|
| Aggregate record with CRLF line endings | read as a plain record | `Malformed`, on `from_markdown`, `load` and `save` | `unit_aggregate_store::an_aggregate_record_with_carriage_returns_or_a_byte_order_mark_is_not_read_as_plain` |
| Aggregate record with a byte order mark | read as a plain record with the text as body | `Malformed`, as above | the same test |
| Texts that do not name the aggregate schema in their front matter | `UnsupportedSchema` | unchanged | `unit_aggregate_store::a_text_that_does_not_name_the_aggregate_schema_in_its_front_matter_is_not_an_aggregate_record` |

**Four near misses, decided by the owner.** Five cases the documents did not settle were put to the owner. The answer, 2026-12-12: to the orchestrator's text, verbatim: "I would refuse all four [cases 1 to 4], and make the file record report case 5 as malformed", the owner answered, verbatim: "yes, refuse all four and add them to this follow-up". The four are refused as a malformed aggregate record, on every read and so before every save, the statements-only paths included:

| Case | Before | Now |
|---|---|---|
| 1. Trailing white space on the schema line | accepted, written back without it | `Malformed` |
| 2. White space or a blank line before the opening `---` | accepted, not written back | `Malformed` |
| 3. A carriage return in the front matter under an opening line that ends in a line feed | accepted, written back with line feeds | `Malformed` |
| 4. The schema named in another letter case, in its identifier or its key | "not an aggregate record", readable as a plain record | `Malformed` |

One test covers all four in seven texts, through `from_markdown`, `read_aggregate_record`, `load`, `commit_aggregate_record_with` and `save`: `unit_aggregate_store::a_near_miss_of_an_aggregate_record_is_malformed_and_never_read_as_another_record`. A record is always written by `to_markdown`, so "on write" means that a save over such a stored text is refused and publishes nothing. Case 4 is decided by `names_schema_line`, which compares the key and the value without regard to ASCII letter case and to the white space around them, so `schema:filesquid.aggregate.v1` and `schema:  filesquid.aggregate.v1` are near misses too.

**The review of this branch** (head `9f28a44`) had four findings.

| Finding | Outcome | Test or evidence |
|---|---|---|
| P2 `README.md`: a line that only starts with `---` (`----`) closed the front matter early, so the lines after it were not seen and the text was read as plain | Fixed: the closing line is exactly `---` | the near-miss test, texts "a line of four hyphens between two lines before the schema line", "a line that only starts with three hyphens", "a closing line with trailing white space" |
| P2 `aggregate.rs`: a byte order mark after leading white space was missed | Fixed: white space and byte order marks are skipped in either order before the opening line is looked for | the same test, two texts |
| P3 `srs.md`: "this follow-up" in the requirement, and case 5 not marked open | Fixed: MD-S-015 states the rule, quotes the owner's "yes, refuse all four" and says the file record's case is open | Wording |
| P2 walkthrough: the owner's "yes" answered a text that also named case 5 | Put to the owner through the orchestrator; see "Still open for the owner" below | The thread |

**Aggregate record only.** The file record has its own `front_matter` and header reader in `file_record.rs`; no code path is shared, so cases 1 to 3 are not applied to it. A file record still accepts trailing white space on its schema line, white space before its opening line and a carriage return in its front matter.

**Still open for the owner (case 5).** The file record answers `UnsupportedSchema`, not `Malformed`, for an unclosed front matter, carriage returns at every line end and a byte order mark. A statements-only read does not check a file record at all, by design of MD-S-008, and a statements-only save of a file is refused because its record path is named. The orchestrator read the owner's "all four" as not covering this case, so it is unchanged.

## Owner decisions applied

- **The vocabulary of aggregate types is open** (ADR 042 Decision 2 as amended by pull request 217). "Registered" is dropped from MD-S-015; no registry is built.
- **Conflicts stay per record.** A concurrent change to the same record is a conflict, whichever fields the two changes touch; there is no merge of fields.
- **The retention period is 1 to 3,650 whole days** (2026-12-12, verbatim: "confirm the 1 to 3,650 days range"). ADR 041 is the owner's to update and is not changed here.
- **The purge date and unknown header fields** (2026-12-12). To the orchestrator's question, verbatim: "Do you want A for the purge date and A+ for unknown header fields, as I recommended?", the owner answered, verbatim: "yes". A is: refuse a deleted state whose `purge_after` is earlier than `deleted_at`, in the setter and on read, for file and aggregate records alike, equal allowed. A+ is: refuse an unknown top-level header line in both the aggregate record and the file record.

## Behaviour that changed

These inputs were accepted before and are refused now.

1. **An aggregate record in an object its identifier does not name** (`AggregateError::BoundToOtherObject`): on a first save, on a later save, on a read and on a statements-only save. The object's identifier must be exactly `urn:uuid:<identifier>`.
2. **Uppercase UUIDs.** `item::is_uuid_v4` is the crate's one check, so this covers an aggregate's identifier, each member and the `parent_id` of an aggregate record and of a file record.
3. **Lines of another type.** A `creation`, `retention_days` or `members:` line on a type that does not have the field, whatever its value; a `library` without `retention_days`; a `virtual-collection` without `members:`. Each of these was read and then written back differently, which MD-S-015's byte-for-byte rule forbids.
4. **`set_retention_days(None)` and `set_members(Vec::new())` on another type** return the error their documentation already named. `validate` still accepts a record of another type that has neither.
5. **A second `dcterms:isPartOf` that names another parent**, added through the public statement list.
6. **A `purge_after` earlier than `deleted_at`** (`ItemError::PurgeBeforeDeletion`). Times are compared as instants: `.5` equals `.50`, and `.125` is before `.25`.
7. **A top-level line the format does not have, or has twice**, in an aggregate record and in a file record (`Malformed`). A `key: value` line must use one of the record's header keys. A map must be a namespace map (`dcterms:`, `exif:`, `schema:`, `schemaorg:` or an extension prefix such as `rico:`) or the record's own list (`import:` or `members:`). Namespace maps are unaffected.

Two parts of point 7 go beyond the words of the decision, and are named here so they can be reversed:

- **The file record.** The reviewer's finding was about the aggregate record only. The owner chose to cover the file record too. It has its own failing-first tests (`a_file_record_with_an_unknown_or_repeated_top_level_line_is_refused` and the scenario "A file record with a header field the format does not have is refused"). One existing test changed: `a_missing_header_field_or_a_broken_entry_is_refused` used to rename `original_name:` to `orig_name:` to make the field missing; that text is now refused as malformed first, so the test removes the line for the missing-field case and keeps the rename as a second assertion. Every stored-record test of the crates that depend on this one (`filesquid-api`, `filesquid-cli`, `filesquid-desktop`, `filesquid-native`, `filesquid-server`) runs in the full hook; its summary line for the head commit is in the pull request.
- **Unknown maps and repeated lines.** The decision speaks of an unknown `key: value` line. The same check also refuses a top-level map that is neither a namespace map nor the record's list (for example `Notes:`, whose indented lines were skipped), and a header key or map given twice (the first `type:` line was used and the second dropped; two `dcterms:` maps were merged into one). Both are the same loss the decision is about: text that is read without complaint and gone after the next save. This is this task's reading, not the owner's words.

A known gap that is left as it is: inside a built-in namespace map, a statement whose term the `/terms/` register refuses is still left out of the record on reading (`markdown::read_statement`, unchanged, "a refused term is not part of the record"). It predates MD-0.11 and belongs to the plain `metadata.md` codec.

## The reserved prefixes (finding 7)

Pull request 218 added the header keys of the two records to the names a namespace prefix may not take. Before it, the prefix grammar `[a-z][A-Za-z0-9_-]*` did allow `type`, `title`, `order`, `hidden`, `identifier`, `creation`, `members`, `parent_id`, `deleted_at`, `purge_after` and `retention_days`, and an owner could register a namespace through the API (`filesquid-api`, `files/statements.rs`) or the CLI. So a library made by a development build could hold such a registration, and its `namespaces.md` would now be refused when read.

No shipped library can. No release exists: the repository has no release tag and Release 0.1.0 is not closed. Nothing in the repository registers such a prefix; the one vocabulary the documents name is RiC-O, `rico`. And ADR 042 Decision 13 already rules that a library of the earlier layout is refused and created again, with no migration. No migration path was added. The orchestrator was told and raised no objection.

## TDD: the tests failed first

The first run was made with the new tests and one new error variant (`BoundToOtherObject`, so the tests compile) and none of the fixes. Paths under the repository are written `<repo>` and the system temporary directory `<tmp>`.

### `cargo test -p filesquid-metadata --features ocfl --test unit_aggregate_record --test unit_aggregate_store --test unit_item_state --locked --no-fail-fast` (before the fixes): exit 101

```text
    Finished `test` profile [unoptimized] target(s) in 0.12s
     Running tests/unit/aggregate_record.rs (target/debug/deps/unit_aggregate_record-cba32d85f38a07ba)

running 20 tests
test a_field_of_another_type_is_refused_even_when_null_or_empty ... FAILED
test a_file_record_with_half_a_deleted_state_is_refused ... ok
test a_file_record_whose_parent_and_is_part_of_disagree_is_refused ... ok
test a_file_record_is_written_as_filesquid_original_v2_with_its_item_state ... ok
test a_file_record_without_a_parent_writes_an_empty_parent_and_no_is_part_of ... ok
test a_filesquid_original_v1_record_is_reported_as_an_earlier_layout ... ok
test a_later_type_name_is_accepted_and_a_malformed_one_refused ... ok
test a_library_text_without_its_retention_line_is_refused ... FAILED
test a_virtual_collection_text_without_its_member_list_is_refused ... FAILED
test a_virtual_collection_keeps_its_members_in_order_without_duplicates ... ok
test a_library_keeps_its_creation_record_and_a_retention_of_1_to_3650_days ... ok
test an_aggregate_carries_the_same_item_state_as_a_file ... ok
test an_uppercase_uuid_is_refused_for_an_aggregate_a_parent_and_a_member ... FAILED
test an_unchanged_aggregate_record_round_trips_byte_for_byte_with_statements_and_a_body ... ok
test every_is_part_of_statement_must_name_the_parent ... FAILED
test each_built_in_type_makes_a_record_with_its_required_title ... ok
test the_setters_refuse_a_field_of_another_type_even_to_clear_it ... FAILED
test the_original_name_class_withholds_an_aggregates_title ... ok
test the_title_is_required_1_to_1024_bytes_and_not_blank ... ok
test member_100_001_of_a_virtual_collection_is_refused ... ok

failures:

---- a_field_of_another_type_is_refused_even_when_null_or_empty stdout ----

thread 'a_field_of_another_type_is_refused_even_when_null_or_empty' (2652) panicked at crates/metadata/tests/unit/aggregate_record.rs:535:5:
assertion `left == right` failed
  left: Ok(AggregateRecord { identifier: "0f3e9a52-aaaa-4bbb-8ccc-0123456789ab", kind: "folder", item: ItemState { parent_id: None, hidden: false, deleted: None, order_key: None }, creation: None, retention_days: None, members: [], statements: Record { statements: [Statement { namespace: Dcterms, term: "title", value: "Letters" }], body: "" }, title_withheld: false })
 right: Err(CreationNotAllowed)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- a_library_text_without_its_retention_line_is_refused stdout ----

thread 'a_library_text_without_its_retention_line_is_refused' (2660) panicked at crates/metadata/tests/unit/aggregate_record.rs:522:5:
assertion `left == right` failed
  left: Ok(AggregateRecord { identifier: "0f3e9a52-aaaa-4bbb-8ccc-0123456789ab", kind: "library", item: ItemState { parent_id: None, hidden: false, deleted: None, order_key: None }, creation: Some(Creation { created_at: "2026-12-11T09:00:00Z", filesquid_version: "0.1.0", filesquid_build: "abc1234", distribution: "filesquid" }), retention_days: None, members: [], statements: Record { statements: [Statement { namespace: Dcterms, term: "title", value: "My library" }], body: "" }, title_withheld: false })
 right: Err(MissingField("retention_days"))

---- a_virtual_collection_text_without_its_member_list_is_refused stdout ----

thread 'a_virtual_collection_text_without_its_member_list_is_refused' (2662) panicked at crates/metadata/tests/unit/aggregate_record.rs:509:5:
assertion `left == right` failed: it would be written back with the list, so not byte for byte
  left: Ok(AggregateRecord { identifier: "0f3e9a52-aaaa-4bbb-8ccc-0123456789ab", kind: "virtual-collection", item: ItemState { parent_id: None, hidden: false, deleted: None, order_key: None }, creation: None, retention_days: None, members: [], statements: Record { statements: [Statement { namespace: Dcterms, term: "title", value: "Favourites" }], body: "" }, title_withheld: false })
 right: Err(MissingField("members"))

---- an_uppercase_uuid_is_refused_for_an_aggregate_a_parent_and_a_member stdout ----

thread 'an_uppercase_uuid_is_refused_for_an_aggregate_a_parent_and_a_member' (2665) panicked at crates/metadata/tests/unit/aggregate_record.rs:460:5:
assertion `left == right` failed: ADR 021: the stored string is lowercase
  left: None
 right: Some(InvalidIdentifier)

---- every_is_part_of_statement_must_name_the_parent stdout ----

thread 'every_is_part_of_statement_must_name_the_parent' (2667) panicked at crates/metadata/tests/unit/aggregate_record.rs:606:5:
assertion `left == right` failed: a later statement that names another parent
  left: Ok(())
 right: Err(Item(ParentLinkDisagrees))

---- the_setters_refuse_a_field_of_another_type_even_to_clear_it stdout ----

thread 'the_setters_refuse_a_field_of_another_type_even_to_clear_it' (2670) panicked at crates/metadata/tests/unit/aggregate_record.rs:562:5:
assertion `left == right` failed
  left: Ok(())
 right: Err(RetentionNotAllowed)


failures:
    a_field_of_another_type_is_refused_even_when_null_or_empty
    a_library_text_without_its_retention_line_is_refused
    a_virtual_collection_text_without_its_member_list_is_refused
    an_uppercase_uuid_is_refused_for_an_aggregate_a_parent_and_a_member
    every_is_part_of_statement_must_name_the_parent
    the_setters_refuse_a_field_of_another_type_even_to_clear_it

test result: FAILED. 14 passed; 6 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.40s

error: test failed, to rerun pass `-p filesquid-metadata --test unit_aggregate_record`
     Running tests/unit/aggregate_store.rs (target/debug/deps/unit_aggregate_store-b0236a44c71d0a34)

running 16 tests
test a_collection_can_be_saved_where_no_record_was ... ok
test a_commit_uses_the_callers_user_and_message_and_returns_its_receipt ... ok
test a_first_save_binds_the_records_identifier_to_its_object ... FAILED
test a_concurrent_change_of_another_field_of_the_same_record_is_a_conflict ... ok
test a_concurrent_change_of_the_same_field_is_a_conflict_that_overwrites_nothing ... ok
test a_record_of_the_earlier_layout_is_reported_and_never_written_over ... ok
test a_save_cannot_change_the_identifier_and_an_aggregate_is_not_read_as_a_file ... ok
test a_save_cannot_replace_another_kind_of_record ... ok
test a_stored_record_that_names_another_object_is_refused_on_read_and_never_extended ... FAILED
test a_statements_only_save_keeps_the_aggregates_header_and_members ... ok
test an_aggregate_object_holds_only_its_record_and_is_valid_ocfl ... ok
test an_outgoing_copy_with_its_title_withheld_is_not_saved ... ok
test an_edit_made_from_a_version_that_is_no_longer_the_head_is_a_conflict ... ok
test an_edit_whose_base_head_moved_is_rebased ... ok
test moving_hiding_deleting_or_placing_a_file_writes_one_version_of_its_record ... ok
test every_change_is_exactly_one_version_and_an_unchanged_record_publishes_nothing ... ok

failures:

---- a_first_save_binds_the_records_identifier_to_its_object stdout ----

thread 'a_first_save_binds_the_records_identifier_to_its_object' (2677) panicked at crates/metadata/tests/unit/aggregate_store.rs:509:5:
None
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- a_stored_record_that_names_another_object_is_refused_on_read_and_never_extended stdout ----

thread 'a_stored_record_that_names_another_object_is_refused_on_read_and_never_extended' (2682) panicked at crates/metadata/tests/unit/aggregate_store.rs:527:5:
None


failures:
    a_first_save_binds_the_records_identifier_to_its_object
    a_stored_record_that_names_another_object_is_refused_on_read_and_never_extended

test result: FAILED. 14 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

error: test failed, to rerun pass `-p filesquid-metadata --test unit_aggregate_store`
     Running tests/unit/item_state.rs (target/debug/deps/unit_item_state-f68aa18d7d9cbe25)

running 8 tests
test a_key_between_two_neighbours_sorts_bytewise_between_them ... ok
test a_new_item_has_no_parent_is_shown_is_not_deleted_and_has_no_key ... ok
test a_parent_is_a_uuid_v4_or_empty_and_reads_as_is_part_of ... FAILED
test neighbours_that_leave_no_key_between_them_are_refused ... ok
test an_order_key_is_1_to_64_bytes_of_digits_and_ascii_letters ... ok
test siblings_are_ordered_by_key_then_name_then_identifier ... ok
test the_deleted_state_is_two_rfc_3339_utc_times_or_none ... ok
test placing_many_items_at_one_end_never_rewrites_a_neighbour ... ok

failures:

---- a_parent_is_a_uuid_v4_or_empty_and_reads_as_is_part_of stdout ----

thread 'a_parent_is_a_uuid_v4_or_empty_and_reads_as_is_part_of' (2692) panicked at crates/metadata/tests/unit/item_state.rs:44:9:
assertion `left == right` failed: 7B0C2F8E-1111-4222-8333-444455556666
  left: Ok(())
 right: Err(InvalidParentId)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    a_parent_is_a_uuid_v4_or_empty_and_reads_as_is_part_of

test result: FAILED. 7 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `-p filesquid-metadata --test unit_item_state`
error: 3 targets failed:
    `-p filesquid-metadata --test unit_aggregate_record`
    `-p filesquid-metadata --test unit_aggregate_store`
    `-p filesquid-metadata --test unit_item_state`
```

### The same command for `unit_aggregate_record` and `unit_item_state`, after the owner's two answers and before their fixes: exit 101

Only the variant `ItemError::PurgeBeforeDeletion` had been added.

```text
   Compiling filesquid-metadata v0.1.0 (<repo>/apps/filesquid/crates/metadata)
    Finished `test` profile [unoptimized] target(s) in 1.61s
     Running tests/unit/aggregate_record.rs (target/debug/deps/unit_aggregate_record-cba32d85f38a07ba)

running 23 tests
test a_field_of_another_type_is_refused_even_when_null_or_empty ... ok
test a_file_record_whose_parent_and_is_part_of_disagree_is_refused ... ok
test a_file_record_is_written_as_filesquid_original_v2_with_its_item_state ... ok
test a_file_record_with_an_unknown_or_repeated_top_level_line_is_refused ... FAILED
test a_later_type_name_is_accepted_and_a_malformed_one_refused ... ok
test a_filesquid_original_v1_record_is_reported_as_an_earlier_layout ... ok
test a_file_record_without_a_parent_writes_an_empty_parent_and_no_is_part_of ... ok
test a_library_text_without_its_retention_line_is_refused ... ok
test a_file_record_with_half_a_deleted_state_is_refused ... ok
test a_virtual_collection_keeps_its_members_in_order_without_duplicates ... ok
test a_record_whose_purge_time_precedes_its_deletion_time_is_refused_on_read ... FAILED
test a_library_keeps_its_creation_record_and_a_retention_of_1_to_3650_days ... ok
test a_virtual_collection_text_without_its_member_list_is_refused ... ok
test an_aggregate_record_with_an_unknown_or_repeated_top_level_line_is_refused ... FAILED
test an_uppercase_uuid_is_refused_for_an_aggregate_a_parent_and_a_member ... ok
test an_aggregate_carries_the_same_item_state_as_a_file ... ok
test an_unchanged_aggregate_record_round_trips_byte_for_byte_with_statements_and_a_body ... ok
test every_is_part_of_statement_must_name_the_parent ... ok
test the_setters_refuse_a_field_of_another_type_even_to_clear_it ... ok
test the_original_name_class_withholds_an_aggregates_title ... ok
test each_built_in_type_makes_a_record_with_its_required_title ... ok
test the_title_is_required_1_to_1024_bytes_and_not_blank ... ok
test member_100_001_of_a_virtual_collection_is_refused ... ok

failures:

---- a_file_record_with_an_unknown_or_repeated_top_level_line_is_refused stdout ----

thread 'a_file_record_with_an_unknown_or_repeated_top_level_line_is_refused' (5228) panicked at crates/metadata/tests/unit/aggregate_record.rs:700:9:
colour: "red": Ok(FileRecord { original_name: Raw([72, 111, 108, 105, 100, 97, 121, 32, 50, 48, 50, 51, 46, 74, 80, 71]), name_normalization: Nfc, display_name: "Holiday 2023.JPG", extension: Some("JPG"), format: None, media_type: Some("image/jpeg"), item: ItemState { parent_id: None, hidden: false, deleted: None, order_key: None }, imports: [ImportEntry { acquisition: Acquisition { recorded_at: "2026-10-20T10:00:02.250Z", started_at: "2026-10-20T10:00:00Z", finished_at: "2026-10-20T10:00:02Z", method: ApiUpload, storage: Copied, job_id: Value("job-1"), operation_id: Value("op-1"), object_id: "urn:uuid:5a1f1b2e-0000-4000-8000-000000000001", object_version: "v1", logical_path: Some("original/5a1f1b2e-0000-4000-8000-000000000001.JPG"), sha256: "6ec9c2b0eb14010746c8bce8939303b382344b296206612eb8a907a37b2b2f37", size: 6 }, source: SourceFile { original_name: Raw([72, 111, 108, 105, 100, 97, 121, 32, 50, 48, 50, 51, 46, 74, 80, 71]), name_normalization: Nfc, absolute_path: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), import_root: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), relative_path: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), reported_size: Value(6), verified_size: 6, birth_time: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), modified_time: Value("2023-08-01T12:30:00Z"), status_changed_time: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), accessed_time: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), accessed_after_read: false, date_added_time: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), owner_name: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), owner_id: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), group_name: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), group_id: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), posix_mode: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), acl: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), flags: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), link: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), os_content_type: Value(ContentType { uti: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), mime: Value("image/jpeg") }), extension: Some("JPG") }, volume: SourceVolume { name: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), uuid: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), filesystem_type: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), mount_point: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), kind: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }) }, attributes: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), host: Host { os_name: Value("macOS"), os_version: Value("15.1"), os_build: Value("24B83"), architecture: Value("aarch64"), host_name: Value("studio.local"), account: Value("pieter"), filesquid_version: "0.1.0", filesquid_build: "abc1234", distribution: "filesquid" } }], statements: Record { statements: [], body: "" }, names_withheld: false })
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- a_record_whose_purge_time_precedes_its_deletion_time_is_refused_on_read stdout ----

thread 'a_record_whose_purge_time_precedes_its_deletion_time_is_refused_on_read' (5235) panicked at crates/metadata/tests/unit/aggregate_record.rs:633:5:
assertion `left == right` failed
  left: Ok(AggregateRecord { identifier: "0f3e9a52-aaaa-4bbb-8ccc-0123456789ab", kind: "folder", item: ItemState { parent_id: None, hidden: false, deleted: Some(Deleted { deleted_at: "2026-12-11T10:00:00Z", purge_after: "2026-01-10T10:00:00Z" }), order_key: None }, creation: None, retention_days: None, members: [], statements: Record { statements: [Statement { namespace: Dcterms, term: "title", value: "Letters" }], body: "" }, title_withheld: false })
 right: Err(Item(PurgeBeforeDeletion))

---- an_aggregate_record_with_an_unknown_or_repeated_top_level_line_is_refused stdout ----

thread 'an_aggregate_record_with_an_unknown_or_repeated_top_level_line_is_refused' (5239) panicked at crates/metadata/tests/unit/aggregate_record.rs:668:9:
colour: "red": Ok(AggregateRecord { identifier: "0f3e9a52-aaaa-4bbb-8ccc-0123456789ab", kind: "folder", item: ItemState { parent_id: None, hidden: false, deleted: None, order_key: None }, creation: None, retention_days: None, members: [], statements: Record { statements: [Statement { namespace: Dcterms, term: "title", value: "Letters" }], body: "" }, title_withheld: false })


failures:
    a_file_record_with_an_unknown_or_repeated_top_level_line_is_refused
    a_record_whose_purge_time_precedes_its_deletion_time_is_refused_on_read
    an_aggregate_record_with_an_unknown_or_repeated_top_level_line_is_refused

test result: FAILED. 20 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.42s

error: test failed, to rerun pass `-p filesquid-metadata --test unit_aggregate_record`
     Running tests/unit/item_state.rs (target/debug/deps/unit_item_state-f68aa18d7d9cbe25)

running 9 tests
test a_purge_time_earlier_than_the_deletion_time_is_refused ... FAILED
test a_key_between_two_neighbours_sorts_bytewise_between_them ... ok
test a_parent_is_a_uuid_v4_or_empty_and_reads_as_is_part_of ... ok
test an_order_key_is_1_to_64_bytes_of_digits_and_ascii_letters ... ok
test neighbours_that_leave_no_key_between_them_are_refused ... ok
test a_new_item_has_no_parent_is_shown_is_not_deleted_and_has_no_key ... ok
test siblings_are_ordered_by_key_then_name_then_identifier ... ok
test the_deleted_state_is_two_rfc_3339_utc_times_or_none ... ok
test placing_many_items_at_one_end_never_rewrites_a_neighbour ... ok

failures:

---- a_purge_time_earlier_than_the_deletion_time_is_refused stdout ----

thread 'a_purge_time_earlier_than_the_deletion_time_is_refused' (5252) panicked at crates/metadata/tests/unit/item_state.rs:205:5:
assertion `left == right` failed: an item cannot be purged before it was deleted
  left: Ok(())
 right: Err(PurgeBeforeDeletion)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    a_purge_time_earlier_than_the_deletion_time_is_refused

test result: FAILED. 8 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `-p filesquid-metadata --test unit_item_state`
error: 2 targets failed:
    `-p filesquid-metadata --test unit_aggregate_record`
    `-p filesquid-metadata --test unit_item_state`
```

### Review round 1 on pull request 221, before its fixes: exit 101

`cargo test -p filesquid-metadata --features ocfl --test unit_aggregate_record --test unit_aggregate_store --locked --no-fail-fast`, with the three tests of round 1 and none of its fixes.

```text
   Compiling filesquid-metadata v0.1.0 (<repo>/apps/filesquid/crates/metadata)
    Finished `test` profile [unoptimized] target(s) in 2.68s
     Running tests/unit/aggregate_record.rs (target/debug/deps/unit_aggregate_record-cba32d85f38a07ba)

running 25 tests
test a_field_of_another_type_is_refused_even_when_null_or_empty ... ok
test a_file_record_whose_parent_and_is_part_of_disagree_is_refused ... ok
test a_file_record_is_written_as_filesquid_original_v2_with_its_item_state ... ok
test a_file_record_with_half_a_deleted_state_is_refused ... ok
test a_filesquid_original_v1_record_is_reported_as_an_earlier_layout ... ok
test a_file_record_without_a_parent_writes_an_empty_parent_and_no_is_part_of ... ok
test a_file_record_with_an_unknown_or_repeated_top_level_line_is_refused ... ok
test a_later_type_name_is_accepted_and_a_malformed_one_refused ... ok
test a_library_text_without_its_retention_line_is_refused ... ok
test a_record_whose_purge_time_precedes_its_deletion_time_is_refused_on_read ... ok
test a_text_that_gives_is_part_of_twice_is_refused_whichever_comes_last ... FAILED
test a_library_keeps_its_creation_record_and_a_retention_of_1_to_3650_days ... ok
test a_virtual_collection_keeps_its_members_in_order_without_duplicates ... ok
test a_virtual_collection_text_without_its_member_list_is_refused ... ok
test an_aggregate_carries_the_same_item_state_as_a_file ... ok
test an_aggregate_record_with_an_unknown_or_repeated_top_level_line_is_refused ... ok
test an_uppercase_uuid_is_refused_for_an_aggregate_a_parent_and_a_member ... ok
test an_unchanged_aggregate_record_round_trips_byte_for_byte_with_statements_and_a_body ... ok
test every_is_part_of_statement_must_name_the_parent ... ok
test each_built_in_type_makes_a_record_with_its_required_title ... ok
test the_setters_refuse_a_field_of_another_type_even_to_clear_it ... ok
test the_original_name_class_withholds_an_aggregates_title ... ok
test the_title_is_required_1_to_1024_bytes_and_not_blank ... ok
test the_two_spellings_of_the_schema_org_map_are_one_map ... FAILED
test member_100_001_of_a_virtual_collection_is_refused ... ok

failures:

---- a_text_that_gives_is_part_of_twice_is_refused_whichever_comes_last stdout ----

thread 'a_text_that_gives_is_part_of_twice_is_refused_whichever_comes_last' (28358) panicked at crates/metadata/tests/unit/aggregate_record.rs:747:9:
  isPartOf: "urn:uuid:99999999-9999-4999-8999-999999999999"
  isPartOf: "urn:uuid:7b0c2f8e-1111-4222-8333-444455556666"
: Ok(AggregateRecord { identifier: "0f3e9a52-aaaa-4bbb-8ccc-0123456789ab", kind: "folder", item: ItemState { parent_id: Some("7b0c2f8e-1111-4222-8333-444455556666"), hidden: false, deleted: None, order_key: None }, creation: None, retention_days: None, members: [], statements: Record { statements: [Statement { namespace: Dcterms, term: "title", value: "Letters" }], body: "" }, title_withheld: false })
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- the_two_spellings_of_the_schema_org_map_are_one_map stdout ----

thread 'the_two_spellings_of_the_schema_org_map_are_one_map' (28371) panicked at crates/metadata/tests/unit/aggregate_record.rs:775:5:
one would overwrite the other: Ok(FileRecord { original_name: Raw([72, 111, 108, 105, 100, 97, 121, 32, 50, 48, 50, 51, 46, 74, 80, 71]), name_normalization: Nfc, display_name: "Holiday 2023.JPG", extension: Some("JPG"), format: None, media_type: Some("image/jpeg"), item: ItemState { parent_id: None, hidden: false, deleted: None, order_key: None }, imports: [ImportEntry { acquisition: Acquisition { recorded_at: "2026-10-20T10:00:02.250Z", started_at: "2026-10-20T10:00:00Z", finished_at: "2026-10-20T10:00:02Z", method: ApiUpload, storage: Copied, job_id: Value("job-1"), operation_id: Value("op-1"), object_id: "urn:uuid:5a1f1b2e-0000-4000-8000-000000000001", object_version: "v1", logical_path: Some("original/5a1f1b2e-0000-4000-8000-000000000001.JPG"), sha256: "6ec9c2b0eb14010746c8bce8939303b382344b296206612eb8a907a37b2b2f37", size: 6 }, source: SourceFile { original_name: Raw([72, 111, 108, 105, 100, 97, 121, 32, 50, 48, 50, 51, 46, 74, 80, 71]), name_normalization: Nfc, absolute_path: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), import_root: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), relative_path: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), reported_size: Value(6), verified_size: 6, birth_time: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), modified_time: Value("2023-08-01T12:30:00Z"), status_changed_time: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), accessed_time: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), accessed_after_read: false, date_added_time: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), owner_name: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), owner_id: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), group_name: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), group_id: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), posix_mode: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), acl: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), flags: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), link: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), os_content_type: Value(ContentType { uti: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), mime: Value("image/jpeg") }), extension: Some("JPG") }, volume: SourceVolume { name: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), uuid: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), filesystem_type: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), mount_point: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), kind: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }) }, attributes: Unavailable(Unavailable { unavailable: NotProvidedByUpload, detail: None }), host: Host { os_name: Value("macOS"), os_version: Value("15.1"), os_build: Value("24B83"), architecture: Value("aarch64"), host_name: Value("studio.local"), account: Value("pieter"), filesquid_version: "0.1.0", filesquid_build: "abc1234", distribution: "filesquid" } }], statements: Record { statements: [Statement { namespace: SchemaOrg, term: "keywords", value: "quay" }], body: "" }, names_withheld: false })


failures:
    a_text_that_gives_is_part_of_twice_is_refused_whichever_comes_last
    the_two_spellings_of_the_schema_org_map_are_one_map

test result: FAILED. 23 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.46s

error: test failed, to rerun pass `-p filesquid-metadata --test unit_aggregate_record`
     Running tests/unit/aggregate_store.rs (target/debug/deps/unit_aggregate_store-b0236a44c71d0a34)

running 16 tests
test a_commit_uses_the_callers_user_and_message_and_returns_its_receipt ... ok
test a_collection_can_be_saved_where_no_record_was ... ok
test a_concurrent_change_of_the_same_field_is_a_conflict_that_overwrites_nothing ... ok
test a_concurrent_change_of_another_field_of_the_same_record_is_a_conflict ... ok
test a_first_save_binds_the_records_identifier_to_its_object ... ok
test a_save_cannot_change_the_identifier_and_an_aggregate_is_not_read_as_a_file ... ok
test a_save_cannot_replace_another_kind_of_record ... ok
test a_record_of_the_earlier_layout_is_reported_and_never_written_over ... ok
test a_stored_record_that_names_another_object_is_refused_on_read_and_never_extended ... FAILED
test an_aggregate_object_holds_only_its_record_and_is_valid_ocfl ... ok
test a_statements_only_save_keeps_the_aggregates_header_and_members ... ok
test an_outgoing_copy_with_its_title_withheld_is_not_saved ... ok
test an_edit_whose_base_head_moved_is_rebased ... ok
test an_edit_made_from_a_version_that_is_no_longer_the_head_is_a_conflict ... ok
test moving_hiding_deleting_or_placing_a_file_writes_one_version_of_its_record ... ok
test every_change_is_exactly_one_version_and_an_unchanged_record_publishes_nothing ... ok

failures:

---- a_stored_record_that_names_another_object_is_refused_on_read_and_never_extended stdout ----

thread 'a_stored_record_that_names_another_object_is_refused_on_read_and_never_extended' (28382) panicked at crates/metadata/tests/unit/aggregate_store.rs:536:5:
the statements-only read checks it too: None
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    a_stored_record_that_names_another_object_is_refused_on_read_and_never_extended

test result: FAILED. 15 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

error: test failed, to rerun pass `-p filesquid-metadata --test unit_aggregate_store`
error: 2 targets failed:
    `-p filesquid-metadata --test unit_aggregate_record`
    `-p filesquid-metadata --test unit_aggregate_store`
```

### Review round 2, before its fix: exit 101

`cargo test -p filesquid-metadata --features ocfl --test unit_aggregate_store --locked --no-fail-fast`, with the test of round 2 and not its fix.

```text
   Compiling filesquid-metadata v0.1.0 (<repo>/apps/filesquid/crates/metadata)
    Finished `test` profile [unoptimized] target(s) in 2.28s
     Running tests/unit/aggregate_store.rs (target/debug/deps/unit_aggregate_store-b0236a44c71d0a34)

running 17 tests
test a_commit_uses_the_callers_user_and_message_and_returns_its_receipt ... ok
test a_collection_can_be_saved_where_no_record_was ... ok
test a_concurrent_change_of_the_same_field_is_a_conflict_that_overwrites_nothing ... ok
test a_concurrent_change_of_another_field_of_the_same_record_is_a_conflict ... ok
test a_first_save_binds_the_records_identifier_to_its_object ... ok
test a_save_cannot_change_the_identifier_and_an_aggregate_is_not_read_as_a_file ... ok
test a_save_cannot_replace_another_kind_of_record ... ok
test a_statements_only_read_reports_a_malformed_aggregate_record ... FAILED
test a_record_of_the_earlier_layout_is_reported_and_never_written_over ... ok
test a_stored_record_that_names_another_object_is_refused_on_read_and_never_extended ... ok
test an_aggregate_object_holds_only_its_record_and_is_valid_ocfl ... ok
test a_statements_only_save_keeps_the_aggregates_header_and_members ... ok
test an_outgoing_copy_with_its_title_withheld_is_not_saved ... ok
test an_edit_made_from_a_version_that_is_no_longer_the_head_is_a_conflict ... ok
test an_edit_whose_base_head_moved_is_rebased ... ok
test moving_hiding_deleting_or_placing_a_file_writes_one_version_of_its_record ... ok
test every_change_is_exactly_one_version_and_an_unchanged_record_publishes_nothing ... ok

failures:

---- a_statements_only_read_reports_a_malformed_aggregate_record stdout ----

thread 'a_statements_only_read_reports_a_malformed_aggregate_record' (1497) panicked at crates/metadata/tests/unit/aggregate_store.rs:590:5:
not read as if it were a plain metadata.md: None
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    a_statements_only_read_reports_a_malformed_aggregate_record

test result: FAILED. 16 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

error: test failed, to rerun pass `-p filesquid-metadata --test unit_aggregate_store`
error: 1 target failed:
    `-p filesquid-metadata --test unit_aggregate_store`
```

### Review round 3, before its fix: exit 101

The same command as round 2, with the test of round 3 and not its fix.

```text
   Compiling filesquid-metadata v0.1.0 (<repo>/apps/filesquid/crates/metadata)
    Finished `test` profile [unoptimized] target(s) in 2.26s
     Running tests/unit/aggregate_store.rs (target/debug/deps/unit_aggregate_store-b0236a44c71d0a34)

running 18 tests
test a_commit_uses_the_callers_user_and_message_and_returns_its_receipt ... ok
test a_collection_can_be_saved_where_no_record_was ... ok
test a_concurrent_change_of_the_same_field_is_a_conflict_that_overwrites_nothing ... ok
test a_first_save_binds_the_records_identifier_to_its_object ... ok
test a_concurrent_change_of_another_field_of_the_same_record_is_a_conflict ... ok
test a_save_cannot_change_the_identifier_and_an_aggregate_is_not_read_as_a_file ... ok
test a_save_cannot_replace_another_kind_of_record ... ok
test a_record_of_the_earlier_layout_is_reported_and_never_written_over ... ok
test an_aggregate_object_holds_only_its_record_and_is_valid_ocfl ... ok
test a_stored_record_that_names_another_object_is_refused_on_read_and_never_extended ... ok
test an_aggregate_record_whose_front_matter_is_not_closed_is_reported_not_read_as_empty ... FAILED
test a_statements_only_save_keeps_the_aggregates_header_and_members ... ok
test a_statements_only_read_reports_a_malformed_aggregate_record ... ok
test an_outgoing_copy_with_its_title_withheld_is_not_saved ... ok
test an_edit_made_from_a_version_that_is_no_longer_the_head_is_a_conflict ... ok
test an_edit_whose_base_head_moved_is_rebased ... ok
test every_change_is_exactly_one_version_and_an_unchanged_record_publishes_nothing ... ok
test moving_hiding_deleting_or_placing_a_file_writes_one_version_of_its_record ... ok

failures:

---- an_aggregate_record_whose_front_matter_is_not_closed_is_reported_not_read_as_empty stdout ----

thread 'an_aggregate_record_whose_front_matter_is_not_closed_is_reported_not_read_as_empty' (9019) panicked at crates/metadata/tests/unit/aggregate_store.rs:620:5:
assertion `left == right` failed
  left: Err(UnsupportedSchema)
 right: Err(Malformed("the front matter of an aggregate record is not closed"))
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    an_aggregate_record_whose_front_matter_is_not_closed_is_reported_not_read_as_empty

test result: FAILED. 17 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

error: test failed, to rerun pass `-p filesquid-metadata --test unit_aggregate_store`
error: 1 target failed:
    `-p filesquid-metadata --test unit_aggregate_store`
```

### The classification follow-up, before its fix: exit 101

`cargo test -p filesquid-metadata --features ocfl --test unit_aggregate_store --locked --no-fail-fast`, with the two tests of the follow-up and not its fix. The second test, of the texts that are not aggregate records, passed already: it records the classification and changed nothing.

```text
   Compiling filesquid-metadata v0.1.0 (<repo>/apps/filesquid/crates/metadata)
    Finished `test` profile [unoptimized] target(s) in 2.37s
     Running tests/unit/aggregate_store.rs (target/debug/deps/unit_aggregate_store-b0236a44c71d0a34)

running 20 tests
test a_commit_uses_the_callers_user_and_message_and_returns_its_receipt ... ok
test a_collection_can_be_saved_where_no_record_was ... ok
test a_first_save_binds_the_records_identifier_to_its_object ... ok
test a_concurrent_change_of_another_field_of_the_same_record_is_a_conflict ... ok
test a_concurrent_change_of_the_same_field_is_a_conflict_that_overwrites_nothing ... ok
test a_save_cannot_replace_another_kind_of_record ... ok
test a_save_cannot_change_the_identifier_and_an_aggregate_is_not_read_as_a_file ... ok
test a_statements_only_read_reports_a_malformed_aggregate_record ... ok
test a_stored_record_that_names_another_object_is_refused_on_read_and_never_extended ... ok
test a_statements_only_save_keeps_the_aggregates_header_and_members ... ok
test a_record_of_the_earlier_layout_is_reported_and_never_written_over ... ok
test a_text_that_does_not_name_the_aggregate_schema_in_its_front_matter_is_not_an_aggregate_record ... ok
test an_aggregate_object_holds_only_its_record_and_is_valid_ocfl ... ok
test an_aggregate_record_with_carriage_returns_or_a_byte_order_mark_is_not_read_as_plain ... FAILED
test an_aggregate_record_whose_front_matter_is_not_closed_is_reported_not_read_as_empty ... ok
test an_outgoing_copy_with_its_title_withheld_is_not_saved ... ok
test an_edit_made_from_a_version_that_is_no_longer_the_head_is_a_conflict ... ok
test an_edit_whose_base_head_moved_is_rebased ... ok
test moving_hiding_deleting_or_placing_a_file_writes_one_version_of_its_record ... ok
test every_change_is_exactly_one_version_and_an_unchanged_record_publishes_nothing ... ok

failures:

---- an_aggregate_record_with_carriage_returns_or_a_byte_order_mark_is_not_read_as_plain stdout ----

thread 'an_aggregate_record_with_carriage_returns_or_a_byte_order_mark_is_not_read_as_plain' (17884) panicked at crates/metadata/tests/unit/aggregate_store.rs:653:9:
CRLF: Err(UnsupportedSchema)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    an_aggregate_record_with_carriage_returns_or_a_byte_order_mark_is_not_read_as_plain

test result: FAILED. 19 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

error: test failed, to rerun pass `-p filesquid-metadata --test unit_aggregate_store`
error: 1 target failed:
    `-p filesquid-metadata --test unit_aggregate_store`
```

### The four near misses, before their fix: exit 101

The same command, with the test of the four cases and not their fix.

```text
   Compiling filesquid-metadata v0.1.0 (<repo>/apps/filesquid/crates/metadata)
    Finished `test` profile [unoptimized] target(s) in 2.14s
     Running tests/unit/aggregate_store.rs (target/debug/deps/unit_aggregate_store-b0236a44c71d0a34)

running 21 tests
test a_commit_uses_the_callers_user_and_message_and_returns_its_receipt ... ok
test a_collection_can_be_saved_where_no_record_was ... ok
test a_concurrent_change_of_another_field_of_the_same_record_is_a_conflict ... ok
test a_concurrent_change_of_the_same_field_is_a_conflict_that_overwrites_nothing ... ok
test a_near_miss_of_an_aggregate_record_is_malformed_and_never_read_as_another_record ... FAILED
test a_first_save_binds_the_records_identifier_to_its_object ... ok
test a_save_cannot_replace_another_kind_of_record ... ok
test a_save_cannot_change_the_identifier_and_an_aggregate_is_not_read_as_a_file ... ok
test a_record_of_the_earlier_layout_is_reported_and_never_written_over ... ok
test a_text_that_does_not_name_the_aggregate_schema_in_its_front_matter_is_not_an_aggregate_record ... ok
test a_statements_only_read_reports_a_malformed_aggregate_record ... ok
test a_statements_only_save_keeps_the_aggregates_header_and_members ... ok
test a_stored_record_that_names_another_object_is_refused_on_read_and_never_extended ... ok
test an_aggregate_record_whose_front_matter_is_not_closed_is_reported_not_read_as_empty ... ok
test an_aggregate_object_holds_only_its_record_and_is_valid_ocfl ... ok
test an_aggregate_record_with_carriage_returns_or_a_byte_order_mark_is_not_read_as_plain ... ok
test an_outgoing_copy_with_its_title_withheld_is_not_saved ... ok
test an_edit_whose_base_head_moved_is_rebased ... ok
test an_edit_made_from_a_version_that_is_no_longer_the_head_is_a_conflict ... ok
test moving_hiding_deleting_or_placing_a_file_writes_one_version_of_its_record ... ok
test every_change_is_exactly_one_version_and_an_unchanged_record_publishes_nothing ... ok

failures:

---- a_near_miss_of_an_aggregate_record_is_malformed_and_never_read_as_another_record stdout ----

thread 'a_near_miss_of_an_aggregate_record_is_malformed_and_never_read_as_another_record' (2034) panicked at crates/metadata/tests/unit/aggregate_store.rs:738:9:
white space after the schema line: Ok(AggregateRecord { identifier: "0f3e9a52-aaaa-4bbb-8ccc-0123456789ab", kind: "folder", item: ItemState { parent_id: None, hidden: false, deleted: None, order_key: None }, creation: None, retention_days: None, members: [], statements: Record { statements: [Statement { namespace: Dcterms, term: "title", value: "Letters" }], body: "" }, title_withheld: false })
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    a_near_miss_of_an_aggregate_record_is_malformed_and_never_read_as_another_record

test result: FAILED. 20 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

error: test failed, to rerun pass `-p filesquid-metadata --test unit_aggregate_store`
error: 1 target failed:
    `-p filesquid-metadata --test unit_aggregate_store`
```

### Review of the classification follow-up, before its fixes: exit 101

The same command, with five more texts in the near-miss test and none of the fixes. The run stops at the first text that is not refused; the byte order mark after white space failed in the same way in the run before it.

```text
   Compiling filesquid-metadata v0.1.0 (<repo>/apps/filesquid/crates/metadata)
    Finished `test` profile [unoptimized] target(s) in 0.68s
     Running tests/unit/aggregate_store.rs (target/debug/deps/unit_aggregate_store-b0236a44c71d0a34)

running 21 tests
test a_commit_uses_the_callers_user_and_message_and_returns_its_receipt ... ok
test a_collection_can_be_saved_where_no_record_was ... ok
test a_first_save_binds_the_records_identifier_to_its_object ... ok
test a_concurrent_change_of_another_field_of_the_same_record_is_a_conflict ... ok
test a_concurrent_change_of_the_same_field_is_a_conflict_that_overwrites_nothing ... ok
test a_record_of_the_earlier_layout_is_reported_and_never_written_over ... ok
test a_save_cannot_change_the_identifier_and_an_aggregate_is_not_read_as_a_file ... ok
test a_save_cannot_replace_another_kind_of_record ... ok
test a_stored_record_that_names_another_object_is_refused_on_read_and_never_extended ... ok
test a_statements_only_save_keeps_the_aggregates_header_and_members ... ok
test a_text_that_does_not_name_the_aggregate_schema_in_its_front_matter_is_not_an_aggregate_record ... ok
test a_statements_only_read_reports_a_malformed_aggregate_record ... ok
test an_aggregate_object_holds_only_its_record_and_is_valid_ocfl ... ok
test an_aggregate_record_whose_front_matter_is_not_closed_is_reported_not_read_as_empty ... ok
test an_aggregate_record_with_carriage_returns_or_a_byte_order_mark_is_not_read_as_plain ... ok
test an_edit_made_from_a_version_that_is_no_longer_the_head_is_a_conflict ... ok
test an_outgoing_copy_with_its_title_withheld_is_not_saved ... ok
test an_edit_whose_base_head_moved_is_rebased ... ok
test a_near_miss_of_an_aggregate_record_is_malformed_and_never_read_as_another_record ... FAILED
test moving_hiding_deleting_or_placing_a_file_writes_one_version_of_its_record ... ok
test every_change_is_exactly_one_version_and_an_unchanged_record_publishes_nothing ... ok

failures:

---- a_near_miss_of_an_aggregate_record_is_malformed_and_never_read_as_another_record stdout ----

thread 'a_near_miss_of_an_aggregate_record_is_malformed_and_never_read_as_another_record' (6487) panicked at crates/metadata/tests/unit/aggregate_store.rs:758:9:
a line of four hyphens between two lines before the schema line: Err(UnsupportedSchema)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    a_near_miss_of_an_aggregate_record_is_malformed_and_never_read_as_another_record

test result: FAILED. 20 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

error: test failed, to rerun pass `-p filesquid-metadata --test unit_aggregate_store`
error: 1 target failed:
    `-p filesquid-metadata --test unit_aggregate_store`
```

## Test runs after the fixes

The output below is that of the head of branch `fix/md-0.11-aggregate-classification`.

All commands run from `apps/filesquid/` through `cargo_locked` ([shared Cargo target](../../../../../../.agents/rules/local-verification.md#shared-cargo-target)).

### `cargo test -p filesquid-metadata --all-features --locked --no-fail-fast`: exit 0

19 `test result: ok` lines. The scenarios: 88, of which 87 passed and 1 was skipped. The skipped one is "the filesquid-ocfl file browser with a selected file", which has no step on `main` either and is not part of this task.

```text
   Compiling filesquid-metadata v0.1.0 (<repo>/apps/filesquid/crates/metadata)
    Finished `test` profile [unoptimized] target(s) in 5.24s
     Running unittests src/lib.rs (target/debug/deps/filesquid_metadata-64e45866c6c55722)

running 3 tests
test tests::accrual_is_rejected_on_file ... ok
test tests::title_is_allowed ... ok
test tests::name_is_unknown ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/features.rs (target/debug/deps/features-ecabb71ca5fc2c98)
Feature: Reusable filesquid-metadata engine
  Scenario: Core API is namespaced metadata
fsquid metadata — metadata CRUD (via filesquid-ocfl)

Usage:
  fsquid <command> [args] [--object <dir>] [--id <object-id>]
  fsquid metadata <command> [args] [--object <dir>] [--id <object-id>]

Commands:
  extract <file>          Extract EXIF/ID3/XMP from a media file into metadata.md
  extract --file <logical-path>
                          Extract from a logical file of the object
  get [prefix:term]       Print populated statements (or one CURIE)
  set <prefix:term> <val> Set a statement and commit metadata.md
  export csv|xmp|json <path>  Write CSV, XMP or JSON sidecar interchange
  import csv|xmp|json <path>  Read CSV, XMP or JSON sidecar into metadata.md
  validate [prefix:term]  Check a term against the /terms/ register and the
                          namespace registry, or, without a term, every
                          statement of metadata.md; names each unregistered
                          prefix (always run as `fsquid metadata validate`)
  namespace register <prefix> <iri> [--terms a,b,...] [--custom]
                          Register an extension namespace (optional term
                          list) or, with --custom, declare a custom namespace
                          of free keys
  namespace list          Print the registered namespaces
  help                    Show this help

--object is an OCFL object directory (default `.`). --id names the object:
required to create one in a directory without an object, and checked
against an existing object's identifier.

--registry is the OCFL object directory that keeps the namespace registry
(namespaces.md); without it, the registry is the one in --object.
dcterms:, dc:, schema: and exif: are built in and cannot be registered.

JSON sidecars also take --file <logical-path>: the logical file of the
object's head whose SHA-256 digest binds the sidecar with the object
identifier. Import rejects a sidecar whose identifier or digest differs.

Canonical store: metadata.md (YAML front matter + Markdown body), a logical
file of the OCFL object. Each edit commits a new OCFL version; earlier
versions are never modified.
   ✔  When I inspect the filesquid-metadata public API
exported json to <tmp>/filesquid-metadata-features-6952-4.json
exported json to <tmp>/filesquid-metadata-features-6952-5.json
exported json to <tmp>/filesquid-metadata-features-6952-6.json
lido:title: namespace prefix lido is not registered
imported json from <tmp>/filesquid-metadata-features-6952-5.json: committed v2
   ✔  Then dcterms register and statement operations should be available
rico:title is a valid term
   ✔  And FileSquid catalog, recipe, C2PA, and collection-snapshot types should be absent
exported json to <tmp>/filesquid-metadata-features-6952-12.json
  Scenario: Unknown dcterms local names are rejected
   ✔  When I author dcterms:name on a file
   ✔  Then the write should be rejected
  Scenario: Accrual terms are rejected on a file
   ✔  When I author dcterms:accrualMethod on a file
   ✔  Then the write should be rejected
  Scenario: Canonical store is metadata.md
   ✔  When I set dcterms:title Harbour on an object
   ✔  Then metadata.md YAML front matter should contain dcterms title Harbour
   ✔  And catalogs should be rebuildable from that file
  Scenario: Each metadata edit is a new OCFL version
   ✔  Given an OCFL object with a logical file and dcterms:title Harbour
   ✔  When I set dcterms:title Dawn through the ocfl store
   ✔  Then the object should have a new version whose metadata.md holds dcterms title Dawn
   ✔  And the earlier versions should be unchanged
   ✔  And the object should pass the OCFL validator
  Scenario: An unchanged record publishes no version
   ✔  Given an OCFL object with a logical file and dcterms:title Harbour
   ✔  When I set dcterms:title Harbour through the ocfl store
   ✔  Then no version should be published
  Scenario: A caller's commit options go into the same OCFL version
   ✔  When I commit a metadata edit with a version user, an operation message and a version-bound record
   ✔  Then the edit should publish one version carrying that user, that message and the record
  Scenario: A file's one record lives beside its stored original in the same version
   ✔  When I import a file named "Holiday 2023.JPG" into an OCFL object
   ✔  Then the version should hold the stored original and its per-file metadata record
   ✔  And the object should hold no metadata.md
   ✔  And the imported object should pass the OCFL validator
  Scenario: The record opens with the original name, display name, extension, format and media type
   ✔  When I import a file named "Holiday 2023.JPG" into an OCFL object
   ✔  Then the record should open with the schema identifier and the original name Holiday 2023.JPG
   ✔  And the display name should be the original name
   ✔  And the extension, format and media type should be recorded
  Scenario: A re-import appends an entry in a new OCFL version
   ✔  When I import a file named "Holiday 2023.JPG" into an OCFL object
   ✔  And I import the same file again
   ✔  Then the object should have a new version with two import entries
   ✔  And the first version should be unchanged
  Scenario: A save that changes an import entry is refused
   ✔  When I import a file named "Holiday 2023.JPG" into an OCFL object
   ✔  And I save the record with a changed import entry
   ✔  Then the save should be refused for changing an import entry
   ✔  And the object's versions should be unchanged
  Scenario: A save that removes an import entry is refused
   ✔  When I import a file named "Holiday 2023.JPG" into an OCFL object
   ✔  And I import the same file again
   ✔  And I save the record with only the first import entry
   ✔  Then the save should be refused for removing an import entry
  Scenario: A save that changes the original file name is refused
   ✔  When I import a file named "Holiday 2023.JPG" into an OCFL object
   ✔  And I save the record with another original name
   ✔  Then the save should be refused for changing the original name
   ✔  And the object's versions should be unchanged
  Scenario: A rename changes only the display name
   ✔  When I import a file named "Holiday 2023.JPG" into an OCFL object
   ✔  And I rename the file to "Harbour.jpg"
   ✔  Then the display name should be Harbour.jpg and the original name Holiday 2023.JPG
   ✔  And the import entries should be unchanged
  Scenario: A statements edit keeps the header and the import section
   ✔  When I import a file named "Holiday 2023.JPG" into an OCFL object
   ✔  And I set dcterms:title Harbour on the file's record
   ✔  Then the record should hold dcterms title Harbour and still hold its original name and import entry
  Scenario: An import commit checks the version its entry cites
   ✔  When I import a file named "Holiday 2023.JPG" into an OCFL object
   ✔  And another writer commits a version before I import the same file again citing v2
   ✔  Then the re-import should be refused as a retryable conflict
   ✔  And the object should hold only the other writer's new version
   ✔  And a retry citing v3 should append the entry in v3
  Scenario: A statements edit still rebases over another writer's version
   ✔  When I import a file named "Holiday 2023.JPG" into an OCFL object
   ✔  And another writer commits a version while I set dcterms:title Harbour on the file's record
   ✔  Then the edit should be published as v3 on top of the other writer's version
  Scenario: The original file name is withheld from an outgoing copy by default
   ✔  When I import a file named "Holiday 2023.JPG" into an OCFL object
   ✔  And I make the outgoing copy of its record with every identity class
   ✔  Then its original name, display name and every source name should be withheld by policy
   ✔  And the store should refuse to save that copy
  Scenario: Use original filename keeps the names in the outgoing copy
   ✔  When I import a file named "Holiday 2023.JPG" into an OCFL object
   ✔  And I make the outgoing copy of its record with every identity class except the original name
   ✔  Then its original name, display name and source name should be Holiday 2023.JPG
  Scenario: A source size that differs from the verified size fails the import
   ✔  When I import a file whose reported size differs from the verified size
   ✔  Then the import should be rejected for the size mismatch
   ✔  And nothing should be published
  Scenario: Names and values that are not UTF-8 round-trip as base64
   ✔  When I import a file whose name and extended attribute are not UTF-8
   ✔  Then the record should store them as base64 marked with encoding base64
   ✔  And they should read back byte for byte
  Scenario: Every missing fact is listed as unavailable with a reason
   ✔  When I import a file through an upload that provides only a name, size, time and media type
   ✔  Then every other source, volume and attribute fact should be unavailable with the reason not provided by upload
  Scenario: Attribute inspection stops at 256 names and 1 MiB and marks what it cut
   ✔  When I inspect 300 extended attributes of 8 KiB each
   ✔  Then at most 256 names should be kept and the entry marked truncated with 300 names enumerated
   ✔  And at most 1 MiB of value bytes should be recorded as read
   ✔  And every value cut by the budget should have an incomplete digest
   ✔  And a re-import should get its own budget of 256 names and 1 MiB
  Scenario: A value over 64 KiB is kept as size and SHA-256 only
   ✔  When I inspect an extended attribute of 70000 bytes
   ✔  Then the record should hold its size and SHA-256 and not the value
  Scenario: The read projection omits paths, host and account
   ✔  When I import a file with a full set of source facts and read its projection
   ✔  Then the projection should show the original name, relative path, volume name and OCFL object
   ✔  And it should not show the absolute path, the import root, the host name or any account
  Scenario: The outgoing policy scrubs the identity fields
   ✔  When I scrub every identity class of a full import entry
   ✔  Then no path, account, host name, numeric ID, origin URL, quarantine agent or Finder comment should remain
   ✔  And each removed fact should be listed as withheld by policy
  Scenario: The import record builds for the browser without filesystem access
   ✔  When I inspect the import record modules
   ✔  Then they should use no filesystem, path or environment access
  Scenario: A head without its version inventory stays refused
   ✔  Given an OCFL object whose head has no version inventory
   ✔  When I set dcterms:title Dawn through the ocfl store
   ✔  Then the edit should be refused for the missing version inventory
   ✔  And no version should be published
   ✔  And the missing version inventory should not be repaired
  Scenario: Persistence is pluggable and filesquid-ocfl is optional
   ✔  When I inspect filesquid-metadata library dependencies
   ✔  Then filesquid-ocfl should be an optional dependency outside the default features
   ✔  And axum, tauri, libvips, and filesquid-core should be absent
  Scenario: CLI is the stand-alone UI
   ✔  When I ask the metadata command runner for help
   ✔  Then I should see extract, get, set, export, import, and validate
  Scenario: CSV headers are prefix:term
   ✔  When I import a CSV with headers id,dcterms:title,dcterms:name
   ✔  Then dcterms:name should be rejected
  Scenario: Interchange excludes MODS and SQL
   ✔  When I inspect filesquid-metadata interchange
   ✔  Then CSV, JSON sidecar, XMP sidecar, and embedded extract should be available
   ✔  And MODS and SQL should be absent
  Scenario: JSON sidecar binds statements to the object and file digest
   ✔  Given an OCFL object with a logical file and dcterms:title Harbour
   ✔  When I export the object's JSON sidecar
   ✔  Then the sidecar should be one UTF-8 JSON document for that object
   ✔  And it should carry the object identifier and the SHA-256 digest of the file
   ✔  And each statement should have a namespace, term, and value
  Scenario: JSON sidecar export then import reproduces the statements
   ✔  Given an OCFL object with a logical file and dcterms:title Harbour
   ✔  When I export the object's JSON sidecar
   ✔  And I import that sidecar into an empty object holding the same file
   ✔  Then the imported metadata.md should hold the same statements
  Scenario: JSON sidecar import rejects a digest mismatch
   ✔  Given an OCFL object with a logical file and dcterms:title Harbour
   ✔  When I export the object's JSON sidecar
   ✔  And I import that sidecar into an object whose file has different bytes
   ✔  Then the import should be rejected for a digest mismatch
   ✔  And that object's metadata.md should be unchanged
  Scenario: JSON sidecar import applies the /terms/ register
   ✔  When I import a JSON sidecar holding dcterms:name
   ✔  Then the JSON import should be rejected
  Scenario: JSON sidecar import rejects an unregistered namespace
   ✔  When I import a JSON sidecar holding rico:title
   ✔  Then the JSON import should be rejected naming the prefix rico
  Scenario: A distribution registers an extension namespace and authors a statement in it
   ✔  Given the namespace rico is registered with a term list
   ✔  When I author rico:title "Fonds 12" on a file
   ✔  Then metadata.md should hold rico title "Fonds 12" in its own map
   ✔  And no dcterms statement should be written
  Scenario: An owner declares a custom namespace of free keys
   ✔  Given the owner declares the custom namespace mine
   ✔  When I author mine:shelf_mark "B-7" on a file
   ✔  Then metadata.md should hold mine shelf_mark "B-7" in its own map
  Scenario Outline: A registration cannot redefine a built-in namespace
   ✔  When I register the namespace dcterms
   ✔  Then the registration should be refused naming dcterms
  Scenario Outline: A registration cannot redefine a built-in namespace
   ✔  When I register the namespace dc
   ✔  Then the registration should be refused naming dc
  Scenario Outline: A registration cannot redefine a built-in namespace
   ✔  When I register the namespace schema
   ✔  Then the registration should be refused naming schema
  Scenario Outline: A registration cannot redefine a built-in namespace
   ✔  When I register the namespace exif
   ✔  Then the registration should be refused naming exif
  Scenario: A prefix keeps its one IRI
   ✔  Given the namespace rico is registered with a term list
   ✔  When I register rico again with another IRI
   ✔  Then the registration should be refused naming rico
   ✔  And rico should keep its first IRI
  Scenario: A term list rejects unknown terms
   ✔  Given the namespace rico is registered with a term list
   ✔  When I author rico:colour "red" on a file
   ✔  Then the write should be rejected naming colour
  Scenario: A statement in an unregistered namespace is rejected by name
   ✔  Given the namespace rico is registered with a term list
   ✔  When I author lido:title "x" on a file
   ✔  Then the write should be rejected naming lido
  Scenario: Extension statements round-trip through metadata.md, CSV, JSON and XMP
   ✔  Given the namespace rico is registered with a term list
   ✔  When I author rico:title "Fonds 12" on a file
   ✔  Then the statement should round-trip unchanged through metadata.md, CSV, JSON and XMP
  Scenario: Registrations persist in canonical OCFL state
   ✔  Given the namespace rico is registered with a term list
   ✔  When I commit the registry to an OCFL object
   ✔  Then a store opened afresh over that object should recover the registration
   ✔  And the registry object should pass the OCFL validator
  Scenario: The CLI validate command reports an unregistered prefix
   ✔  Given an OCFL object whose registry holds rico
   ✔  When I validate lido:title with the CLI
   ✔  Then validate should fail
   ✔  When I validate rico:title with the CLI
   ✔  Then validate should succeed
  Scenario: A file record carries its parent link and item state under filesquid.original.v2
   ✔  Given an imported file whose record I can change
   ✔  When I move the file under a parent, hide it, delete it and place it
   ✔  Then each of those changes should be one new OCFL version of the file's object
   ✔  And the file record should open with the schema identifier filesquid.original.v2
   ✔  And the parent link should read as dcterms:isPartOf
  Scenario: A record of the earlier layout is reported and never written over
   ✔  Given a file object whose record is a filesquid.original.v1 record
   ✔  When I read its record and then save a record over it
   ✔  Then both should be refused as an unsupported earlier layout
   ✔  And the file object should still have one version
  Scenario Outline: An aggregate of each built-in type keeps its record in its own object
   ✔  When I commit an aggregate of type library titled Harbour
   ✔  Then the aggregate object should hold only its record and pass the OCFL validator
   ✔  And the aggregate record should read back with type library and the title Harbour
  Scenario Outline: An aggregate of each built-in type keeps its record in its own object
   ✔  When I commit an aggregate of type collection titled Harbour
   ✔  Then the aggregate object should hold only its record and pass the OCFL validator
   ✔  And the aggregate record should read back with type collection and the title Harbour
  Scenario Outline: An aggregate of each built-in type keeps its record in its own object
   ✔  When I commit an aggregate of type folder titled Harbour
   ✔  Then the aggregate object should hold only its record and pass the OCFL validator
   ✔  And the aggregate record should read back with type folder and the title Harbour
  Scenario Outline: An aggregate of each built-in type keeps its record in its own object
   ✔  When I commit an aggregate of type virtual-collection titled Harbour
   ✔  Then the aggregate object should hold only its record and pass the OCFL validator
   ✔  And the aggregate record should read back with type virtual-collection and the title Harbour
  Scenario Outline: A malformed aggregate record is refused
   ✔  When I make an aggregate record with a type name with an uppercase letter
   ✔  Then the aggregate record should be refused as invalid type
  Scenario Outline: A malformed aggregate record is refused
   ✔  When I make an aggregate record with a type name of 65 bytes
   ✔  Then the aggregate record should be refused as invalid type
  Scenario Outline: A malformed aggregate record is refused
   ✔  When I make an aggregate record with a blank title
   ✔  Then the aggregate record should be refused as invalid title
  Scenario Outline: A malformed aggregate record is refused
   ✔  When I make an aggregate record with a title of 1,025 bytes
   ✔  Then the aggregate record should be refused as invalid title
  Scenario Outline: A malformed aggregate record is refused
   ✔  When I make an aggregate record with a deleted time without a purge time
   ✔  Then the aggregate record should be refused as incomplete deleted state
  Scenario Outline: A malformed aggregate record is refused
   ✔  When I make an aggregate record with a parent link that disagrees with dcterms:isPartOf
   ✔  Then the aggregate record should be refused as parent link disagrees
  Scenario Outline: A malformed aggregate record is refused
   ✔  When I make an aggregate record with a duplicate member
   ✔  Then the aggregate record should be refused as duplicate member
  Scenario Outline: A malformed aggregate record is refused
   ✔  When I make an aggregate record with 100,001 members
   ✔  Then the aggregate record should be refused as too many members
  Scenario Outline: A malformed aggregate record is refused
   ✔  When I make an aggregate record with a retention period of 3,651 days
   ✔  Then the aggregate record should be refused as retention out of range
  Scenario Outline: A malformed aggregate record is refused
   ✔  When I make an aggregate record with an order key with a space
   ✔  Then the aggregate record should be refused as invalid order key
  Scenario Outline: A malformed aggregate record is refused
   ✔  When I make an aggregate record with an identifier in uppercase
   ✔  Then the aggregate record should be refused as invalid identifier
  Scenario Outline: A malformed aggregate record is refused
   ✔  When I make an aggregate record with a member in uppercase
   ✔  Then the aggregate record should be refused as invalid member
  Scenario Outline: A malformed aggregate record is refused
   ✔  When I make an aggregate record with a folder with a retention line
   ✔  Then the aggregate record should be refused as retention not allowed
  Scenario Outline: A malformed aggregate record is refused
   ✔  When I make an aggregate record with a folder with a member list
   ✔  Then the aggregate record should be refused as members not allowed
  Scenario Outline: A malformed aggregate record is refused
   ✔  When I make an aggregate record with a virtual collection without its member list
   ✔  Then the aggregate record should be refused as missing field
  Scenario Outline: A malformed aggregate record is refused
   ✔  When I make an aggregate record with a purge time before the deletion time
   ✔  Then the aggregate record should be refused as purge before deletion
  Scenario Outline: A malformed aggregate record is refused
   ✔  When I make an aggregate record with a header field the format does not have
   ✔  Then the aggregate record should be refused as malformed
  Scenario: A file record with a header field the format does not have is refused
   ✔  When I read a file record with a header field the format does not have
   ✔  Then the file record should be refused as malformed
  Scenario: An aggregate record is kept only in the object its identifier names
   ✔  When I commit an aggregate record whose identifier names another object
   ✔  Then the save should be refused as bound to another object
   ✔  And the aggregate object should not exist
  Scenario: A virtual collection keeps its members in order
   ✔  When I commit a virtual collection that lists three members
   ✔  Then the aggregate record should read back with the three members in that order
   ✔  And the unchanged aggregate record should round-trip byte for byte
  Scenario: Siblings are listed by order key, then name, then identifier
   ✔  Given siblings with different, equal and absent order keys
   ✔  When I sort the siblings in listing order
   ✔  Then placed siblings should come first by key and the rest by name then identifier
   ✔  And a key chosen between two neighbours should sort between them
  Scenario: A moved head is rebased and a concurrent change of the same record is a conflict
   ✔  Given a committed folder aggregate
   ✔  When another writer commits an unrelated file while I hide the folder
   ✔  Then my aggregate edit should be rebased onto the new head
   ✔  When another writer retitles the folder while I retitle it
   ✔  Then my aggregate edit should be reported as a conflict and the other title should stand
  Scenario: The OriginalName scrub class withholds an aggregate's title
   ✔  Given a committed folder aggregate
   ✔  When I make the folder's outgoing copy with every identity class scrubbed
   ✔  Then the outgoing copy should list the title as withheld by policy
   ✔  And the store should refuse to save the outgoing aggregate copy
  Scenario: JSON sidecar does not replace metadata.md
   ✔  Given an OCFL object with a logical file and dcterms:title Harbour
   ✔  When I export the object's JSON sidecar
   ✔  Then metadata.md should remain the canonical store in the object
  Scenario: Stand-alone FOSS product
   ✔  When I inspect filesquid-metadata product identity
   ✔  Then it should remain installable without the FileSquid app
   ✔  And it should build and publish without FileSquid application crates
  Scenario: Engine builds for the browser
   ✔  When I build filesquid-metadata for wasm32-unknown-unknown with default features off
   ✔  Then the build should succeed
  Scenario: Engine builds for the browser with the OCFL store
   ✔  When I build filesquid-metadata for wasm32-unknown-unknown with the ocfl feature
   ✔  Then the build should succeed
  Scenario: Extraction reads bytes from filesquid-ocfl
   ✔  When I extract metadata from a logical file in an OCFL object
   ✔  Then the extractor should read bytes supplied by filesquid-ocfl, not a filesystem path
  Scenario: Extraction maps an embedded XMP packet onto dcterms
   ✔  When I extract metadata from bytes holding an XMP packet with dc:title Harbour
   ✔  Then the extracted dcterms:title should be Harbour
  Scenario: Extraction takes a reader and a file reference, independent of any store
   ✔  When I inspect the filesquid-metadata extraction API
   ✔  Then extraction should take bytes or a reader plus a FileRef and no path
  Scenario: Sidecar store keeps a record beside a plain file
   ✔  Given a plain file in a directory
   ✔  When I save a record through the sidecar store
   ✔  Then the record should be loadable from the sidecar beside the file
  Scenario: CLI and path helpers are native-only
   ✔  When I inspect the filesquid-metadata native-only modules
   ✔  Then the CLI, the sidecar store and the OCFL path helpers should be compiled out for wasm32
  Scenario: Metadata panel plugs into a file browser sidebar
   ?  Given the filesquid-ocfl file browser with a selected file
      Step skipped: tests/features/reusable_metadata_engine_F-052.feature:391:5
[Summary]
1 feature
88 scenarios (87 passed, 1 skipped)
257 steps (256 passed, 1 skipped)
     Running tests/unit/aggregate_record.rs (target/debug/deps/unit_aggregate_record-134ceaa88aee25f7)

running 25 tests
test a_field_of_another_type_is_refused_even_when_null_or_empty ... ok
test a_file_record_whose_parent_and_is_part_of_disagree_is_refused ... ok
test a_file_record_is_written_as_filesquid_original_v2_with_its_item_state ... ok
test a_file_record_with_half_a_deleted_state_is_refused ... ok
test a_filesquid_original_v1_record_is_reported_as_an_earlier_layout ... ok
test a_file_record_without_a_parent_writes_an_empty_parent_and_no_is_part_of ... ok
test a_file_record_with_an_unknown_or_repeated_top_level_line_is_refused ... ok
test a_later_type_name_is_accepted_and_a_malformed_one_refused ... ok
test a_library_text_without_its_retention_line_is_refused ... ok
test a_record_whose_purge_time_precedes_its_deletion_time_is_refused_on_read ... ok
test a_virtual_collection_keeps_its_members_in_order_without_duplicates ... ok
test a_library_keeps_its_creation_record_and_a_retention_of_1_to_3650_days ... ok
test a_text_that_gives_is_part_of_twice_is_refused_whichever_comes_last ... ok
test a_virtual_collection_text_without_its_member_list_is_refused ... ok
test an_aggregate_carries_the_same_item_state_as_a_file ... ok
test an_aggregate_record_with_an_unknown_or_repeated_top_level_line_is_refused ... ok
test an_uppercase_uuid_is_refused_for_an_aggregate_a_parent_and_a_member ... ok
test an_unchanged_aggregate_record_round_trips_byte_for_byte_with_statements_and_a_body ... ok
test every_is_part_of_statement_must_name_the_parent ... ok
test each_built_in_type_makes_a_record_with_its_required_title ... ok
test the_setters_refuse_a_field_of_another_type_even_to_clear_it ... ok
test the_original_name_class_withholds_an_aggregates_title ... ok
test the_title_is_required_1_to_1024_bytes_and_not_blank ... ok
test the_two_spellings_of_the_schema_org_map_are_one_map ... ok
test member_100_001_of_a_virtual_collection_is_refused ... ok

test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.50s

     Running tests/unit/aggregate_store.rs (target/debug/deps/unit_aggregate_store-baf8c169bc34fcaf)

running 21 tests
test a_collection_can_be_saved_where_no_record_was ... ok
test a_commit_uses_the_callers_user_and_message_and_returns_its_receipt ... ok
test a_first_save_binds_the_records_identifier_to_its_object ... ok
test a_concurrent_change_of_the_same_field_is_a_conflict_that_overwrites_nothing ... ok
test a_concurrent_change_of_another_field_of_the_same_record_is_a_conflict ... ok
test a_record_of_the_earlier_layout_is_reported_and_never_written_over ... ok
test a_save_cannot_replace_another_kind_of_record ... ok
test a_save_cannot_change_the_identifier_and_an_aggregate_is_not_read_as_a_file ... ok
test a_statements_only_read_reports_a_malformed_aggregate_record ... ok
test a_stored_record_that_names_another_object_is_refused_on_read_and_never_extended ... ok
test a_text_that_does_not_name_the_aggregate_schema_in_its_front_matter_is_not_an_aggregate_record ... ok
test a_statements_only_save_keeps_the_aggregates_header_and_members ... ok
test an_aggregate_record_whose_front_matter_is_not_closed_is_reported_not_read_as_empty ... ok
test an_aggregate_object_holds_only_its_record_and_is_valid_ocfl ... ok
test an_aggregate_record_with_carriage_returns_or_a_byte_order_mark_is_not_read_as_plain ... ok
test an_edit_made_from_a_version_that_is_no_longer_the_head_is_a_conflict ... ok
test an_outgoing_copy_with_its_title_withheld_is_not_saved ... ok
test an_edit_whose_base_head_moved_is_rebased ... ok
test a_near_miss_of_an_aggregate_record_is_malformed_and_never_read_as_another_record ... ok
test moving_hiding_deleting_or_placing_a_file_writes_one_version_of_its_record ... ok
test every_change_is_exactly_one_version_and_an_unchanged_record_publishes_nothing ... ok

test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

     Running tests/unit/cli.rs (target/debug/deps/unit_cli-f8eb104b4c651202)

running 31 tests
test export_csv_contains_header ... ok
test a_registered_extension_statement_is_set_in_its_own_map ... ok
test csv_export_still_ignores_json_flags ... ok
test export_xmp_writes_the_head_record ... ok
test a_separate_registry_object_is_named_with_registry ... ok
test extract_reads_a_logical_file_through_filesquid_ocfl ... ok
test extract_refuses_a_path_and_a_logical_file_together ... ok
test extract_reports_a_missing_file ... ok
test help_lists_json_interchange ... ok
test help_prints_commands ... ok
test import_csv_and_xmp_commit_new_versions ... ok
test extract_reads_a_plain_file_through_a_reader_into_metadata_md ... ok
test extension_statements_round_trip_through_cli_json ... ok
test extension_statements_round_trip_through_cli_csv_and_xmp ... ok
test json_rejects_a_file_the_object_does_not_hold ... ok
test json_rejects_a_flag_as_the_id_value ... ok
test json_requires_file ... ok
test json_import_rejects_other_object_id ... ok
test json_export_then_import_round_trips_through_metadata_md ... ok
test json_import_rejects_digest_mismatch_and_publishes_nothing ... ok
test namespace_subcommands_refuse_extra_operands ... ok
test namespace_register_refuses_a_built_in_prefix_and_another_iri ... ok
test set_keeps_json_flag_names_as_literal_values ... ok
test unknown_command_errors ... ok
test validate_name_fails ... ok
test set_on_a_new_object_needs_an_identifier ... ok
test set_rejects_an_unregistered_prefix_or_an_unlisted_term_by_name ... ok
test validate_title_ok ... ok
test validate_reads_a_named_registry_without_an_object ... ok
test set_and_get_round_trip_with_one_version_per_edit ... ok
test validate_reports_unregistered_prefixes ... ok

test result: ok. 31 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.28s

     Running tests/unit/csv.rs (target/debug/deps/unit_csv-d42996220894686a)

running 10 tests
test physically_blank_lines_are_skipped ... ok
test dcterms_title_header ... ok
test quoted_cell_maps_to_its_own_column ... ok
test line_skips_id_column ... ok
test quoted_whitespace_value_is_kept ... ok
test round_trip_keeps_quotes ... ok
test unknown_dcterms_header_rejected ... ok
test round_trip_keeps_commas ... ok
test round_trip_keeps_newlines ... ok
test unterminated_quote_is_rejected ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/extract.rs (target/debug/deps/unit_extract-f99b3a6eca7bbb0a)

running 13 tests
test a_name_that_only_starts_like_xmpmeta_is_not_a_packet ... ok
test a_reader_can_be_extracted_twice ... ok
test an_embedded_xmp_packet_maps_onto_dcterms ... ok
test an_unterminated_xmp_packet_is_not_an_error ... ok
test an_unterminated_cdata_section_is_kept_as_written ... ok
test bytes_without_an_xmp_packet_report_none ... ok
test bytes_without_tags_extract_nothing_and_are_not_an_error ... ok
test exif_from_bytes_sets_native_and_dcterms_statements ... ok
test id3_from_a_reader_maps_title_and_artist ... ok
test whitespace_before_attributes_does_not_end_the_scan ... ok
test truncated_tag_blocks_are_not_an_error ... ok
test xmp_values_decode_every_entity_reference_and_cdata ... ok
test an_unclosed_element_ends_the_scan_without_an_error ... ok

test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/file_record_store.rs (target/debug/deps/unit_file_record_store-39302c38ff4b30ab)

running 34 tests
test a_failed_import_leaves_its_change_set_so_a_retry_can_publish ... ok
test a_non_utf8_name_survives_the_store ... ok
test a_plain_metadata_md_is_unchanged_by_the_per_file_path ... ok
test a_re_import_must_cite_content_the_object_holds ... ok
test a_re_import_still_commits_the_callers_bound_files ... ok
test a_re_import_appends_an_entry_in_a_new_version_and_leaves_v1_untouched ... ok
test a_record_path_must_be_a_valid_logical_path ... ok
test a_record_saved_at_the_content_path_is_refused ... ok
test a_re_import_uses_the_callers_commit_options ... ok
test a_referenced_import_commits_its_record_without_content ... ok
test a_re_import_whose_original_is_replaced_before_its_commit_is_a_conflict ... ok
test a_save_that_changes_an_import_entry_is_refused_and_publishes_nothing ... ok
test a_save_that_changes_the_original_name_is_refused ... ok
test a_rename_is_a_new_version_that_changes_only_the_display_name ... ok
test a_statements_only_save_without_a_file_record_is_refused ... ok
test an_entry_must_cite_the_object_and_the_path_of_the_file_it_is_committed_for ... ok
test an_import_without_its_staged_content_is_refused ... ok
test a_save_that_removes_an_import_entry_is_refused ... ok
test appending_to_a_missing_record_is_refused ... ok
test a_statements_only_save_keeps_the_header_and_every_import_entry ... ok
test an_unchanged_record_publishes_nothing ... ok
test cited_version_and_scrub::a_re_import_citing_an_earlier_version_is_a_conflict ... ok
test cited_version_and_scrub::an_import_commit_citing_another_version_is_a_conflict ... ok
test cited_version_and_scrub::an_import_commit_whose_cited_version_matches_publishes_it ... ok
test cited_version_and_scrub::the_store_refuses_to_append_an_entry_whose_source_name_is_withheld ... ok
test cited_version_and_scrub::a_re_import_that_would_rebase_is_a_retryable_conflict_that_publishes_nothing ... ok
test cited_version_and_scrub::the_store_refuses_to_import_a_scrubbed_record ... ok
test staged_content_that_is_not_the_verified_content_is_refused ... ok
test cited_version_and_scrub::a_statements_edit_still_rebases_over_a_moved_head ... ok
test cited_version_and_scrub::an_import_commit_that_would_rebase_is_a_retryable_conflict_that_publishes_nothing ... ok
test cited_version_and_scrub::the_store_refuses_to_save_a_scrubbed_record ... ok
test the_record_lives_beside_the_original_in_the_same_version_as_its_content ... ok
test the_record_reads_back_exactly ... ok
test the_store_type_is_usable_with_the_default_commit_helper ... ok

test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

     Running tests/unit/file_ref.rs (target/debug/deps/unit_file_ref-dd696835047c0e18)

running 3 tests
test accessors_return_what_the_caller_supplied ... ok
test version_is_optional_and_object_id_may_be_empty ... ok
test escaping_or_empty_logical_paths_are_rejected ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/import_record.rs (target/debug/deps/unit_import_record-5ee2424307b19c23)

running 71 tests
test attribute_bounds::a_larger_value_is_kept_as_size_and_digest_only ... ok
test attribute_bounds::a_value_cut_short_has_an_incomplete_digest ... ok
test attribute_bounds::a_non_utf8_name_and_value_are_stored_as_base64 ... ok
test attribute_bounds::a_value_up_to_64_kib_is_stored_whole ... ok
test attribute_bounds::dropping_names_without_marking_truncation_is_rejected ... ok
test attribute_bounds::the_257th_name_is_refused_and_the_entry_is_marked_truncated ... ok
test attribute_bounds::a_hand_built_entry_over_a_bound_is_rejected ... ok
test entry_validation::a_managed_import_cites_its_logical_path_and_a_referenced_one_does_not ... ok
test entry_validation::an_unavailable_fact_serializes_with_its_reason ... ok
test entry_validation::differing_reported_and_verified_sizes_are_rejected ... ok
test entry_validation::an_unavailable_reported_size_is_allowed ... ok
test entry_validation::every_time_field_accepts_valid_timestamps ... ok
test attribute_bounds::the_read_budget_is_one_mebibyte_across_the_entry ... ok
test entry_validation::every_time_field_must_be_rfc_3339_utc ... ok
test entry_validation::the_cited_digest_is_64_lowercase_hex_digits ... ok
test entry_validation::the_cited_size_must_be_the_verified_size ... ok
test entry_validation::the_upload_profile_is_valid_and_lists_what_an_upload_cannot_know ... ok
test file_record::a_new_record_starts_with_the_original_name_as_its_display_name ... ok
test file_record::a_missing_header_field_or_a_broken_entry_is_refused ... ok
test file_record::a_non_utf8_original_name_round_trips_exactly ... ok
test file_record::a_re_import_appends_and_leaves_earlier_entries_unchanged ... ok
test entry_validation::json_round_trips_and_every_field_must_be_present ... ok
test file_record::a_rename_changes_only_the_display_name ... ok
test file_record::a_record_without_an_import_entry_is_invalid ... ok
test file_record::a_save_that_changes_an_import_entry_is_refused ... ok
test file_record::a_save_that_changes_the_original_name_is_refused ... ok
test file_record::a_save_that_removes_an_import_entry_is_refused ... ok
test file_record::a_wrong_or_missing_schema_is_refused ... ok
test file_record::statements_and_the_display_name_may_change ... ok
test file_record::names_and_types_are_validated ... ok
test names::the_extension_is_what_follows_the_last_dot ... ok
test file_record::with_statements_keeps_the_header_and_the_imports ... ok
test names::the_record_name_is_the_file_uuid_plus_metadata_md ... ok
test file_record::the_markdown_opens_with_the_schema_and_the_names ... ok
test file_record::markdown_round_trips_statements_body_and_imports ... ok
test names::the_stored_extension_is_one_to_sixteen_ascii_letters_or_digits ... ok
test original_name_class::a_header_name_unavailable_for_another_reason_is_malformed ... ok
test original_name_class::a_record_scrub_withholds_the_header_names_and_every_source_name ... ok
test original_name_class::a_record_scrub_applies_the_other_classes_to_every_entry ... ok
test original_name_class::a_renamed_display_name_is_withheld_too ... ok
test original_name_class::a_record_with_only_one_header_name_withheld_is_malformed ... ok
test original_name_class::a_scrubbed_record_cannot_be_renamed ... ok
test original_name_class::a_scrub_without_the_original_name_keeps_every_name ... ok
test original_name_class::a_source_name_is_known_and_never_empty_or_unavailable_for_another_reason ... ok
test original_name_class::every_class_includes_the_original_name ... ok
test original_name_class::an_entry_scrub_withholds_the_source_name ... ok
test projection_and_scrub::each_identity_class_reaches_its_own_fields ... ok
test original_name_class::a_scrubbed_record_reads_back_as_scrubbed ... ok
test original_name_class::the_original_name_is_withheld_in_the_whole_record_or_nowhere ... ok
test projection_and_scrub::known_attributes_are_withheld_by_their_class_and_keep_name_and_size ... ok
test projection_and_scrub::scrubbing_a_class_withholds_exactly_its_fields ... ok
test raw_values::base64_follows_rfc_4648_vectors ... ok
test projection_and_scrub::the_projection_names_the_file_and_the_import_but_no_location_or_account ... ok
test projection_and_scrub::scrubbing_every_class_leaves_no_identity_value ... ok
test raw_values::other_bytes_are_base64_marked_with_their_encoding ... ok
test raw_values::every_byte_value_round_trips ... ok
test raw_values::utf8_is_a_plain_string ... ok
test raw_values::invalid_base64_or_an_unknown_encoding_is_refused ... ok
test review_fixes::a_raw_envelope_with_a_duplicate_field_is_refused ... ok
test review_fixes::a_managed_entry_cites_a_valid_logical_path ... ok
test review_fixes::an_upload_keeps_a_utf8_extension_of_a_non_utf8_name ... ok
test review_fixes::an_extension_unrelated_to_the_original_name_is_refused ... ok
test review_fixes::an_upload_lists_the_missing_uti_as_unavailable_with_a_reason ... ok
test review_fixes::a_line_after_import_that_is_not_an_entry_is_refused_not_dropped ... ok
test review_fixes::stored_whole_values_cannot_exceed_the_bytes_the_entry_says_it_read ... ok
test review_fixes::the_display_name_is_transformed_once_for_the_projection ... ok
test review_fixes::schema_org_statements_do_not_collide_with_the_record_schema_key ... ok
test review_fixes_three::a_digest_is_only_kept_for_a_value_over_64_kib ... ok
test review_fixes_two::a_refused_257th_name_still_marks_the_entry_truncated ... ok
test review_fixes_two::a_whole_value_must_be_its_declared_size_and_a_digest_must_be_sha256_hex ... ok
test review_fixes::each_acquisition_gets_its_own_attribute_budget ... ok

test result: ok. 71 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running tests/unit/isolation.rs (target/debug/deps/unit_isolation-fe89ed4e9fb9abd2)

running 4 tests
test default_features_exclude_filesquid_ocfl ... ok
test the_ocfl_feature_enables_the_optional_dependency ... ok
test filesquid_ocfl_is_an_optional_dependency ... ok
test excludes_hosts_codecs_and_filesquid_core ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/item_state.rs (target/debug/deps/unit_item_state-af4de155f4ffde8d)

running 9 tests
test a_key_between_two_neighbours_sorts_bytewise_between_them ... ok
test a_new_item_has_no_parent_is_shown_is_not_deleted_and_has_no_key ... ok
test a_parent_is_a_uuid_v4_or_empty_and_reads_as_is_part_of ... ok
test a_purge_time_earlier_than_the_deletion_time_is_refused ... ok
test an_order_key_is_1_to_64_bytes_of_digits_and_ascii_letters ... ok
test neighbours_that_leave_no_key_between_them_are_refused ... ok
test siblings_are_ordered_by_key_then_name_then_identifier ... ok
test the_deleted_state_is_two_rfc_3339_utc_times_or_none ... ok
test placing_many_items_at_one_end_never_rewrites_a_neighbour ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/json.rs (target/debug/deps/unit_json-215140574e2bc4fb)

running 19 tests
test digest_algorithm_is_sha256 ... ok
test export_is_utf8_without_escaping_unicode ... ok
test array_of_objects_is_rejected ... ok
test export_binds_object_id_and_digest ... ok
test export_then_import_reproduces_statements ... ok
test import_accepts_uppercase_digest_hex ... ok
test export_writes_namespace_term_value_statements ... ok
test import_maps_dc_onto_dcterms ... ok
test import_merges_into_existing_record ... ok
test import_rejects_accrual_term_on_file ... ok
test import_rejects_other_digest_algorithm ... ok
test import_rejects_other_object_id ... ok
test import_rejects_digest_mismatch ... ok
test import_rejects_unknown_dcterms_term ... ok
test import_rejects_unregistered_namespace_by_name ... ok
test malformed_json_is_rejected ... ok
test missing_digest_is_rejected ... ok
test rejected_import_leaves_record_unchanged ... ok
test sha256_matches_fips_vector ... ok

test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/markdown.rs (target/debug/deps/unit_markdown-d8d63a9459b23fb3)

running 3 tests
test line_breaks_survive_metadata_md ... ok
test quotes_and_backslashes_survive_metadata_md ... ok
test yaml_front_matter_round_trip ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/namespace.rs (target/debug/deps/unit_namespace-7b9ef4455f2c009e)

running 47 tests
test csv::a_csv_header_outside_a_term_list_is_rejected ... ok
test csv::a_csv_header_with_an_unregistered_prefix_is_rejected_by_name ... ok
test csv::a_csv_header_line_resolves_registered_prefixes ... ok
test csv::extension_statements_round_trip_through_csv ... ok
test json::extension_statements_round_trip_through_json ... ok
test json::json_import_rejects_a_term_outside_the_list ... ok
test json::json_import_applies_the_registry ... ok
test markdown::a_blank_line_inside_a_map_keeps_the_map_open ... ok
test markdown::a_map_of_an_unregistered_prefix_is_kept_on_read ... ok
test markdown::each_extension_prefix_is_its_own_yaml_map ... ok
test markdown::only_indented_lines_belong_to_a_map ... ok
test markdown::extension_statements_round_trip_unchanged ... ok
test persistence::a_registry_save_may_only_add ... ok
test persistence::a_malformed_registry_record_is_refused ... ok
test persistence::a_stored_registration_that_breaks_a_rule_is_refused_on_read ... ok
test registration::a_built_in_iri_cannot_be_registered_under_another_prefix ... ok
test persistence::the_registry_round_trips_through_its_markdown_record ... ok
test registration::a_module_registers_an_extension_without_a_term_list ... ok
test registration::a_distribution_registers_an_extension_with_a_term_list ... ok
test registration::a_custom_namespace_cannot_become_an_extension ... ok
test registration::an_identical_re_registration_changes_nothing ... ok
test registration::a_term_list_cannot_be_dropped_and_an_open_namespace_cannot_gain_one ... ok
test registration::an_iri_belongs_to_one_prefix ... ok
test registration::duplicate_terms_in_a_list_are_refused ... ok
test registration::re_registering_a_prefix_with_another_iri_is_rejected ... ok
test registration::an_owner_declares_a_custom_namespace_of_free_keys ... ok
test registration::the_built_in_namespaces_cannot_be_redefined ... ok
test registration::the_record_format_keys_cannot_be_prefixes ... ok
test registration::prefixes_terms_and_iris_must_be_well_formed ... ok
test registration::the_same_iri_may_add_terms_but_never_remove_them ... ok
test statements::a_custom_key_must_be_a_valid_term_name ... ok
test statements::a_curie_resolves_a_registered_prefix_and_names_an_unregistered_one ... ok
test statements::a_term_list_rejects_unknown_terms ... ok
test statements::an_unregistered_prefix_is_rejected_by_name ... ok
test statements::an_extension_statement_is_never_a_dcterms_statement ... ok
test statements::the_registry_keeps_the_dcterms_register_and_the_dc_mapping ... ok
test statements::without_a_registry_an_extension_statement_is_unregistered ... ok
test xmp::xmp_export_rejects_a_term_that_is_not_an_element_name ... ok
test xmp::xmp_export_rejects_an_unregistered_prefix_by_name ... ok
test xmp::extension_statements_round_trip_through_xmp ... ok
test xmp::xmp_import_reads_a_namespace_by_its_iri_under_any_packet_prefix ... ok
test xmp::xmp_import_reads_declarations_only_from_start_tags ... ok
test xmp::xmp_import_reads_every_packet_prefix_of_a_registered_iri_in_one_pass ... ok
test xmp::xmp_import_reads_registered_properties_nested_in_another ... ok
test xmp::xmp_import_skips_a_packet_prefix_bound_to_two_iris ... ok
test xmp::xmp_import_tokenizes_quoted_attributes_and_processing_instructions ... ok
test registration::registrations_and_term_lists_are_bounded ... ok

test result: ok. 47 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running tests/unit/namespace_store.rs (target/debug/deps/unit_namespace_store-c79b4b7ba9d35397)

running 6 tests
test an_existing_object_without_a_registry_record_reads_as_empty ... ok
test a_save_that_drops_a_registration_is_refused_and_publishes_nothing ... ok
test an_object_without_a_registry_reads_as_empty ... ok
test a_registration_is_committed_in_one_version_and_read_back ... ok
test an_unchanged_registry_publishes_nothing ... ok
test a_new_registration_is_a_new_version ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/register.rs (target/debug/deps/unit_register-1d1bd7704156580b)

running 10 tests
test close_and_unmatched_terms_do_not_alias ... ok
test dc_title_maps_to_dcterms_title ... ok
test one_to_one_map_has_22_rows_of_registered_terms ... ok
test one_to_one_map_is_injective_both_ways ... ok
test creator_is_accepted ... ok
test one_to_one_map_matches_expected_table ... ok
test title_maps_to_schema_name_both_ways ... ok
test unknown_dc_name_does_not_map ... ok
test renamed_equivalents_map ... ok
test unknown_term_is_rejected ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/sidecar.rs (target/debug/deps/unit_sidecar-30b3633ae5cccd94)

running 8 tests
test a_sidecar_that_is_not_utf8_is_an_error_not_a_lossy_record ... ok
test a_missing_parent_directory_is_a_backend_error ... ok
test a_file_without_a_sidecar_loads_an_empty_record ... ok
test a_git_working_tree_is_refused ... ok
test save_replaces_the_earlier_record ... ok
test save_then_load_round_trips_beside_the_file ... ok
test a_symlinked_staging_file_cannot_redirect_the_write ... ok
test a_symlinked_directory_cannot_leave_the_root ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/store.rs (target/debug/deps/unit_store-fb779e1e78634665)

running 29 tests
test a_committed_record_that_is_not_utf8_is_an_error ... ok
test a_missing_object_or_metadata_md_is_an_empty_record ... ok
test a_csv_line_break_survives_commit_and_load ... ok
test a_head_without_its_version_inventory_stays_refused ... ok
test an_object_root_that_could_escape_is_an_invalid_path ... ok
test a_stale_change_set_of_this_writer_is_discarded_before_staging ... ok
test a_pinned_version_that_is_not_the_head_is_a_conflict ... ok
test an_unchanged_record_publishes_nothing ... ok
test commit_options::a_failing_bound_file_function_publishes_nothing ... ok
test an_edit_never_modifies_an_earlier_version ... ok
test commit_options::a_no_op_save_commits_nothing_and_binds_no_files ... ok
test commit_options::without_options_the_store_keeps_its_stand_alone_defaults ... ok
test commit_options::user_message_and_bound_files_are_committed_in_the_same_version ... ok
test local_object::a_git_working_tree_is_refused ... ok
test local_object::a_new_object_directory_needs_an_identifier ... ok
test file_sha256_hashes_the_logical_file_through_filesquid_ocfl ... ok
test each_edit_commits_exactly_one_new_version ... ok
test commit_options::a_rebased_edit_regenerates_its_bound_file_for_the_new_version ... ok
test local_object::each_save_is_a_new_version_of_a_valid_object ... ok
test metadata_md_is_a_logical_file_inside_a_version ... ok
test local_object::another_identifier_is_refused ... ok
test reading_a_root_that_holds_another_object_is_refused ... ok
test per_edit_versions_on_a_filesystem_backend ... ok
test staging_is_cleared_after_each_edit ... ok
test the_first_edit_of_a_new_object_creates_v1 ... ok
test local_object::the_digest_of_a_missing_logical_file_is_an_error ... ok
test local_object::an_edit_from_a_head_another_writer_moved_is_a_conflict ... ok
test two_local_objects_in_one_process_stage_apart ... ok
test records_larger_than_one_put_round_trip ... ok

test result: ok. 29 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.56s

   Doc-tests filesquid_metadata

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### `cargo test -p filesquid-metadata --locked --no-fail-fast` (default features): exit 0

14 `test result: ok` lines. The targets that need `ocfl` or `cli` do not build without those features.

```text
   Compiling filesquid-metadata v0.1.0 (<repo>/apps/filesquid/crates/metadata)
    Finished `test` profile [unoptimized] target(s) in 2.26s
     Running unittests src/lib.rs (target/debug/deps/filesquid_metadata-789ba0773cfdf0fb)

running 3 tests
test tests::accrual_is_rejected_on_file ... ok
test tests::name_is_unknown ... ok
test tests::title_is_allowed ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/aggregate_record.rs (target/debug/deps/unit_aggregate_record-c42df5282434fb91)

running 25 tests
test a_field_of_another_type_is_refused_even_when_null_or_empty ... ok
test a_file_record_whose_parent_and_is_part_of_disagree_is_refused ... ok
test a_file_record_is_written_as_filesquid_original_v2_with_its_item_state ... ok
test a_file_record_with_half_a_deleted_state_is_refused ... ok
test a_filesquid_original_v1_record_is_reported_as_an_earlier_layout ... ok
test a_later_type_name_is_accepted_and_a_malformed_one_refused ... ok
test a_file_record_without_a_parent_writes_an_empty_parent_and_no_is_part_of ... ok
test a_file_record_with_an_unknown_or_repeated_top_level_line_is_refused ... ok
test a_library_text_without_its_retention_line_is_refused ... ok
test a_library_keeps_its_creation_record_and_a_retention_of_1_to_3650_days ... ok
test a_virtual_collection_text_without_its_member_list_is_refused ... ok
test a_virtual_collection_keeps_its_members_in_order_without_duplicates ... ok
test a_record_whose_purge_time_precedes_its_deletion_time_is_refused_on_read ... ok
test a_text_that_gives_is_part_of_twice_is_refused_whichever_comes_last ... ok
test an_aggregate_record_with_an_unknown_or_repeated_top_level_line_is_refused ... ok
test an_aggregate_carries_the_same_item_state_as_a_file ... ok
test an_unchanged_aggregate_record_round_trips_byte_for_byte_with_statements_and_a_body ... ok
test an_uppercase_uuid_is_refused_for_an_aggregate_a_parent_and_a_member ... ok
test every_is_part_of_statement_must_name_the_parent ... ok
test each_built_in_type_makes_a_record_with_its_required_title ... ok
test the_setters_refuse_a_field_of_another_type_even_to_clear_it ... ok
test the_original_name_class_withholds_an_aggregates_title ... ok
test the_title_is_required_1_to_1024_bytes_and_not_blank ... ok
test the_two_spellings_of_the_schema_org_map_are_one_map ... ok
test member_100_001_of_a_virtual_collection_is_refused ... ok

test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.49s

     Running tests/unit/csv.rs (target/debug/deps/unit_csv-d24cb5585cf0cf93)

running 10 tests
test dcterms_title_header ... ok
test line_skips_id_column ... ok
test quoted_cell_maps_to_its_own_column ... ok
test physically_blank_lines_are_skipped ... ok
test quoted_whitespace_value_is_kept ... ok
test round_trip_keeps_commas ... ok
test round_trip_keeps_newlines ... ok
test round_trip_keeps_quotes ... ok
test unknown_dcterms_header_rejected ... ok
test unterminated_quote_is_rejected ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/extract.rs (target/debug/deps/unit_extract-7075cff5f4a0700d)

running 13 tests
test a_name_that_only_starts_like_xmpmeta_is_not_a_packet ... ok
test a_reader_can_be_extracted_twice ... ok
test an_embedded_xmp_packet_maps_onto_dcterms ... ok
test an_unterminated_cdata_section_is_kept_as_written ... ok
test an_unterminated_xmp_packet_is_not_an_error ... ok
test bytes_without_tags_extract_nothing_and_are_not_an_error ... ok
test bytes_without_an_xmp_packet_report_none ... ok
test exif_from_bytes_sets_native_and_dcterms_statements ... ok
test truncated_tag_blocks_are_not_an_error ... ok
test id3_from_a_reader_maps_title_and_artist ... ok
test whitespace_before_attributes_does_not_end_the_scan ... ok
test xmp_values_decode_every_entity_reference_and_cdata ... ok
test an_unclosed_element_ends_the_scan_without_an_error ... ok

test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/file_ref.rs (target/debug/deps/unit_file_ref-b05042a76a78a3ce)

running 3 tests
test accessors_return_what_the_caller_supplied ... ok
test version_is_optional_and_object_id_may_be_empty ... ok
test escaping_or_empty_logical_paths_are_rejected ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/import_record.rs (target/debug/deps/unit_import_record-ec039212225107d2)

running 71 tests
test attribute_bounds::a_value_cut_short_has_an_incomplete_digest ... ok
test attribute_bounds::a_non_utf8_name_and_value_are_stored_as_base64 ... ok
test attribute_bounds::a_larger_value_is_kept_as_size_and_digest_only ... ok
test attribute_bounds::a_hand_built_entry_over_a_bound_is_rejected ... ok
test attribute_bounds::a_value_up_to_64_kib_is_stored_whole ... ok
test attribute_bounds::dropping_names_without_marking_truncation_is_rejected ... ok
test attribute_bounds::the_257th_name_is_refused_and_the_entry_is_marked_truncated ... ok
test entry_validation::a_managed_import_cites_its_logical_path_and_a_referenced_one_does_not ... ok
test entry_validation::an_unavailable_fact_serializes_with_its_reason ... ok
test entry_validation::differing_reported_and_verified_sizes_are_rejected ... ok
test entry_validation::an_unavailable_reported_size_is_allowed ... ok
test attribute_bounds::the_read_budget_is_one_mebibyte_across_the_entry ... ok
test entry_validation::the_cited_digest_is_64_lowercase_hex_digits ... ok
test entry_validation::the_cited_size_must_be_the_verified_size ... ok
test entry_validation::every_time_field_must_be_rfc_3339_utc ... ok
test entry_validation::json_round_trips_and_every_field_must_be_present ... ok
test entry_validation::the_upload_profile_is_valid_and_lists_what_an_upload_cannot_know ... ok
test entry_validation::every_time_field_accepts_valid_timestamps ... ok
test file_record::a_re_import_appends_and_leaves_earlier_entries_unchanged ... ok
test file_record::a_new_record_starts_with_the_original_name_as_its_display_name ... ok
test file_record::a_missing_header_field_or_a_broken_entry_is_refused ... ok
test file_record::a_record_without_an_import_entry_is_invalid ... ok
test file_record::a_non_utf8_original_name_round_trips_exactly ... ok
test file_record::a_rename_changes_only_the_display_name ... ok
test file_record::a_save_that_removes_an_import_entry_is_refused ... ok
test file_record::a_save_that_changes_an_import_entry_is_refused ... ok
test file_record::a_save_that_changes_the_original_name_is_refused ... ok
test file_record::statements_and_the_display_name_may_change ... ok
test file_record::a_wrong_or_missing_schema_is_refused ... ok
test file_record::names_and_types_are_validated ... ok
test names::the_extension_is_what_follows_the_last_dot ... ok
test file_record::with_statements_keeps_the_header_and_the_imports ... ok
test names::the_record_name_is_the_file_uuid_plus_metadata_md ... ok
test names::the_stored_extension_is_one_to_sixteen_ascii_letters_or_digits ... ok
test file_record::the_markdown_opens_with_the_schema_and_the_names ... ok
test file_record::markdown_round_trips_statements_body_and_imports ... ok
test original_name_class::a_header_name_unavailable_for_another_reason_is_malformed ... ok
test original_name_class::a_record_scrub_applies_the_other_classes_to_every_entry ... ok
test original_name_class::a_record_with_only_one_header_name_withheld_is_malformed ... ok
test original_name_class::a_renamed_display_name_is_withheld_too ... ok
test original_name_class::a_record_scrub_withholds_the_header_names_and_every_source_name ... ok
test original_name_class::a_scrubbed_record_cannot_be_renamed ... ok
test original_name_class::a_scrub_without_the_original_name_keeps_every_name ... ok
test original_name_class::an_entry_scrub_withholds_the_source_name ... ok
test original_name_class::every_class_includes_the_original_name ... ok
test original_name_class::a_source_name_is_known_and_never_empty_or_unavailable_for_another_reason ... ok
test original_name_class::a_scrubbed_record_reads_back_as_scrubbed ... ok
test original_name_class::the_original_name_is_withheld_in_the_whole_record_or_nowhere ... ok
test projection_and_scrub::each_identity_class_reaches_its_own_fields ... ok
test projection_and_scrub::known_attributes_are_withheld_by_their_class_and_keep_name_and_size ... ok
test projection_and_scrub::scrubbing_a_class_withholds_exactly_its_fields ... ok
test raw_values::base64_follows_rfc_4648_vectors ... ok
test projection_and_scrub::the_projection_names_the_file_and_the_import_but_no_location_or_account ... ok
test projection_and_scrub::scrubbing_every_class_leaves_no_identity_value ... ok
test raw_values::invalid_base64_or_an_unknown_encoding_is_refused ... ok
test raw_values::other_bytes_are_base64_marked_with_their_encoding ... ok
test raw_values::every_byte_value_round_trips ... ok
test review_fixes::a_managed_entry_cites_a_valid_logical_path ... ok
test raw_values::utf8_is_a_plain_string ... ok
test review_fixes::a_raw_envelope_with_a_duplicate_field_is_refused ... ok
test review_fixes::an_upload_keeps_a_utf8_extension_of_a_non_utf8_name ... ok
test review_fixes::an_extension_unrelated_to_the_original_name_is_refused ... ok
test review_fixes::a_line_after_import_that_is_not_an_entry_is_refused_not_dropped ... ok
test review_fixes::an_upload_lists_the_missing_uti_as_unavailable_with_a_reason ... ok
test review_fixes::stored_whole_values_cannot_exceed_the_bytes_the_entry_says_it_read ... ok
test review_fixes_three::a_digest_is_only_kept_for_a_value_over_64_kib ... ok
test review_fixes::the_display_name_is_transformed_once_for_the_projection ... ok
test review_fixes_two::a_refused_257th_name_still_marks_the_entry_truncated ... ok
test review_fixes_two::a_whole_value_must_be_its_declared_size_and_a_digest_must_be_sha256_hex ... ok
test review_fixes::schema_org_statements_do_not_collide_with_the_record_schema_key ... ok
test review_fixes::each_acquisition_gets_its_own_attribute_budget ... ok

test result: ok. 71 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running tests/unit/isolation.rs (target/debug/deps/unit_isolation-c4581b79a6d08eb3)

running 4 tests
test default_features_exclude_filesquid_ocfl ... ok
test filesquid_ocfl_is_an_optional_dependency ... ok
test excludes_hosts_codecs_and_filesquid_core ... ok
test the_ocfl_feature_enables_the_optional_dependency ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/item_state.rs (target/debug/deps/unit_item_state-235c2150681d9f41)

running 9 tests
test a_key_between_two_neighbours_sorts_bytewise_between_them ... ok
test a_new_item_has_no_parent_is_shown_is_not_deleted_and_has_no_key ... ok
test a_parent_is_a_uuid_v4_or_empty_and_reads_as_is_part_of ... ok
test a_purge_time_earlier_than_the_deletion_time_is_refused ... ok
test an_order_key_is_1_to_64_bytes_of_digits_and_ascii_letters ... ok
test neighbours_that_leave_no_key_between_them_are_refused ... ok
test siblings_are_ordered_by_key_then_name_then_identifier ... ok
test the_deleted_state_is_two_rfc_3339_utc_times_or_none ... ok
test placing_many_items_at_one_end_never_rewrites_a_neighbour ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/json.rs (target/debug/deps/unit_json-222d6169763a575f)

running 19 tests
test digest_algorithm_is_sha256 ... ok
test array_of_objects_is_rejected ... ok
test export_binds_object_id_and_digest ... ok
test export_is_utf8_without_escaping_unicode ... ok
test export_then_import_reproduces_statements ... ok
test import_accepts_uppercase_digest_hex ... ok
test export_writes_namespace_term_value_statements ... ok
test import_maps_dc_onto_dcterms ... ok
test import_merges_into_existing_record ... ok
test import_rejects_accrual_term_on_file ... ok
test import_rejects_digest_mismatch ... ok
test import_rejects_other_digest_algorithm ... ok
test import_rejects_other_object_id ... ok
test import_rejects_unknown_dcterms_term ... ok
test import_rejects_unregistered_namespace_by_name ... ok
test malformed_json_is_rejected ... ok
test missing_digest_is_rejected ... ok
test sha256_matches_fips_vector ... ok
test rejected_import_leaves_record_unchanged ... ok

test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/markdown.rs (target/debug/deps/unit_markdown-2b10dc576be40c44)

running 3 tests
test quotes_and_backslashes_survive_metadata_md ... ok
test line_breaks_survive_metadata_md ... ok
test yaml_front_matter_round_trip ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/namespace.rs (target/debug/deps/unit_namespace-e25ef392e270b26d)

running 47 tests
test csv::a_csv_header_line_resolves_registered_prefixes ... ok
test csv::a_csv_header_outside_a_term_list_is_rejected ... ok
test csv::a_csv_header_with_an_unregistered_prefix_is_rejected_by_name ... ok
test json::json_import_rejects_a_term_outside_the_list ... ok
test csv::extension_statements_round_trip_through_csv ... ok
test json::extension_statements_round_trip_through_json ... ok
test json::json_import_applies_the_registry ... ok
test markdown::a_blank_line_inside_a_map_keeps_the_map_open ... ok
test markdown::a_map_of_an_unregistered_prefix_is_kept_on_read ... ok
test markdown::each_extension_prefix_is_its_own_yaml_map ... ok
test markdown::extension_statements_round_trip_unchanged ... ok
test markdown::only_indented_lines_belong_to_a_map ... ok
test persistence::a_stored_registration_that_breaks_a_rule_is_refused_on_read ... ok
test persistence::a_registry_save_may_only_add ... ok
test persistence::a_malformed_registry_record_is_refused ... ok
test persistence::the_registry_round_trips_through_its_markdown_record ... ok
test registration::a_built_in_iri_cannot_be_registered_under_another_prefix ... ok
test registration::a_custom_namespace_cannot_become_an_extension ... ok
test registration::a_distribution_registers_an_extension_with_a_term_list ... ok
test registration::a_module_registers_an_extension_without_a_term_list ... ok
test registration::an_identical_re_registration_changes_nothing ... ok
test registration::a_term_list_cannot_be_dropped_and_an_open_namespace_cannot_gain_one ... ok
test registration::an_iri_belongs_to_one_prefix ... ok
test registration::duplicate_terms_in_a_list_are_refused ... ok
test registration::re_registering_a_prefix_with_another_iri_is_rejected ... ok
test registration::an_owner_declares_a_custom_namespace_of_free_keys ... ok
test registration::the_built_in_namespaces_cannot_be_redefined ... ok
test registration::prefixes_terms_and_iris_must_be_well_formed ... ok
test registration::the_record_format_keys_cannot_be_prefixes ... ok
test registration::the_same_iri_may_add_terms_but_never_remove_them ... ok
test statements::a_curie_resolves_a_registered_prefix_and_names_an_unregistered_one ... ok
test statements::a_custom_key_must_be_a_valid_term_name ... ok
test statements::a_term_list_rejects_unknown_terms ... ok
test statements::an_extension_statement_is_never_a_dcterms_statement ... ok
test statements::an_unregistered_prefix_is_rejected_by_name ... ok
test statements::the_registry_keeps_the_dcterms_register_and_the_dc_mapping ... ok
test statements::without_a_registry_an_extension_statement_is_unregistered ... ok
test xmp::extension_statements_round_trip_through_xmp ... ok
test xmp::xmp_export_rejects_a_term_that_is_not_an_element_name ... ok
test xmp::xmp_export_rejects_an_unregistered_prefix_by_name ... ok
test xmp::xmp_import_reads_declarations_only_from_start_tags ... ok
test xmp::xmp_import_reads_a_namespace_by_its_iri_under_any_packet_prefix ... ok
test xmp::xmp_import_reads_every_packet_prefix_of_a_registered_iri_in_one_pass ... ok
test xmp::xmp_import_reads_registered_properties_nested_in_another ... ok
test xmp::xmp_import_skips_a_packet_prefix_bound_to_two_iris ... ok
test xmp::xmp_import_tokenizes_quoted_attributes_and_processing_instructions ... ok
test registration::registrations_and_term_lists_are_bounded ... ok

test result: ok. 47 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running tests/unit/register.rs (target/debug/deps/unit_register-3ca6720ba41fec11)

running 10 tests
test close_and_unmatched_terms_do_not_alias ... ok
test dc_title_maps_to_dcterms_title ... ok
test creator_is_accepted ... ok
test one_to_one_map_is_injective_both_ways ... ok
test one_to_one_map_matches_expected_table ... ok
test renamed_equivalents_map ... ok
test one_to_one_map_has_22_rows_of_registered_terms ... ok
test title_maps_to_schema_name_both_ways ... ok
test unknown_dc_name_does_not_map ... ok
test unknown_term_is_rejected ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/sidecar.rs (target/debug/deps/unit_sidecar-0261bf70275e1c43)

running 8 tests
test a_missing_parent_directory_is_a_backend_error ... ok
test a_git_working_tree_is_refused ... ok
test a_file_without_a_sidecar_loads_an_empty_record ... ok
test a_sidecar_that_is_not_utf8_is_an_error_not_a_lossy_record ... ok
test a_symlinked_staging_file_cannot_redirect_the_write ... ok
test save_replaces_the_earlier_record ... ok
test save_then_load_round_trips_beside_the_file ... ok
test a_symlinked_directory_cannot_leave_the_root ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests filesquid_metadata

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### Clippy and rustdoc

`cargo clippy -p filesquid-metadata --all-targets --locked -- -D warnings` with `--features cli`, with default features and with `--no-default-features --features ocfl`: exit 0 each, last line `Finished` with no warning. `cargo doc -p filesquid-metadata --no-deps --features cli --locked`: exit 0, no warning. `cargo fmt --all --check`: exit 0.

### The full hook

`FULL=1 bash scripts/pre-commit.sh` runs every suite of the workspace, the `wasm32` build checks of this crate among them, on the head commit. Its last line, with the head commit it was run on, is in the pull request description ([REVIEW.md](../../../../../../REVIEW.md) accepts either place).

## Coverage

No coverage report was produced, so finding 16 is not met. The repository sets no numeric coverage threshold, no Architecture Decision Record approves a coverage tool (`resources/architecture/` was searched for "coverage", "tarpaulin" and "llvm-cov"), none is installed, and no exemption is recorded. Adding a tool is a dependency decision that is the owner's. The reviewer's thread on pull request 218 is answered with this and left open for the owner.

## What was not run

- No coverage tool (above).
- Playwright and the desktop WebDriver suites run only as far as the hook runs them for this change scope; nothing in the UI packages changed.
- No performance test was added: the change adds checks that are linear in the lines of one record, which is capped at the store's record size.

## Sync Execution Report

- `apps/filesquid/crates/metadata/resources/srs.md` (MD-S-015): "registered" dropped and the open vocabulary stated; "the same field" is now "the same record"; the lowercase identifier rule, the binding of the identifier to its object, the lines by type, every `dcterms:isPartOf`, the purge order and the refusal of unknown top-level lines, with the owner's two answers verbatim; the ADR 041 citation reworded.
- `apps/filesquid/crates/metadata/resources/plan.md` (row MD-0.11): the same wording, and the Status line names this follow-up. No tick changed and no derived progress part was touched.
- `apps/filesquid/crates/metadata/README.md`: the section "Item state and the aggregate record".
- `apps/filesquid/crates/metadata/resources/tasks/Task-MD-0.11-Walkthrough.md`: three sentences now point here (readings 1 and 7, and the conflict row of the mapping).
- No ADR, PRD or product SRS change. ADR 041 Decision 10 still says "proposed bounds, owner to confirm"; that is for the owner.

## For the API rows that build on this one

`filesquid-api` (API-F2.36) must create each aggregate in the object `urn:uuid:<aggregate-id>` and pass that same identifier to `AggregateRecord::new`; any other pairing is refused with `AggregateError::BoundToOtherObject`. Identifiers it mints are already lowercase. New for it to map to refusals: `ItemError::PurgeBeforeDeletion` and `AggregateError::BoundToOtherObject`.

## Mocked Environment Variables

None.
