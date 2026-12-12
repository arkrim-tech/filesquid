# Task MD-0.11 malformed file records Walkthrough: three faults of a file record, and the review of an unreviewed commit

Task row: [MD-0.11](../plan.md), part of global Task FS-2.12 ([implementation plan](../../../../../../resources/implementation-plan.md#task-fs-2.12)). Earlier walkthroughs: [Task MD-0.11](./Task-MD-0.11-Walkthrough.md) and [its review findings](./Task-MD-0.11-review-findings-Walkthrough.md). Decision: [ADR 042](../../../../../../resources/architecture/042-aggregate-objects-and-parent-links.md). Scenarios: [`reusable_metadata_engine_F-052.feature`](../../tests/features/reusable_metadata_engine_F-052.feature).

This branch, `fix/md-0.11-malformed-file-records`, is a follow-up to row MD-0.11, which was merged through pull requests 218, 221, 222 and 224. It has no plan row of its own; the row's Status line names it. It has two parts.

## MD-S-015 Parent link, item state and the aggregate record

Both parts are against [MD-S-015](../srs.md).

### Part 1: a broken file record is malformed, not an unsupported schema

Owner decision of 2026-12-12, verbatim: "treat those file records as malformed". It answers the question pull request 224 left open (review thread of comment 4897147495, "case 5"): the file record answered `RecordError::UnsupportedSchema` for an unclosed front matter, for carriage returns at every line end and for a byte order mark.

What changed, in `src/file_record.rs` only:

- `FileRecord::from_markdown` asks the new `unreadable` why no front matter was found, where it used to answer `UnsupportedSchema` for every such text.
- `named_schema` reads the schema identifier a text names in the front matter it opens: after leading white space and byte order marks the first line is `---`, and a top-level `schema: <identifier>` line stands before the next line that starts with `---` (the line the file record's reader closes on) or before the end of the text. Lines are compared without trailing white space, so a carriage return hides nothing.
- `filesquid.original.v2` named that way: `RecordError::Malformed`. `filesquid.original.v1`: `RecordError::EarlierLayout`, as for an intact record of the earlier layout. Anything else: `RecordError::UnsupportedSchema`, as before.

No public signature changed. No error variant was added.

| Constraint (MD-S-015, owner decision 2026-12-12) | Test |
|---|---|
| A file record whose front matter is never closed is malformed | `unit_aggregate_record::a_file_record_that_is_unclosed_or_has_crlf_or_a_byte_order_mark_is_malformed`; scenario outline "A file record that is not written as the format writes it is reported as malformed" |
| A file record with CRLF line endings is malformed | the same test and outline |
| A file record with a byte order mark, alone or next to white space, is malformed | the same test and outline |
| The store reports such a record as malformed on a whole-record read, a whole-record save and a statements-only save, and writes no version | `unit_aggregate_store::a_broken_file_record_is_reported_as_malformed_and_never_written_over` |
| A statements-only save at the default `metadata.md` path does not replace such a record with plain statements | `unit_aggregate_store::a_broken_file_record_at_the_default_path_is_not_replaced_by_plain_statements` |
| A text that names no file record schema in its front matter (plain `metadata.md`, an aggregate record, another identifier, a schema line in the body) is still not a file record, broken in the same ways or not | `unit_aggregate_record::a_broken_text_that_names_no_file_record_schema_is_still_not_a_file_record`; scenario outline "A broken text that is not a file record is not reported as a malformed file record" |
| A broken `filesquid.original.v1` record is still the unsupported earlier layout | `unit_aggregate_record::a_broken_record_of_the_earlier_layout_is_still_reported_as_the_earlier_layout` |

Readings made where the owner's sentence left a choice:

1. **Which texts are "those file records".** A text is taken for a file record when it names `filesquid.original.v2` in the front matter it opens. Without that, a broken plain `metadata.md` or a broken aggregate record would be called a malformed file record, and the store would stop before the aggregate record's own check, which must have its turn (`statements_bytes` falls through to it only on `UnsupportedSchema`).
2. **The earlier layout.** A broken text that names `filesquid.original.v1` is reported as `EarlierLayout`, not as malformed: MD-S-015 has the crate read such a record "only to report it as an unsupported earlier layout", and it would be unsupported whole as well. Before this branch it was `UnsupportedSchema`.
3. **One more shape falls under the rule.** A text naming `filesquid.original.v2` whose opening line is `---` with trailing white space was `UnsupportedSchema` and is now `Malformed`: the reader finds no front matter in it, and the rule is stated on that. No text that was accepted before is refused now.
4. **Nothing else of the aggregate record's rules was applied.** See "Notes for the owner".

### Part 2: review of commit `d541591`

The last commit of pull request 224, `d541591`, was merged without a review by the external reviewer. It makes an aggregate record's front matter close only on a line that is exactly `---`, looks past white space and byte order marks in either order when it asks whether a text names the aggregate schema, and words MD-S-015 to match. It was reviewed here against ADR 042 and MD-S-015.

| What was checked | Result |
|---|---|
| `front_matter`: the opening is `---` and a line feed at the very start; the closing is a line that is exactly `---`, with a line feed or at the end of the text; the returned slice ends before the closing line; an empty front matter | Correct. A record without a final line feed reads and writes back with one |
| A line that only starts with `---` inside the front matter (`----`, `---notes`, `--- `, `---x:`) when a closing line follows | Correct: the line stays in the front matter and `check_lines` refuses it as malformed; `---x` cannot be a map, because an extension prefix starts with a lowercase letter |
| The statements reader `markdown::from_markdown`, which still splits at the first line that starts with `---`, against the stricter `front_matter` | No disagreement can be reached: every top-level line of the front matter that starts with `---` is refused before the statements are read, and indented lines cannot start with it. A `---` rule in the Markdown body stays in the body |
| `Header::read`: the schema line is checked before the carriage return, so a record of another schema with a carriage return is `UnsupportedSchema`, not a malformed aggregate | Correct |
| `check_schema_line` and `names_schema_line`: the `schema:` map of Schema.org, a quoted identifier, two schema lines, a tab before the key | Correct: the map and a quoted identifier do not name the schema; two lines are "given twice"; a tab makes a near miss, which is malformed |
| `unreadable`: which of its two messages a text gets | Correct |
| `names_schema`: white space and byte order marks before the opening line, in either order | Correct |
| `names_schema`: where the search for the schema line stops | **Wrong, fixed here.** See below |
| The words of MD-S-015, the README and the rustdoc against the code | Correct after the fix; MD-S-015 and the README now state the consequence of the closing rule |
| The five tests the commit added to `near_misses` | Read: each asserts `Malformed` from the parser and from every store path, and a single version afterwards. None is changed or weakened here; three shapes are added to the list |

**The finding.** `names_schema` compared lines without their trailing white space and stopped at the first that read `---`. `front_matter` closes only on a line that is exactly `---`. So a text with no closing line, in which a line of `--- ` or of `---` and a carriage return stood before the schema line, was answered `AggregateError::UnsupportedSchema`: "not an aggregate record". The store's statements-only read then read it as a plain `metadata.md`, and a statements-only save at the default path would have written over it. MD-S-015 says such a line closes nothing, so the schema line is in the front matter and the text is an aggregate record that never closes it: malformed. The fix makes `names_schema` stop only where `front_matter` closes.

| Constraint (MD-S-015) | Test |
|---|---|
| A text without a closing line is a malformed aggregate record when its schema line follows a line of `--- ` | `unit_aggregate_store::a_near_miss_of_an_aggregate_record_is_malformed_and_never_read_as_another_record` (three new shapes in `near_misses`: `--- `, `---` and a carriage return, and CRLF throughout); the row "no closing line and a near miss of one before the schema line" of the scenario outline "A malformed aggregate record is refused" |
| Only a line that is exactly `---` ends the search; a schema line after it is in the body | `unit_aggregate_store::only_a_line_that_is_exactly_three_hyphens_ends_the_search_for_the_schema_line` |

**A consequence of the fix, stated so that it is not found later.** In a text whose lines all end in a carriage return and a line feed, no line is exactly `---`, so nothing closes the front matter and every top-level line counts. A plain `metadata.md` with CRLF line endings whose Markdown body holds a top-level line `schema: filesquid.aggregate.v1` is therefore reported as a malformed aggregate record; before, it was read as a plain record. The other choice, to let `---` and a carriage return end the search, leaves the hole above open for that line. The refusal is the safe side: nothing is read wrongly or written over. A plain CRLF `metadata.md` without that line is unchanged (`a_text_that_does_not_name_the_aggregate_schema_in_its_front_matter_is_not_an_aggregate_record`).

## Review round 1 on pull request 226

The reviewer's review of head `be16cbc` had 4 findings.

| Finding | Outcome |
|---|---|
| P1 `file_record.rs`: `named_schema` stops at a line of `--- `, so a file record whose schema line follows such a line is `UnsupportedSchema`; stop only at a line that is exactly `---`, as `aggregate.rs` does | Answered, no code change. The file record's reader closes its front matter on the first line that starts with `---`, in every text and before this branch too, so for that reader the schema line of such a text is in the body and the text is a plain record. `named_schema` stops where that reader closes. Closing only on an exact line is a rule of the aggregate record that the owner's sentence does not put on the file record. It is note 1 below |
| P2 `file_record.rs`: a near miss of the schema line (`schema:filesquid.original.v2`, `Schema: ...`) is still `UnsupportedSchema` | Answered, no code change. The near-miss rule is case 4 of the owner's "yes, refuse all four", which MD-S-015 applies to the aggregate record only. `named_schema` reads the schema line as the file record's own reader does. It is note 4 below |
| P3 feature file: the step read "I read a aggregate record" | Fixed: the article comes from the example cell |
| P3 `file_record.rs`: the message of the new error said what a sound record has, not what is wrong | Fixed: the message names the fault |

## Review round 2 on pull request 226

The review of head `b09e4d1` had 1 finding: P2, the walkthrough cites a failed `filesquid-c2pa` run and passing reruns without their raw output. Fixed: the section "The one failed hook run" below holds them.

## Notes for the owner

Not changed here, because the task was limited to the two parts. Each was observed by running the reader on the text.

1. The file record's reader still accepts: a carriage return at the end of single lines when the opening line ends in a line feed; white space before the opening line; a closing line that only starts with `---` (`---notes`). The aggregate record refuses all three as malformed.
2. A statements-only read (`MetadataStore::load`, `read_record`) does not check a file record, by design of MD-S-008. It reads a broken file record of the three kinds above without complaint, as an empty record or as body text. The whole-record read and every save report it.
3. An aggregate record with a blank line in its front matter, or without the final line feed, is accepted and written back without the blank line and with the line feed. MD-S-015 asks an unchanged record to round-trip byte for byte, which holds for every record the crate writes.
4. A file record whose schema line is a near miss (`schema:filesquid.original.v2`, `Schema: filesquid.original.v2`) is not taken for a file record, intact or broken; the aggregate record reports its near misses as malformed. The reviewer asked for the same on the file record (round 1), and with note 1 it is the owner's to decide.
5. The test `unit_fetch::failure_logs_carry_no_secrets` of `filesquid-c2pa` failed once in a full hook run on this branch with an empty captured log, and passed in the run before, in ten reruns and in the run after. That crate is not touched here.
6. The coverage finding on pull requests 218 and 222 has no owner answer and is untouched.

## TDD: the tests failed first

All commands run from `apps/filesquid/` through `cargo_locked` ([shared Cargo target](../../../../../../.agents/rules/local-verification.md#shared-cargo-target)). Paths under the repository are written `<repo>`, the shared target directory `target/` and the temporary directory `<tmp>`. The runs below were made with the new tests and scenarios and none of the fixes.

### `cargo test -p filesquid-metadata --features ocfl --test unit_aggregate_record --locked` (before the fixes): exit 101

```text
    Finished `test` profile [unoptimized] target(s) in 0.12s
     Running tests/unit/aggregate_record.rs (target/debug/deps/unit_aggregate_record-cba32d85f38a07ba)

running 28 tests
test a_broken_text_that_names_no_file_record_schema_is_still_not_a_file_record ... ok
test a_broken_record_of_the_earlier_layout_is_still_reported_as_the_earlier_layout ... FAILED
test a_field_of_another_type_is_refused_even_when_null_or_empty ... ok
test a_file_record_that_is_unclosed_or_has_crlf_or_a_byte_order_mark_is_malformed ... FAILED
test a_file_record_is_written_as_filesquid_original_v2_with_its_item_state ... ok
test a_file_record_with_half_a_deleted_state_is_refused ... ok
test a_filesquid_original_v1_record_is_reported_as_an_earlier_layout ... ok
test a_file_record_whose_parent_and_is_part_of_disagree_is_refused ... ok
test a_later_type_name_is_accepted_and_a_malformed_one_refused ... ok
test a_file_record_without_a_parent_writes_an_empty_parent_and_no_is_part_of ... ok
test a_file_record_with_an_unknown_or_repeated_top_level_line_is_refused ... ok
test a_library_text_without_its_retention_line_is_refused ... ok
test a_virtual_collection_keeps_its_members_in_order_without_duplicates ... ok
test a_library_keeps_its_creation_record_and_a_retention_of_1_to_3650_days ... ok
test a_record_whose_purge_time_precedes_its_deletion_time_is_refused_on_read ... ok
test a_virtual_collection_text_without_its_member_list_is_refused ... ok
test a_text_that_gives_is_part_of_twice_is_refused_whichever_comes_last ... ok
test an_aggregate_record_with_an_unknown_or_repeated_top_level_line_is_refused ... ok
test an_aggregate_carries_the_same_item_state_as_a_file ... ok
test an_uppercase_uuid_is_refused_for_an_aggregate_a_parent_and_a_member ... ok
test an_unchanged_aggregate_record_round_trips_byte_for_byte_with_statements_and_a_body ... ok
test every_is_part_of_statement_must_name_the_parent ... ok
test each_built_in_type_makes_a_record_with_its_required_title ... ok
test the_setters_refuse_a_field_of_another_type_even_to_clear_it ... ok
test the_title_is_required_1_to_1024_bytes_and_not_blank ... ok
test the_original_name_class_withholds_an_aggregates_title ... ok
test the_two_spellings_of_the_schema_org_map_are_one_map ... ok
test member_100_001_of_a_virtual_collection_is_refused ... ok

failures:

---- a_broken_record_of_the_earlier_layout_is_still_reported_as_the_earlier_layout stdout ----

thread 'a_broken_record_of_the_earlier_layout_is_still_reported_as_the_earlier_layout' (3024) panicked at crates/metadata/tests/unit/aggregate_record.rs:162:9:
assertion `left == right` failed: an unclosed front matter
  left: Err(UnsupportedSchema)
 right: Err(EarlierLayout)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- a_file_record_that_is_unclosed_or_has_crlf_or_a_byte_order_mark_is_malformed stdout ----

thread 'a_file_record_that_is_unclosed_or_has_crlf_or_a_byte_order_mark_is_malformed' (3028) panicked at crates/metadata/tests/unit/aggregate_record.rs:123:9:
an unclosed front matter: Err(UnsupportedSchema)


failures:
    a_broken_record_of_the_earlier_layout_is_still_reported_as_the_earlier_layout
    a_file_record_that_is_unclosed_or_has_crlf_or_a_byte_order_mark_is_malformed

test result: FAILED. 26 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.50s

error: test failed, to rerun pass `-p filesquid-metadata --test unit_aggregate_record`
```

### `cargo test -p filesquid-metadata --features ocfl --test unit_aggregate_store --locked` (before the fixes): exit 101

The third failure is the finding of part 2. The test `only_a_line_that_is_exactly_three_hyphens_ends_the_search_for_the_schema_line` was added after this run.

```text
    Finished `test` profile [unoptimized] target(s) in 0.11s
     Running tests/unit/aggregate_store.rs (target/debug/deps/unit_aggregate_store-b0236a44c71d0a34)

running 23 tests
test a_commit_uses_the_callers_user_and_message_and_returns_its_receipt ... ok
test a_collection_can_be_saved_where_no_record_was ... ok
test a_broken_file_record_is_reported_as_malformed_and_never_written_over ... FAILED
test a_first_save_binds_the_records_identifier_to_its_object ... ok
test a_broken_file_record_at_the_default_path_is_not_replaced_by_plain_statements ... FAILED
test a_concurrent_change_of_another_field_of_the_same_record_is_a_conflict ... ok
test a_record_of_the_earlier_layout_is_reported_and_never_written_over ... ok
test a_save_cannot_change_the_identifier_and_an_aggregate_is_not_read_as_a_file ... ok
test a_concurrent_change_of_the_same_field_is_a_conflict_that_overwrites_nothing ... ok
test a_save_cannot_replace_another_kind_of_record ... ok
test a_statements_only_read_reports_a_malformed_aggregate_record ... ok
test a_stored_record_that_names_another_object_is_refused_on_read_and_never_extended ... ok
test a_text_that_does_not_name_the_aggregate_schema_in_its_front_matter_is_not_an_aggregate_record ... ok
test a_statements_only_save_keeps_the_aggregates_header_and_members ... ok
test an_aggregate_record_whose_front_matter_is_not_closed_is_reported_not_read_as_empty ... ok
test an_aggregate_object_holds_only_its_record_and_is_valid_ocfl ... ok
test an_edit_made_from_a_version_that_is_no_longer_the_head_is_a_conflict ... ok
test an_aggregate_record_with_carriage_returns_or_a_byte_order_mark_is_not_read_as_plain ... ok
test an_outgoing_copy_with_its_title_withheld_is_not_saved ... ok
test an_edit_whose_base_head_moved_is_rebased ... ok
test a_near_miss_of_an_aggregate_record_is_malformed_and_never_read_as_another_record ... FAILED
test moving_hiding_deleting_or_placing_a_file_writes_one_version_of_its_record ... ok
test every_change_is_exactly_one_version_and_an_unchanged_record_publishes_nothing ... ok

failures:

---- a_broken_file_record_is_reported_as_malformed_and_never_written_over stdout ----

thread 'a_broken_file_record_is_reported_as_malformed_and_never_written_over' (3069) panicked at crates/metadata/tests/unit/aggregate_store.rs:725:9:
an unclosed front matter: Some(Record(UnsupportedSchema))
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- a_broken_file_record_at_the_default_path_is_not_replaced_by_plain_statements stdout ----

thread 'a_broken_file_record_at_the_default_path_is_not_replaced_by_plain_statements' (3068) panicked at crates/metadata/tests/unit/aggregate_store.rs:757:9:
an unclosed front matter: None

---- a_near_miss_of_an_aggregate_record_is_malformed_and_never_read_as_another_record stdout ----

thread 'a_near_miss_of_an_aggregate_record_is_malformed_and_never_read_as_another_record' (3075) panicked at crates/metadata/tests/unit/aggregate_store.rs:842:9:
no closing line, and three hyphens and a space before the schema line: Err(UnsupportedSchema)


failures:
    a_broken_file_record_at_the_default_path_is_not_replaced_by_plain_statements
    a_broken_file_record_is_reported_as_malformed_and_never_written_over
    a_near_miss_of_an_aggregate_record_is_malformed_and_never_read_as_another_record

test result: FAILED. 20 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

error: test failed, to rerun pass `-p filesquid-metadata --test unit_aggregate_store`
```

### `cargo test -p filesquid-metadata --all-features --test features --locked` (before the fixes): exit 101

The skipped step is the UI scenario at the end of the feature, which has no step in this crate; it is skipped on `main` as well.

```text
   Compiling filesquid-ocfl v0.1.0 (<repo>/apps/filesquid/crates/ocfl)
   Compiling filesquid-metadata v0.1.0 (<repo>/apps/filesquid/crates/metadata)
    Finished `test` profile [unoptimized] target(s) in 6.32s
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
exported json to <tmp>/filesquid-metadata-features-3188-4.json
exported json to <tmp>/filesquid-metadata-features-3188-5.json
exported json to <tmp>/filesquid-metadata-features-3188-6.json
lido:title: namespace prefix lido is not registered
imported json from <tmp>/filesquid-metadata-features-3188-5.json: committed v2
   ✔  Then dcterms register and statement operations should be available
rico:title is a valid term
   ✔  And FileSquid catalog, recipe, C2PA, and collection-snapshot types should be absent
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
exported json to <tmp>/filesquid-metadata-features-3188-12.json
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
  Scenario Outline: A malformed aggregate record is refused
   ✔  When I make an aggregate record with no closing line and a near miss of one before the schema line
   ✘  Then the aggregate record should be refused as malformed
      Step failed:
      Defined: tests/features/reusable_metadata_engine_F-052.feature:293:5
      Matched: crates/metadata/tests/support/aggregate_steps.rs:397:1
      Step panicked. Captured output: assertion `left == right` failed
        left: Some("another refusal")
       right: Some("malformed")
  Scenario: A file record with a header field the format does not have is refused
   ✔  When I read a file record with a header field the format does not have
   ✔  Then the file record should be refused as malformed
  Scenario Outline: A file record that is not written as the format writes it is reported as malformed
   ✔  When I read a file record written with a front matter that is never closed
   ✘  Then the file record should be refused as malformed
      Step failed:
      Defined: tests/features/reusable_metadata_engine_F-052.feature:323:5
      Matched: crates/metadata/tests/support/aggregate_steps.rs:456:1
      Step panicked. Captured output: assertion `left == right` failed
        left: Some("an unsupported schema")
       right: Some("malformed")
  Scenario Outline: A file record that is not written as the format writes it is reported as malformed
   ✔  When I read a file record written with CRLF line endings
   ✘  Then the file record should be refused as malformed
      Step failed:
      Defined: tests/features/reusable_metadata_engine_F-052.feature:323:5
      Matched: crates/metadata/tests/support/aggregate_steps.rs:456:1
      Step panicked. Captured output: assertion `left == right` failed
        left: Some("an unsupported schema")
       right: Some("malformed")
  Scenario Outline: A file record that is not written as the format writes it is reported as malformed
   ✔  When I read a file record written with a byte order mark
   ✘  Then the file record should be refused as malformed
      Step failed:
      Defined: tests/features/reusable_metadata_engine_F-052.feature:323:5
      Matched: crates/metadata/tests/support/aggregate_steps.rs:456:1
      Step panicked. Captured output: assertion `left == right` failed
        left: Some("an unsupported schema")
       right: Some("malformed")
  Scenario Outline: A broken text that is not a file record is not reported as a malformed file record
   ✔  When I read a plain metadata.md with a front matter that is never closed as a file record
   ✔  Then the file record should be refused as an unsupported schema
  Scenario Outline: A broken text that is not a file record is not reported as a malformed file record
   ✔  When I read a plain metadata.md with CRLF line endings as a file record
   ✔  Then the file record should be refused as an unsupported schema
  Scenario Outline: A broken text that is not a file record is not reported as a malformed file record
   ✔  When I read a plain metadata.md with a byte order mark as a file record
   ✔  Then the file record should be refused as an unsupported schema
  Scenario Outline: A broken text that is not a file record is not reported as a malformed file record
   ✔  When I read a aggregate record with a front matter that is never closed as a file record
   ✔  Then the file record should be refused as an unsupported schema
  Scenario Outline: A broken text that is not a file record is not reported as a malformed file record
   ✔  When I read a aggregate record with CRLF line endings as a file record
   ✔  Then the file record should be refused as an unsupported schema
  Scenario Outline: A broken text that is not a file record is not reported as a malformed file record
   ✔  When I read a aggregate record with a byte order mark as a file record
   ✔  Then the file record should be refused as an unsupported schema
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
      Step skipped: tests/features/reusable_metadata_engine_F-052.feature:416:5
[Summary]
1 feature
98 scenarios (93 passed, 1 skipped, 4 failed)
277 steps (272 passed, 1 skipped, 4 failed)
error: test failed, to rerun pass `-p filesquid-metadata --test features`

Caused by:
  process didn't exit successfully: `target/debug/deps/features-ecabb71ca5fc2c98` (exit status: 1)
```

## Test runs after the fixes

### `cargo test -p filesquid-metadata --all-features --locked --no-fail-fast`: exit 0

```text
   Compiling filesquid-metadata v0.1.0 (<repo>/apps/filesquid/crates/metadata)
    Finished `test` profile [unoptimized] target(s) in 6.21s
     Running unittests src/lib.rs (target/debug/deps/filesquid_metadata-64e45866c6c55722)

running 3 tests
test tests::name_is_unknown ... ok
test tests::accrual_is_rejected_on_file ... ok
test tests::title_is_allowed ... ok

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
exported json to <tmp>/filesquid-metadata-features-5769-4.json
exported json to <tmp>/filesquid-metadata-features-5769-5.json
exported json to <tmp>/filesquid-metadata-features-5769-6.json
lido:title: namespace prefix lido is not registered
imported json from <tmp>/filesquid-metadata-features-5769-5.json: committed v2
   ✔  Then dcterms register and statement operations should be available
rico:title is a valid term
   ✔  And FileSquid catalog, recipe, C2PA, and collection-snapshot types should be absent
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
exported json to <tmp>/filesquid-metadata-features-5769-12.json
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
  Scenario Outline: A malformed aggregate record is refused
   ✔  When I make an aggregate record with no closing line and a near miss of one before the schema line
   ✔  Then the aggregate record should be refused as malformed
  Scenario: A file record with a header field the format does not have is refused
   ✔  When I read a file record with a header field the format does not have
   ✔  Then the file record should be refused as malformed
  Scenario Outline: A file record that is not written as the format writes it is reported as malformed
   ✔  When I read a file record written with a front matter that is never closed
   ✔  Then the file record should be refused as malformed
  Scenario Outline: A file record that is not written as the format writes it is reported as malformed
   ✔  When I read a file record written with CRLF line endings
   ✔  Then the file record should be refused as malformed
  Scenario Outline: A file record that is not written as the format writes it is reported as malformed
   ✔  When I read a file record written with a byte order mark
   ✔  Then the file record should be refused as malformed
  Scenario Outline: A broken text that is not a file record is not reported as a malformed file record
   ✔  When I read a plain metadata.md with a front matter that is never closed as a file record
   ✔  Then the file record should be refused as an unsupported schema
  Scenario Outline: A broken text that is not a file record is not reported as a malformed file record
   ✔  When I read a plain metadata.md with CRLF line endings as a file record
   ✔  Then the file record should be refused as an unsupported schema
  Scenario Outline: A broken text that is not a file record is not reported as a malformed file record
   ✔  When I read a plain metadata.md with a byte order mark as a file record
   ✔  Then the file record should be refused as an unsupported schema
  Scenario Outline: A broken text that is not a file record is not reported as a malformed file record
   ✔  When I read a aggregate record with a front matter that is never closed as a file record
   ✔  Then the file record should be refused as an unsupported schema
  Scenario Outline: A broken text that is not a file record is not reported as a malformed file record
   ✔  When I read a aggregate record with CRLF line endings as a file record
   ✔  Then the file record should be refused as an unsupported schema
  Scenario Outline: A broken text that is not a file record is not reported as a malformed file record
   ✔  When I read a aggregate record with a byte order mark as a file record
   ✔  Then the file record should be refused as an unsupported schema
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
      Step skipped: tests/features/reusable_metadata_engine_F-052.feature:416:5
[Summary]
1 feature
98 scenarios (97 passed, 1 skipped)
277 steps (276 passed, 1 skipped)
     Running tests/unit/aggregate_record.rs (target/debug/deps/unit_aggregate_record-134ceaa88aee25f7)

running 28 tests
test a_broken_record_of_the_earlier_layout_is_still_reported_as_the_earlier_layout ... ok
test a_broken_text_that_names_no_file_record_schema_is_still_not_a_file_record ... ok
test a_field_of_another_type_is_refused_even_when_null_or_empty ... ok
test a_file_record_that_is_unclosed_or_has_crlf_or_a_byte_order_mark_is_malformed ... ok
test a_file_record_is_written_as_filesquid_original_v2_with_its_item_state ... ok
test a_file_record_whose_parent_and_is_part_of_disagree_is_refused ... ok
test a_file_record_with_half_a_deleted_state_is_refused ... ok
test a_later_type_name_is_accepted_and_a_malformed_one_refused ... ok
test a_filesquid_original_v1_record_is_reported_as_an_earlier_layout ... ok
test a_file_record_with_an_unknown_or_repeated_top_level_line_is_refused ... ok
test a_file_record_without_a_parent_writes_an_empty_parent_and_no_is_part_of ... ok
test a_library_text_without_its_retention_line_is_refused ... ok
test a_virtual_collection_keeps_its_members_in_order_without_duplicates ... ok
test a_record_whose_purge_time_precedes_its_deletion_time_is_refused_on_read ... ok
test a_library_keeps_its_creation_record_and_a_retention_of_1_to_3650_days ... ok
test a_virtual_collection_text_without_its_member_list_is_refused ... ok
test a_text_that_gives_is_part_of_twice_is_refused_whichever_comes_last ... ok
test an_aggregate_record_with_an_unknown_or_repeated_top_level_line_is_refused ... ok
test an_aggregate_carries_the_same_item_state_as_a_file ... ok
test an_unchanged_aggregate_record_round_trips_byte_for_byte_with_statements_and_a_body ... ok
test every_is_part_of_statement_must_name_the_parent ... ok
test an_uppercase_uuid_is_refused_for_an_aggregate_a_parent_and_a_member ... ok
test each_built_in_type_makes_a_record_with_its_required_title ... ok
test the_setters_refuse_a_field_of_another_type_even_to_clear_it ... ok
test the_original_name_class_withholds_an_aggregates_title ... ok
test the_title_is_required_1_to_1024_bytes_and_not_blank ... ok
test the_two_spellings_of_the_schema_org_map_are_one_map ... ok
test member_100_001_of_a_virtual_collection_is_refused ... ok

test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.52s

     Running tests/unit/aggregate_store.rs (target/debug/deps/unit_aggregate_store-baf8c169bc34fcaf)

running 24 tests
test a_commit_uses_the_callers_user_and_message_and_returns_its_receipt ... ok
test a_collection_can_be_saved_where_no_record_was ... ok
test a_broken_file_record_at_the_default_path_is_not_replaced_by_plain_statements ... ok
test a_first_save_binds_the_records_identifier_to_its_object ... ok
test a_concurrent_change_of_another_field_of_the_same_record_is_a_conflict ... ok
test a_broken_file_record_is_reported_as_malformed_and_never_written_over ... ok
test a_concurrent_change_of_the_same_field_is_a_conflict_that_overwrites_nothing ... ok
test a_record_of_the_earlier_layout_is_reported_and_never_written_over ... ok
test a_save_cannot_change_the_identifier_and_an_aggregate_is_not_read_as_a_file ... ok
test a_save_cannot_replace_another_kind_of_record ... ok
test a_stored_record_that_names_another_object_is_refused_on_read_and_never_extended ... ok
test a_statements_only_read_reports_a_malformed_aggregate_record ... ok
test a_statements_only_save_keeps_the_aggregates_header_and_members ... ok
test a_text_that_does_not_name_the_aggregate_schema_in_its_front_matter_is_not_an_aggregate_record ... ok
test an_aggregate_object_holds_only_its_record_and_is_valid_ocfl ... ok
test an_aggregate_record_whose_front_matter_is_not_closed_is_reported_not_read_as_empty ... ok
test an_aggregate_record_with_carriage_returns_or_a_byte_order_mark_is_not_read_as_plain ... ok
test an_outgoing_copy_with_its_title_withheld_is_not_saved ... ok
test an_edit_made_from_a_version_that_is_no_longer_the_head_is_a_conflict ... ok
test an_edit_whose_base_head_moved_is_rebased ... ok
test only_a_line_that_is_exactly_three_hyphens_ends_the_search_for_the_schema_line ... ok
test moving_hiding_deleting_or_placing_a_file_writes_one_version_of_its_record ... ok
test every_change_is_exactly_one_version_and_an_unchanged_record_publishes_nothing ... ok
test a_near_miss_of_an_aggregate_record_is_malformed_and_never_read_as_another_record ... ok

test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

     Running tests/unit/cli.rs (target/debug/deps/unit_cli-f8eb104b4c651202)

running 31 tests
test csv_export_still_ignores_json_flags ... ok
test export_csv_contains_header ... ok
test export_xmp_writes_the_head_record ... ok
test a_registered_extension_statement_is_set_in_its_own_map ... ok
test a_separate_registry_object_is_named_with_registry ... ok
test extract_reads_a_plain_file_through_a_reader_into_metadata_md ... ok
test extract_refuses_a_path_and_a_logical_file_together ... ok
test extract_reports_a_missing_file ... ok
test help_lists_json_interchange ... ok
test help_prints_commands ... ok
test extract_reads_a_logical_file_through_filesquid_ocfl ... ok
test extension_statements_round_trip_through_cli_csv_and_xmp ... ok
test import_csv_and_xmp_commit_new_versions ... ok
test json_import_rejects_other_object_id ... ok
test extension_statements_round_trip_through_cli_json ... ok
test json_rejects_a_file_the_object_does_not_hold ... ok
test json_rejects_a_flag_as_the_id_value ... ok
test json_requires_file ... ok
test json_export_then_import_round_trips_through_metadata_md ... ok
test namespace_subcommands_refuse_extra_operands ... ok
test set_keeps_json_flag_names_as_literal_values ... ok
test json_import_rejects_digest_mismatch_and_publishes_nothing ... ok
test set_on_a_new_object_needs_an_identifier ... ok
test unknown_command_errors ... ok
test validate_name_fails ... ok
test set_rejects_an_unregistered_prefix_or_an_unlisted_term_by_name ... ok
test namespace_register_refuses_a_built_in_prefix_and_another_iri ... ok
test validate_title_ok ... ok
test set_and_get_round_trip_with_one_version_per_edit ... ok
test validate_reads_a_named_registry_without_an_object ... ok
test validate_reports_unregistered_prefixes ... ok

test result: ok. 31 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s

     Running tests/unit/csv.rs (target/debug/deps/unit_csv-d42996220894686a)

running 10 tests
test dcterms_title_header ... ok
test line_skips_id_column ... ok
test quoted_cell_maps_to_its_own_column ... ok
test physically_blank_lines_are_skipped ... ok
test quoted_whitespace_value_is_kept ... ok
test round_trip_keeps_commas ... ok
test round_trip_keeps_quotes ... ok
test round_trip_keeps_newlines ... ok
test unknown_dcterms_header_rejected ... ok
test unterminated_quote_is_rejected ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/extract.rs (target/debug/deps/unit_extract-f99b3a6eca7bbb0a)

running 13 tests
test a_name_that_only_starts_like_xmpmeta_is_not_a_packet ... ok
test a_reader_can_be_extracted_twice ... ok
test an_embedded_xmp_packet_maps_onto_dcterms ... ok
test an_unterminated_cdata_section_is_kept_as_written ... ok
test an_unterminated_xmp_packet_is_not_an_error ... ok
test bytes_without_an_xmp_packet_report_none ... ok
test an_unclosed_element_ends_the_scan_without_an_error ... ok
test bytes_without_tags_extract_nothing_and_are_not_an_error ... ok
test exif_from_bytes_sets_native_and_dcterms_statements ... ok
test whitespace_before_attributes_does_not_end_the_scan ... ok
test truncated_tag_blocks_are_not_an_error ... ok
test id3_from_a_reader_maps_title_and_artist ... ok
test xmp_values_decode_every_entity_reference_and_cdata ... ok

test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/file_record_store.rs (target/debug/deps/unit_file_record_store-39302c38ff4b30ab)

running 34 tests
test a_failed_import_leaves_its_change_set_so_a_retry_can_publish ... ok
test a_non_utf8_name_survives_the_store ... ok
test a_plain_metadata_md_is_unchanged_by_the_per_file_path ... ok
test a_re_import_must_cite_content_the_object_holds ... ok
test a_re_import_appends_an_entry_in_a_new_version_and_leaves_v1_untouched ... ok
test a_re_import_still_commits_the_callers_bound_files ... ok
test a_record_path_must_be_a_valid_logical_path ... ok
test a_record_saved_at_the_content_path_is_refused ... ok
test a_referenced_import_commits_its_record_without_content ... ok
test a_re_import_uses_the_callers_commit_options ... ok
test a_rename_is_a_new_version_that_changes_only_the_display_name ... ok
test a_save_that_changes_the_original_name_is_refused ... ok
test a_re_import_whose_original_is_replaced_before_its_commit_is_a_conflict ... ok
test a_save_that_changes_an_import_entry_is_refused_and_publishes_nothing ... ok
test an_entry_must_cite_the_object_and_the_path_of_the_file_it_is_committed_for ... ok
test an_import_without_its_staged_content_is_refused ... ok
test a_statements_only_save_without_a_file_record_is_refused ... ok
test appending_to_a_missing_record_is_refused ... ok
test a_save_that_removes_an_import_entry_is_refused ... ok
test a_statements_only_save_keeps_the_header_and_every_import_entry ... ok
test an_unchanged_record_publishes_nothing ... ok
test cited_version_and_scrub::an_import_commit_citing_another_version_is_a_conflict ... ok
test cited_version_and_scrub::a_re_import_citing_an_earlier_version_is_a_conflict ... ok
test cited_version_and_scrub::a_statements_edit_still_rebases_over_a_moved_head ... ok
test cited_version_and_scrub::the_store_refuses_to_append_an_entry_whose_source_name_is_withheld ... ok
test cited_version_and_scrub::the_store_refuses_to_import_a_scrubbed_record ... ok
test cited_version_and_scrub::a_re_import_that_would_rebase_is_a_retryable_conflict_that_publishes_nothing ... ok
test staged_content_that_is_not_the_verified_content_is_refused ... ok
test cited_version_and_scrub::an_import_commit_whose_cited_version_matches_publishes_it ... ok
test cited_version_and_scrub::the_store_refuses_to_save_a_scrubbed_record ... ok
test the_record_lives_beside_the_original_in_the_same_version_as_its_content ... ok
test cited_version_and_scrub::an_import_commit_that_would_rebase_is_a_retryable_conflict_that_publishes_nothing ... ok
test the_record_reads_back_exactly ... ok
test the_store_type_is_usable_with_the_default_commit_helper ... ok

test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

     Running tests/unit/file_ref.rs (target/debug/deps/unit_file_ref-dd696835047c0e18)

running 3 tests
test accessors_return_what_the_caller_supplied ... ok
test escaping_or_empty_logical_paths_are_rejected ... ok
test version_is_optional_and_object_id_may_be_empty ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/import_record.rs (target/debug/deps/unit_import_record-5ee2424307b19c23)

running 71 tests
test attribute_bounds::a_value_cut_short_has_an_incomplete_digest ... ok
test attribute_bounds::a_larger_value_is_kept_as_size_and_digest_only ... ok
test attribute_bounds::a_non_utf8_name_and_value_are_stored_as_base64 ... ok
test attribute_bounds::a_hand_built_entry_over_a_bound_is_rejected ... ok
test attribute_bounds::dropping_names_without_marking_truncation_is_rejected ... ok
test attribute_bounds::a_value_up_to_64_kib_is_stored_whole ... ok
test attribute_bounds::the_257th_name_is_refused_and_the_entry_is_marked_truncated ... ok
test entry_validation::a_managed_import_cites_its_logical_path_and_a_referenced_one_does_not ... ok
test entry_validation::an_unavailable_fact_serializes_with_its_reason ... ok
test entry_validation::an_unavailable_reported_size_is_allowed ... ok
test entry_validation::differing_reported_and_verified_sizes_are_rejected ... ok
test entry_validation::every_time_field_accepts_valid_timestamps ... ok
test attribute_bounds::the_read_budget_is_one_mebibyte_across_the_entry ... ok
test entry_validation::the_cited_size_must_be_the_verified_size ... ok
test entry_validation::json_round_trips_and_every_field_must_be_present ... ok
test entry_validation::every_time_field_must_be_rfc_3339_utc ... ok
test entry_validation::the_upload_profile_is_valid_and_lists_what_an_upload_cannot_know ... ok
test entry_validation::the_cited_digest_is_64_lowercase_hex_digits ... ok
test file_record::a_new_record_starts_with_the_original_name_as_its_display_name ... ok
test file_record::a_re_import_appends_and_leaves_earlier_entries_unchanged ... ok
test file_record::a_rename_changes_only_the_display_name ... ok
test file_record::a_missing_header_field_or_a_broken_entry_is_refused ... ok
test file_record::a_non_utf8_original_name_round_trips_exactly ... ok
test file_record::a_record_without_an_import_entry_is_invalid ... ok
test file_record::a_save_that_removes_an_import_entry_is_refused ... ok
test file_record::a_save_that_changes_an_import_entry_is_refused ... ok
test file_record::a_save_that_changes_the_original_name_is_refused ... ok
test file_record::names_and_types_are_validated ... ok
test file_record::a_wrong_or_missing_schema_is_refused ... ok
test file_record::statements_and_the_display_name_may_change ... ok
test file_record::markdown_round_trips_statements_body_and_imports ... ok
test file_record::with_statements_keeps_the_header_and_the_imports ... ok
test names::the_extension_is_what_follows_the_last_dot ... ok
test file_record::the_markdown_opens_with_the_schema_and_the_names ... ok
test names::the_record_name_is_the_file_uuid_plus_metadata_md ... ok
test names::the_stored_extension_is_one_to_sixteen_ascii_letters_or_digits ... ok
test original_name_class::a_header_name_unavailable_for_another_reason_is_malformed ... ok
test original_name_class::a_record_with_only_one_header_name_withheld_is_malformed ... ok
test original_name_class::a_record_scrub_applies_the_other_classes_to_every_entry ... ok
test original_name_class::a_renamed_display_name_is_withheld_too ... ok
test original_name_class::a_record_scrub_withholds_the_header_names_and_every_source_name ... ok
test original_name_class::a_scrubbed_record_cannot_be_renamed ... ok
test original_name_class::a_scrub_without_the_original_name_keeps_every_name ... ok
test original_name_class::an_entry_scrub_withholds_the_source_name ... ok
test original_name_class::every_class_includes_the_original_name ... ok
test original_name_class::a_source_name_is_known_and_never_empty_or_unavailable_for_another_reason ... ok
test projection_and_scrub::known_attributes_are_withheld_by_their_class_and_keep_name_and_size ... ok
test projection_and_scrub::each_identity_class_reaches_its_own_fields ... ok
test original_name_class::the_original_name_is_withheld_in_the_whole_record_or_nowhere ... ok
test projection_and_scrub::scrubbing_a_class_withholds_exactly_its_fields ... ok
test original_name_class::a_scrubbed_record_reads_back_as_scrubbed ... ok
test projection_and_scrub::scrubbing_every_class_leaves_no_identity_value ... ok
test raw_values::base64_follows_rfc_4648_vectors ... ok
test projection_and_scrub::the_projection_names_the_file_and_the_import_but_no_location_or_account ... ok
test raw_values::invalid_base64_or_an_unknown_encoding_is_refused ... ok
test raw_values::every_byte_value_round_trips ... ok
test raw_values::utf8_is_a_plain_string ... ok
test raw_values::other_bytes_are_base64_marked_with_their_encoding ... ok
test review_fixes::a_managed_entry_cites_a_valid_logical_path ... ok
test review_fixes::a_raw_envelope_with_a_duplicate_field_is_refused ... ok
test review_fixes::an_upload_keeps_a_utf8_extension_of_a_non_utf8_name ... ok
test review_fixes::an_extension_unrelated_to_the_original_name_is_refused ... ok
test review_fixes::an_upload_lists_the_missing_uti_as_unavailable_with_a_reason ... ok
test review_fixes::a_line_after_import_that_is_not_an_entry_is_refused_not_dropped ... ok
test review_fixes::stored_whole_values_cannot_exceed_the_bytes_the_entry_says_it_read ... ok
test review_fixes::the_display_name_is_transformed_once_for_the_projection ... ok
test review_fixes_three::a_digest_is_only_kept_for_a_value_over_64_kib ... ok
test review_fixes_two::a_refused_257th_name_still_marks_the_entry_truncated ... ok
test review_fixes::schema_org_statements_do_not_collide_with_the_record_schema_key ... ok
test review_fixes_two::a_whole_value_must_be_its_declared_size_and_a_digest_must_be_sha256_hex ... ok
test review_fixes::each_acquisition_gets_its_own_attribute_budget ... ok

test result: ok. 71 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/isolation.rs (target/debug/deps/unit_isolation-fe89ed4e9fb9abd2)

running 4 tests
test default_features_exclude_filesquid_ocfl ... ok
test excludes_hosts_codecs_and_filesquid_core ... ok
test filesquid_ocfl_is_an_optional_dependency ... ok
test the_ocfl_feature_enables_the_optional_dependency ... ok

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
test quotes_and_backslashes_survive_metadata_md ... ok
test line_breaks_survive_metadata_md ... ok
test yaml_front_matter_round_trip ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/namespace.rs (target/debug/deps/unit_namespace-7b9ef4455f2c009e)

running 47 tests
test csv::a_csv_header_outside_a_term_list_is_rejected ... ok
test csv::a_csv_header_line_resolves_registered_prefixes ... ok
test csv::a_csv_header_with_an_unregistered_prefix_is_rejected_by_name ... ok
test csv::extension_statements_round_trip_through_csv ... ok
test markdown::a_blank_line_inside_a_map_keeps_the_map_open ... ok
test json::json_import_rejects_a_term_outside_the_list ... ok
test json::extension_statements_round_trip_through_json ... ok
test json::json_import_applies_the_registry ... ok
test markdown::each_extension_prefix_is_its_own_yaml_map ... ok
test markdown::a_map_of_an_unregistered_prefix_is_kept_on_read ... ok
test markdown::only_indented_lines_belong_to_a_map ... ok
test markdown::extension_statements_round_trip_unchanged ... ok
test persistence::a_registry_save_may_only_add ... ok
test persistence::a_stored_registration_that_breaks_a_rule_is_refused_on_read ... ok
test persistence::a_malformed_registry_record_is_refused ... ok
test registration::a_built_in_iri_cannot_be_registered_under_another_prefix ... ok
test registration::a_custom_namespace_cannot_become_an_extension ... ok
test registration::a_distribution_registers_an_extension_with_a_term_list ... ok
test registration::a_module_registers_an_extension_without_a_term_list ... ok
test persistence::the_registry_round_trips_through_its_markdown_record ... ok
test registration::an_identical_re_registration_changes_nothing ... ok
test registration::an_iri_belongs_to_one_prefix ... ok
test registration::a_term_list_cannot_be_dropped_and_an_open_namespace_cannot_gain_one ... ok
test registration::an_owner_declares_a_custom_namespace_of_free_keys ... ok
test registration::duplicate_terms_in_a_list_are_refused ... ok
test registration::re_registering_a_prefix_with_another_iri_is_rejected ... ok
test registration::the_built_in_namespaces_cannot_be_redefined ... ok
test registration::the_record_format_keys_cannot_be_prefixes ... ok
test registration::the_same_iri_may_add_terms_but_never_remove_them ... ok
test registration::prefixes_terms_and_iris_must_be_well_formed ... ok
test statements::a_curie_resolves_a_registered_prefix_and_names_an_unregistered_one ... ok
test statements::a_custom_key_must_be_a_valid_term_name ... ok
test statements::a_term_list_rejects_unknown_terms ... ok
test statements::an_extension_statement_is_never_a_dcterms_statement ... ok
test statements::the_registry_keeps_the_dcterms_register_and_the_dc_mapping ... ok
test statements::an_unregistered_prefix_is_rejected_by_name ... ok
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
test a_new_registration_is_a_new_version ... ok
test an_unchanged_registry_publishes_nothing ... ok
test a_registration_is_committed_in_one_version_and_read_back ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/register.rs (target/debug/deps/unit_register-1d1bd7704156580b)

running 10 tests
test close_and_unmatched_terms_do_not_alias ... ok
test creator_is_accepted ... ok
test dc_title_maps_to_dcterms_title ... ok
test one_to_one_map_has_22_rows_of_registered_terms ... ok
test one_to_one_map_is_injective_both_ways ... ok
test one_to_one_map_matches_expected_table ... ok
test title_maps_to_schema_name_both_ways ... ok
test unknown_dc_name_does_not_map ... ok
test renamed_equivalents_map ... ok
test unknown_term_is_rejected ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/sidecar.rs (target/debug/deps/unit_sidecar-30b3633ae5cccd94)

running 8 tests
test a_git_working_tree_is_refused ... ok
test a_file_without_a_sidecar_loads_an_empty_record ... ok
test a_missing_parent_directory_is_a_backend_error ... ok
test a_sidecar_that_is_not_utf8_is_an_error_not_a_lossy_record ... ok
test a_symlinked_directory_cannot_leave_the_root ... ok
test a_symlinked_staging_file_cannot_redirect_the_write ... ok
test save_replaces_the_earlier_record ... ok
test save_then_load_round_trips_beside_the_file ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/store.rs (target/debug/deps/unit_store-fb779e1e78634665)

running 29 tests
test a_committed_record_that_is_not_utf8_is_an_error ... ok
test a_csv_line_break_survives_commit_and_load ... ok
test a_missing_object_or_metadata_md_is_an_empty_record ... ok
test a_head_without_its_version_inventory_stays_refused ... ok
test a_stale_change_set_of_this_writer_is_discarded_before_staging ... ok
test an_object_root_that_could_escape_is_an_invalid_path ... ok
test an_edit_never_modifies_an_earlier_version ... ok
test a_pinned_version_that_is_not_the_head_is_a_conflict ... ok
test an_unchanged_record_publishes_nothing ... ok
test commit_options::a_failing_bound_file_function_publishes_nothing ... ok
test commit_options::user_message_and_bound_files_are_committed_in_the_same_version ... ok
test commit_options::a_no_op_save_commits_nothing_and_binds_no_files ... ok
test commit_options::without_options_the_store_keeps_its_stand_alone_defaults ... ok
test local_object::a_git_working_tree_is_refused ... ok
test local_object::a_new_object_directory_needs_an_identifier ... ok
test file_sha256_hashes_the_logical_file_through_filesquid_ocfl ... ok
test local_object::another_identifier_is_refused ... ok
test each_edit_commits_exactly_one_new_version ... ok
test local_object::each_save_is_a_new_version_of_a_valid_object ... ok
test metadata_md_is_a_logical_file_inside_a_version ... ok
test commit_options::a_rebased_edit_regenerates_its_bound_file_for_the_new_version ... ok
test reading_a_root_that_holds_another_object_is_refused ... ok
test local_object::an_edit_from_a_head_another_writer_moved_is_a_conflict ... ok
test staging_is_cleared_after_each_edit ... ok
test per_edit_versions_on_a_filesystem_backend ... ok
test local_object::the_digest_of_a_missing_logical_file_is_an_error ... ok
test the_first_edit_of_a_new_object_creates_v1 ... ok
test two_local_objects_in_one_process_stage_apart ... ok
test records_larger_than_one_put_round_trip ... ok

test result: ok. 29 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.59s

   Doc-tests filesquid_metadata

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### `cargo test -p filesquid-metadata --locked --no-fail-fast` (default features): exit 0

```text
   Compiling filesquid-metadata v0.1.0 (<repo>/apps/filesquid/crates/metadata)
    Finished `test` profile [unoptimized] target(s) in 2.16s
     Running unittests src/lib.rs (target/debug/deps/filesquid_metadata-789ba0773cfdf0fb)

running 3 tests
test tests::accrual_is_rejected_on_file ... ok
test tests::name_is_unknown ... ok
test tests::title_is_allowed ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/aggregate_record.rs (target/debug/deps/unit_aggregate_record-c42df5282434fb91)

running 28 tests
test a_broken_text_that_names_no_file_record_schema_is_still_not_a_file_record ... ok
test a_broken_record_of_the_earlier_layout_is_still_reported_as_the_earlier_layout ... ok
test a_field_of_another_type_is_refused_even_when_null_or_empty ... ok
test a_file_record_that_is_unclosed_or_has_crlf_or_a_byte_order_mark_is_malformed ... ok
test a_file_record_whose_parent_and_is_part_of_disagree_is_refused ... ok
test a_file_record_is_written_as_filesquid_original_v2_with_its_item_state ... ok
test a_file_record_with_half_a_deleted_state_is_refused ... ok
test a_later_type_name_is_accepted_and_a_malformed_one_refused ... ok
test a_filesquid_original_v1_record_is_reported_as_an_earlier_layout ... ok
test a_library_text_without_its_retention_line_is_refused ... ok
test a_file_record_without_a_parent_writes_an_empty_parent_and_no_is_part_of ... ok
test a_file_record_with_an_unknown_or_repeated_top_level_line_is_refused ... ok
test a_record_whose_purge_time_precedes_its_deletion_time_is_refused_on_read ... ok
test a_virtual_collection_keeps_its_members_in_order_without_duplicates ... ok
test a_virtual_collection_text_without_its_member_list_is_refused ... ok
test a_text_that_gives_is_part_of_twice_is_refused_whichever_comes_last ... ok
test a_library_keeps_its_creation_record_and_a_retention_of_1_to_3650_days ... ok
test an_aggregate_carries_the_same_item_state_as_a_file ... ok
test an_aggregate_record_with_an_unknown_or_repeated_top_level_line_is_refused ... ok
test an_unchanged_aggregate_record_round_trips_byte_for_byte_with_statements_and_a_body ... ok
test an_uppercase_uuid_is_refused_for_an_aggregate_a_parent_and_a_member ... ok
test every_is_part_of_statement_must_name_the_parent ... ok
test each_built_in_type_makes_a_record_with_its_required_title ... ok
test the_setters_refuse_a_field_of_another_type_even_to_clear_it ... ok
test the_original_name_class_withholds_an_aggregates_title ... ok
test the_title_is_required_1_to_1024_bytes_and_not_blank ... ok
test the_two_spellings_of_the_schema_org_map_are_one_map ... ok
test member_100_001_of_a_virtual_collection_is_refused ... ok

test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.51s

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
test bytes_without_an_xmp_packet_report_none ... ok
test an_unclosed_element_ends_the_scan_without_an_error ... ok
test bytes_without_tags_extract_nothing_and_are_not_an_error ... ok
test exif_from_bytes_sets_native_and_dcterms_statements ... ok
test truncated_tag_blocks_are_not_an_error ... ok
test id3_from_a_reader_maps_title_and_artist ... ok
test whitespace_before_attributes_does_not_end_the_scan ... ok
test xmp_values_decode_every_entity_reference_and_cdata ... ok

test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/file_ref.rs (target/debug/deps/unit_file_ref-b05042a76a78a3ce)

running 3 tests
test accessors_return_what_the_caller_supplied ... ok
test escaping_or_empty_logical_paths_are_rejected ... ok
test version_is_optional_and_object_id_may_be_empty ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/import_record.rs (target/debug/deps/unit_import_record-ec039212225107d2)

running 71 tests
test attribute_bounds::a_value_cut_short_has_an_incomplete_digest ... ok
test attribute_bounds::a_larger_value_is_kept_as_size_and_digest_only ... ok
test attribute_bounds::a_non_utf8_name_and_value_are_stored_as_base64 ... ok
test attribute_bounds::a_value_up_to_64_kib_is_stored_whole ... ok
test attribute_bounds::dropping_names_without_marking_truncation_is_rejected ... ok
test attribute_bounds::a_hand_built_entry_over_a_bound_is_rejected ... ok
test attribute_bounds::the_257th_name_is_refused_and_the_entry_is_marked_truncated ... ok
test entry_validation::a_managed_import_cites_its_logical_path_and_a_referenced_one_does_not ... ok
test entry_validation::an_unavailable_fact_serializes_with_its_reason ... ok
test entry_validation::an_unavailable_reported_size_is_allowed ... ok
test entry_validation::differing_reported_and_verified_sizes_are_rejected ... ok
test attribute_bounds::the_read_budget_is_one_mebibyte_across_the_entry ... ok
test entry_validation::json_round_trips_and_every_field_must_be_present ... ok
test entry_validation::every_time_field_accepts_valid_timestamps ... ok
test entry_validation::the_cited_digest_is_64_lowercase_hex_digits ... ok
test entry_validation::the_cited_size_must_be_the_verified_size ... ok
test entry_validation::the_upload_profile_is_valid_and_lists_what_an_upload_cannot_know ... ok
test file_record::a_new_record_starts_with_the_original_name_as_its_display_name ... ok
test file_record::a_re_import_appends_and_leaves_earlier_entries_unchanged ... ok
test entry_validation::every_time_field_must_be_rfc_3339_utc ... ok
test file_record::a_missing_header_field_or_a_broken_entry_is_refused ... ok
test file_record::a_record_without_an_import_entry_is_invalid ... ok
test file_record::a_non_utf8_original_name_round_trips_exactly ... ok
test file_record::a_rename_changes_only_the_display_name ... ok
test file_record::a_save_that_removes_an_import_entry_is_refused ... ok
test file_record::a_wrong_or_missing_schema_is_refused ... ok
test file_record::a_save_that_changes_an_import_entry_is_refused ... ok
test file_record::a_save_that_changes_the_original_name_is_refused ... ok
test file_record::statements_and_the_display_name_may_change ... ok
test file_record::names_and_types_are_validated ... ok
test file_record::markdown_round_trips_statements_body_and_imports ... ok
test names::the_extension_is_what_follows_the_last_dot ... ok
test names::the_record_name_is_the_file_uuid_plus_metadata_md ... ok
test file_record::with_statements_keeps_the_header_and_the_imports ... ok
test file_record::the_markdown_opens_with_the_schema_and_the_names ... ok
test names::the_stored_extension_is_one_to_sixteen_ascii_letters_or_digits ... ok
test original_name_class::a_record_with_only_one_header_name_withheld_is_malformed ... ok
test original_name_class::a_header_name_unavailable_for_another_reason_is_malformed ... ok
test original_name_class::a_record_scrub_applies_the_other_classes_to_every_entry ... ok
test original_name_class::a_scrubbed_record_cannot_be_renamed ... ok
test original_name_class::a_renamed_display_name_is_withheld_too ... ok
test original_name_class::a_record_scrub_withholds_the_header_names_and_every_source_name ... ok
test original_name_class::a_scrub_without_the_original_name_keeps_every_name ... ok
test original_name_class::every_class_includes_the_original_name ... ok
test original_name_class::an_entry_scrub_withholds_the_source_name ... ok
test projection_and_scrub::each_identity_class_reaches_its_own_fields ... ok
test original_name_class::a_scrubbed_record_reads_back_as_scrubbed ... ok
test original_name_class::a_source_name_is_known_and_never_empty_or_unavailable_for_another_reason ... ok
test projection_and_scrub::known_attributes_are_withheld_by_their_class_and_keep_name_and_size ... ok
test projection_and_scrub::scrubbing_a_class_withholds_exactly_its_fields ... ok
test projection_and_scrub::the_projection_names_the_file_and_the_import_but_no_location_or_account ... ok
test projection_and_scrub::scrubbing_every_class_leaves_no_identity_value ... ok
test original_name_class::the_original_name_is_withheld_in_the_whole_record_or_nowhere ... ok
test raw_values::base64_follows_rfc_4648_vectors ... ok
test raw_values::invalid_base64_or_an_unknown_encoding_is_refused ... ok
test raw_values::other_bytes_are_base64_marked_with_their_encoding ... ok
test raw_values::every_byte_value_round_trips ... ok
test raw_values::utf8_is_a_plain_string ... ok
test review_fixes::a_managed_entry_cites_a_valid_logical_path ... ok
test review_fixes::a_raw_envelope_with_a_duplicate_field_is_refused ... ok
test review_fixes::an_extension_unrelated_to_the_original_name_is_refused ... ok
test review_fixes::an_upload_keeps_a_utf8_extension_of_a_non_utf8_name ... ok
test review_fixes::an_upload_lists_the_missing_uti_as_unavailable_with_a_reason ... ok
test review_fixes::stored_whole_values_cannot_exceed_the_bytes_the_entry_says_it_read ... ok
test review_fixes::a_line_after_import_that_is_not_an_entry_is_refused_not_dropped ... ok
test review_fixes::the_display_name_is_transformed_once_for_the_projection ... ok
test review_fixes_three::a_digest_is_only_kept_for_a_value_over_64_kib ... ok
test review_fixes_two::a_refused_257th_name_still_marks_the_entry_truncated ... ok
test review_fixes::schema_org_statements_do_not_collide_with_the_record_schema_key ... ok
test review_fixes_two::a_whole_value_must_be_its_declared_size_and_a_digest_must_be_sha256_hex ... ok
test review_fixes::each_acquisition_gets_its_own_attribute_budget ... ok

test result: ok. 71 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/isolation.rs (target/debug/deps/unit_isolation-c4581b79a6d08eb3)

running 4 tests
test default_features_exclude_filesquid_ocfl ... ok
test excludes_hosts_codecs_and_filesquid_core ... ok
test filesquid_ocfl_is_an_optional_dependency ... ok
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
test csv::a_csv_header_outside_a_term_list_is_rejected ... ok
test csv::a_csv_header_line_resolves_registered_prefixes ... ok
test csv::a_csv_header_with_an_unregistered_prefix_is_rejected_by_name ... ok
test csv::extension_statements_round_trip_through_csv ... ok
test json::extension_statements_round_trip_through_json ... ok
test json::json_import_rejects_a_term_outside_the_list ... ok
test json::json_import_applies_the_registry ... ok
test markdown::a_blank_line_inside_a_map_keeps_the_map_open ... ok
test markdown::a_map_of_an_unregistered_prefix_is_kept_on_read ... ok
test markdown::each_extension_prefix_is_its_own_yaml_map ... ok
test markdown::extension_statements_round_trip_unchanged ... ok
test markdown::only_indented_lines_belong_to_a_map ... ok
test persistence::a_stored_registration_that_breaks_a_rule_is_refused_on_read ... ok
test persistence::a_registry_save_may_only_add ... ok
test persistence::a_malformed_registry_record_is_refused ... ok
test registration::a_built_in_iri_cannot_be_registered_under_another_prefix ... ok
test registration::a_custom_namespace_cannot_become_an_extension ... ok
test persistence::the_registry_round_trips_through_its_markdown_record ... ok
test registration::a_distribution_registers_an_extension_with_a_term_list ... ok
test registration::a_module_registers_an_extension_without_a_term_list ... ok
test registration::an_identical_re_registration_changes_nothing ... ok
test registration::a_term_list_cannot_be_dropped_and_an_open_namespace_cannot_gain_one ... ok
test registration::an_iri_belongs_to_one_prefix ... ok
test registration::an_owner_declares_a_custom_namespace_of_free_keys ... ok
test registration::duplicate_terms_in_a_list_are_refused ... ok
test registration::re_registering_a_prefix_with_another_iri_is_rejected ... ok
test registration::the_built_in_namespaces_cannot_be_redefined ... ok
test registration::the_record_format_keys_cannot_be_prefixes ... ok
test registration::prefixes_terms_and_iris_must_be_well_formed ... ok
test registration::the_same_iri_may_add_terms_but_never_remove_them ... ok
test statements::a_curie_resolves_a_registered_prefix_and_names_an_unregistered_one ... ok
test statements::a_custom_key_must_be_a_valid_term_name ... ok
test statements::an_extension_statement_is_never_a_dcterms_statement ... ok
test statements::a_term_list_rejects_unknown_terms ... ok
test statements::an_unregistered_prefix_is_rejected_by_name ... ok
test statements::without_a_registry_an_extension_statement_is_unregistered ... ok
test statements::the_registry_keeps_the_dcterms_register_and_the_dc_mapping ... ok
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

     Running tests/unit/register.rs (target/debug/deps/unit_register-3ca6720ba41fec11)

running 10 tests
test close_and_unmatched_terms_do_not_alias ... ok
test dc_title_maps_to_dcterms_title ... ok
test one_to_one_map_has_22_rows_of_registered_terms ... ok
test creator_is_accepted ... ok
test one_to_one_map_is_injective_both_ways ... ok
test one_to_one_map_matches_expected_table ... ok
test renamed_equivalents_map ... ok
test title_maps_to_schema_name_both_ways ... ok
test unknown_dc_name_does_not_map ... ok
test unknown_term_is_rejected ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/sidecar.rs (target/debug/deps/unit_sidecar-0261bf70275e1c43)

running 8 tests
test a_git_working_tree_is_refused ... ok
test a_sidecar_that_is_not_utf8_is_an_error_not_a_lossy_record ... ok
test a_file_without_a_sidecar_loads_an_empty_record ... ok
test a_missing_parent_directory_is_a_backend_error ... ok
test a_symlinked_directory_cannot_leave_the_root ... ok
test a_symlinked_staging_file_cannot_redirect_the_write ... ok
test save_then_load_round_trips_beside_the_file ... ok
test save_replaces_the_earlier_record ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests filesquid_metadata

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### Clippy and rustdoc

`cargo clippy --workspace --all-targets --locked -- -D warnings`: exit 0, no warning. `cargo clippy -p filesquid-metadata --all-targets --all-features --locked -- -D warnings`: exit 0, no warning. `cargo doc --workspace --no-deps --locked`: exit 0. `cargo fmt --all --check`: exit 0.

### The full hook

`FULL=1 bash scripts/pre-commit.sh` runs every suite of the workspace, the `wasm32` build checks of this crate among them, on the head commit. It passed on commit `541ff8e` with `Test scope: full`. `origin/main` (pull request 225, the checklist rule) was then merged without a conflict, before the first push, and the hook was run again on the head. That run's "Test scope:" line, with the head commit it was run on, is in the pull request description ([REVIEW.md](../../../../../../REVIEW.md) accepts either place).

### The one failed hook run: `filesquid-c2pa`, `unit_fetch::failure_logs_carry_no_secrets`

`FULL=1 bash scripts/pre-commit.sh` on head `be16cbc`, second run on this branch: exit 1. The part of its output for that test binary, and the hook's last lines:

```text
     Running tests/unit/fetch.rs (target/debug/deps/unit_fetch-73e0fbac011217d2)

running 15 tests
test bounded_body_keeps_nothing_of_an_overflowing_chunk ... ok
test bounded_body_accepts_exactly_the_cap ... ok
test bounded_fetch_rejects_a_fetcher_that_ignores_the_cap ... ok
test bounded_fetch_returns_a_response_within_the_bound ... ok
test default_bound_is_sixteen_mebibytes ... ok
test caller_failures_pass_through_with_a_category ... ok
test get_request_carries_purpose_and_bound ... ok
test offline_and_too_large_have_categories ... ok
test offline_fetcher_refuses_every_request ... ok
test post_request_carries_body_and_content_type ... ok
test redacted_origin_drops_userinfo_path_query_and_fragment ... ok
test redacted_origin_hides_text_that_is_not_a_url ... ok
test redacted_origin_rejects_control_and_whitespace_in_the_host ... ok
test failure_logs_carry_no_secrets ... FAILED
test streaming_fetcher_stops_reading_at_the_cap ... ok

failures:

---- failure_logs_carry_no_secrets stdout ----

thread 'failure_logs_carry_no_secrets' (32560) panicked at crates/c2pa/tests/unit/fetch.rs:281:5:

note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    failure_logs_carry_no_secrets

test result: FAILED. 14 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `-p filesquid-c2pa --test unit_fetch`
❌ Workspace tests failed (82s).
🚨 VALIDATION FAILED (test scope: full): fix the lint or test failures listed above before committing.
❌ pre-commit failed: Lint and Test Validation (test scope: full)
```

The assertion at `fetch.rs:281` is `log.contains("https://cdn.example.org")` with the captured log as its message, and the message is empty: nothing was captured.

The same test binary was then run ten times, `cargo test -p filesquid-c2pa --test unit_fetch --locked` from `apps/filesquid/`, each run filtered to its result line. The ten lines:

```text
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Only those lines of the ten reruns were kept; their full output was not saved. The full hook then passed on the same head `be16cbc` (`✅ All Pre-Commit Hooks Passed! Test scope: full (451s)`), as it had on `541ff8e` before the merge of `origin/main`, and again on `b09e4d1`. The cause was not investigated: the crate is outside this task.

## Coverage

No coverage report was produced. No Architecture Decision Record approves a coverage tool, none is installed, the repository sets no threshold, and the owner has not answered the open finding on pull requests 218 and 222 (Task FS-2.11). The tables above name the tests of each constraint instead.

## What was not run

- No coverage tool (above).
- No performance test was added: the two new functions are one pass over the lines of one record.
- Nothing in the UI packages changed; their suites ran only as far as the full hook runs them.

## Sync Execution Report

- `apps/filesquid/crates/metadata/resources/srs.md` (MD-S-015): the sentence that left the file record's case open now holds the owner's decision verbatim with its date and the rule; the closing rule of the aggregate record states its consequence.
- `apps/filesquid/crates/metadata/resources/plan.md` (row MD-0.11): the Status line names this follow-up. No tick changed.
- `apps/filesquid/crates/metadata/README.md`: the section "Item state and the aggregate record".
- `resources/implementation-plan-checklist.md` is not edited (owner decision 2026-12-12, verbatim: "Add a rule to skip having to update the implementation checklist which keeps causing merge conflicts. You can update it at the very end when all PRs are merged."). No derived progress part was touched.
- No ADR, PRD or product SRS change.

## For the API rows that build on this one

No public signature of `filesquid-metadata` changed and no error variant was added. `filesquid-api` (API-F2.36) may now see `RecordError::Malformed` or `RecordError::EarlierLayout` from `FileRecord::from_markdown` and the store's file record paths where it saw `RecordError::UnsupportedSchema` for a broken file record, and `AggregateError::Malformed` where it saw `AggregateError::UnsupportedSchema` for the one shape of part 2.

## Mocked Environment Variables

None.
