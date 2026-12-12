# Task MD-0.11 Walkthrough: Parent link, item state and the aggregate record

Task row: [MD-0.11](../plan.md), part of global Task FS-2.12 ([implementation plan](../../../../../../resources/implementation-plan.md#task-fs-2.12)). Decision: [ADR 042](../../../../../../resources/architecture/042-aggregate-objects-and-parent-links.md). Scenarios: [`reusable_metadata_engine_F-052.feature`](../../tests/features/reusable_metadata_engine_F-052.feature).

## Summary of changes

- **`src/item.rs` (new):** `ItemState`, the state a file or an aggregate keeps in its own record: `parent_id` (a UUID v4, or empty), the `hidden` flag, the deleted state (`deleted_at` and `purge_after`, RFC 3339 UTC, both or neither) and the listing order key (1 to 64 bytes of `[0-9A-Za-z]`, compared bytewise). `order_key_between` chooses a key between two neighbours, and `compare_siblings` is the listing order.
- **`src/file_record.rs`:** the file record is written as `filesquid.original.v2` with the five item state lines in its header. A `filesquid.original.v1` record is never written and reads as `RecordError::EarlierLayout`. A non-empty `parent_id` is also written as `dcterms:isPartOf` = `urn:uuid:<parent-id>`; a text or an edit in which the two disagree is refused.
- **`src/aggregate.rs` (new):** `AggregateRecord`, the record `<aggregate-uuid>.metadata.md` with the schema identifier `filesquid.aggregate.v1`: identifier, type, item state, required `dcterms:title`, descriptive statements, a library's creation record and retention period, a virtual collection's ordered members, the codec, the checks and the outgoing copy.
- **`src/store/ocfl.rs`:** `commit_aggregate_record_with` and `read_aggregate_record`; a statements-only save keeps an aggregate's header and members; an edited record is checked before it is committed.
- **`src/namespace.rs`:** the new header keys are reserved, so no extension namespace can take one.
- **Tests:** `unit_item_state` (8), `unit_aggregate_record` (14), `unit_aggregate_store` (12) and 20 new scenarios with their steps in `tests/support/aggregate_steps.rs`. These counts, and the run output below, are those of the merged head `2488677`. The [review follow-up](./Task-MD-0.11-review-findings-Walkthrough.md) added tests to all three targets and holds the output of the current runs.
- **Documents:** the crate README, the plan row, MD-S-015 and the plan row for the owner's confirmation of the retention bounds (below).

No dependency was added. No crate outside `filesquid-metadata` was changed.

## Readings made where the row left a choice

These are choices MD-S-015 does not settle. They are stated here so the owner or the API rows that build on this one can change them.

1. **Conflict is per record.** MD-S-015 says a concurrent change to the same field is a conflict; MD-S-008 says a concurrent change to the same record is. The store detects a conflict per record, so two concurrent edits to one record conflict even when they touch different fields, and nothing is overwritten. No field-level merge was added. (Passed to the owner by the orchestrator on 2026-12-12; no objection recorded.) Confirmed by the owner on 2026-12-12 and MD-S-015 now says "the same record" ([review follow-up](./Task-MD-0.11-review-findings-Walkthrough.md)).
2. **Siblings with and without a key.** "Siblings whose keys are equal or absent are ordered by name and then by identifier" does not say how a placed item compares with an unplaced one. `compare_siblings` puts items with a key first, in key order, then the items without one by name and identifier. Comparing a keyed item with an unkeyed one by name would not be a consistent order.
3. **The creation record.** MD-S-015 names "the creation record" of a library without its fields. `aggregate::Creation` holds `created_at` (RFC 3339 UTC) and the FileSquid version, build and distribution that created the library, the same three facts an import entry's host records. It is required on a `library` record and refused on any other type.
4. **Who writes `dcterms:isPartOf`.** The record writes the statement itself from `parent_id`, first in the `dcterms` map, and strips it again on reading, so a caller's statements never carry it. A text with a parent and no statement, a statement and no parent, or two different parents is refused.
5. **The title of an outgoing copy.** The `OriginalName` class removes `dcterms:title` and writes the header line `title: {"unavailable":"withheld_by_policy"}`, the same fact a file record writes for its display name.
6. **The identifier of a saved aggregate cannot change.** The row does not say so; a save that changes it is refused (`AggregateError::IdentifierChanged`), as a file record's original name cannot change.
7. **The type vocabulary is open.** ADR 042 Decision 2, as amended on 2026-12-12, says the profile must not assume a fixed set of types. The record accepts any type name of 1 to 64 bytes of `[a-z0-9-]`; `BUILT_IN_TYPES` only names the four the MVP creates and refuses nothing. Only `library` (creation record, retention) and `virtual-collection` (members) have fields of their own. When this task merged, MD-S-015 still said "a registered type name"; no registry of types exists or is checked in this crate. The word was dropped from MD-S-015 in the [review follow-up](./Task-MD-0.11-review-findings-Walkthrough.md) (owner decision 2026-12-12: the vocabulary is open).
8. **Hierarchy rules are not checked here.** That a library or a virtual collection has an empty `parent_id`, and which types may nest, is API-S-039's check; this crate checks the shape of a record only, as MD-S-015 says.

## Owner decision recorded

The retention bounds of a library (1 to 3,650 whole days) were "proposed, owner to confirm". Owner decision 2026-12-12, verbatim: "confirm the 1 to 3,650 days range". It is recorded in MD-S-015, in the plan row, in the README and on the constants `MIN_RETENTION_DAYS` and `MAX_RETENTION_DAYS`.

## SRS mapping

## MD-S-015: Parent link, item state and the aggregate record

| Requirement | Tests |
|---|---|
| `parent_id` a UUID v4 or empty | `unit_item_state::a_parent_is_a_uuid_v4_or_empty_and_reads_as_is_part_of` |
| `hidden` flag, deleted state both or neither, RFC 3339 UTC | `unit_item_state::the_deleted_state_is_two_rfc_3339_utc_times_or_none`; `unit_aggregate_record::a_file_record_with_half_a_deleted_state_is_refused` |
| Order key of 1 to 64 bytes of `[0-9A-Za-z]`, bytewise, chosen between neighbours | `unit_item_state::an_order_key_is_1_to_64_bytes_of_digits_and_ascii_letters`, `a_key_between_two_neighbours_sorts_bytewise_between_them`, `placing_many_items_at_one_end_never_rewrites_a_neighbour`, `neighbours_that_leave_no_key_between_them_are_refused` |
| Siblings with equal or absent keys by name, then identifier | `unit_item_state::siblings_are_ordered_by_key_then_name_then_identifier`; scenario "Siblings are listed by order key, then name, then identifier" |
| `filesquid.original.v2`; v1 refused on write and reported on read | `unit_aggregate_record::a_file_record_is_written_as_filesquid_original_v2_with_its_item_state`, `a_filesquid_original_v1_record_is_reported_as_an_earlier_layout`; `unit_aggregate_store::a_record_of_the_earlier_layout_is_reported_and_never_written_over`; scenario "A record of the earlier layout is reported and never written over" |
| Aggregate record of each built-in type with its required title of 1 to 1,024 bytes | `unit_aggregate_record::each_built_in_type_makes_a_record_with_its_required_title`, `the_title_is_required_1_to_1024_bytes_and_not_blank`; scenario outline "An aggregate of each built-in type keeps its record in its own object" |
| Type of 1 to 64 bytes of `[a-z0-9-]` | `unit_aggregate_record::a_later_type_name_is_accepted_and_a_malformed_one_refused` |
| Library: creation record, retention of 1 to 3,650 whole days | `unit_aggregate_record::a_library_keeps_its_creation_record_and_a_retention_of_1_to_3650_days` |
| Virtual collection: ordered members, no duplicates, at most 100,000 | `unit_aggregate_record::a_virtual_collection_keeps_its_members_in_order_without_duplicates`, `member_100_001_of_a_virtual_collection_is_refused` |
| `parent_id` reads as `dcterms:isPartOf`; a disagreement is refused | `unit_aggregate_record::a_file_record_whose_parent_and_is_part_of_disagree_is_refused`, `an_aggregate_carries_the_same_item_state_as_a_file`; `unit_aggregate_store::moving_hiding_deleting_or_placing_a_file_writes_one_version_of_its_record` |
| Shape only | `unit_aggregate_record` checks no parent's existence or type; the scenario outline "A malformed aggregate record is refused" lists the ten shape refusals |
| One OCFL version per change through the `ocfl` store | `unit_aggregate_store::every_change_is_exactly_one_version_and_an_unchanged_record_publishes_nothing`, `an_aggregate_object_holds_only_its_record_and_is_valid_ocfl`, `moving_hiding_deleting_or_placing_a_file_writes_one_version_of_its_record` |
| Rebase over a moved head; a concurrent change of the same record is a conflict, including one to a different field | `unit_aggregate_store::an_edit_whose_base_head_moved_is_rebased`, `a_concurrent_change_of_the_same_field_is_a_conflict_that_overwrites_nothing`, `a_concurrent_change_of_another_field_of_the_same_record_is_a_conflict` (added in the review follow-up), `an_edit_made_from_a_version_that_is_no_longer_the_head_is_a_conflict` |
| Byte-for-byte round trip | `unit_aggregate_record::an_unchanged_aggregate_record_round_trips_byte_for_byte_with_statements_and_a_body` and the round-trip assertions of the file record tests |
| The scrub classes treat an aggregate's title as a file's display name | `unit_aggregate_record::the_original_name_class_withholds_an_aggregates_title`; `unit_aggregate_store::an_outgoing_copy_with_its_title_withheld_is_not_saved` |
| No filesystem access; builds for `wasm32` | scenarios "Engine builds for the browser" and "Engine builds for the browser with the OCFL store" (both ran and passed); `unit_isolation` |

## MD-S-014: Commit options

`unit_aggregate_store::a_commit_uses_the_callers_user_and_message_and_returns_its_receipt`: the version's `user` and message are the caller's, and the commit returns its receipt.

## MD-S-008: Canonical metadata.md and MD-S-013: Import record

The file record keeps every rule of both rows under the new schema identifier: `unit_file_record_store` (34 tests) and `unit_import_record` (71 tests) pass unchanged, and the step "the record should open with the schema identifier and the original name Holiday 2023.JPG" now expects `schema: filesquid.original.v2`.

## Test-first evidence

The three new test files were written before `src/item.rs` and `src/aggregate.rs` existed. Compiled against the source without them:

```text
error[E0432]: unresolved import `filesquid_metadata::item`
error: could not compile `filesquid-metadata` (test "unit_item_state") due to 1 previous error
```

Cargo stops at the first target that fails to compile, so the other two new targets' errors are not listed.

## Test output

All commands ran from `apps/filesquid` through the hook's `cargo_locked` wrapper.

### `cargo test -p filesquid-metadata --features cli --locked`

Exit 0: 19 `test result` lines, 325 tests passed, 0 failed, and the cucumber harness. Every test target with its result line (the paths of the built binaries are left out):

```text
     Running unittests src/lib.rs
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/features.rs
79 scenarios (78 passed, 1 skipped)
238 steps (237 passed, 1 skipped)
     Running tests/unit/aggregate_record.rs
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.48s
     Running tests/unit/aggregate_store.rs
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
     Running tests/unit/cli.rs
test result: ok. 31 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.38s
     Running tests/unit/csv.rs
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/unit/extract.rs
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/unit/file_record_store.rs
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
     Running tests/unit/file_ref.rs
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/unit/import_record.rs
test result: ok. 71 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
     Running tests/unit/isolation.rs
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/unit/item_state.rs
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/unit/json.rs
test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/unit/markdown.rs
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/unit/namespace.rs
test result: ok. 47 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
     Running tests/unit/namespace_store.rs
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/unit/register.rs
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/unit/sidecar.rs
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/unit/store.rs
test result: ok. 29 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.68s
   Doc-tests filesquid_metadata
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The one skipped scenario is "Metadata panel plugs into a file browser sidebar", which was skipped before this task (its steps belong to the UI package).

The new unit tests, as the run listed them:

```text
test an_order_key_is_1_to_64_bytes_of_digits_and_ascii_letters ... ok
test a_new_item_has_no_parent_is_shown_is_not_deleted_and_has_no_key ... ok
test a_key_between_two_neighbours_sorts_bytewise_between_them ... ok
test a_parent_is_a_uuid_v4_or_empty_and_reads_as_is_part_of ... ok
test siblings_are_ordered_by_key_then_name_then_identifier ... ok
test neighbours_that_leave_no_key_between_them_are_refused ... ok
test the_deleted_state_is_two_rfc_3339_utc_times_or_none ... ok
test placing_many_items_at_one_end_never_rewrites_a_neighbour ... ok
test a_file_record_whose_parent_and_is_part_of_disagree_is_refused ... ok
test a_file_record_with_half_a_deleted_state_is_refused ... ok
test a_file_record_is_written_as_filesquid_original_v2_with_its_item_state ... ok
test a_file_record_without_a_parent_writes_an_empty_parent_and_no_is_part_of ... ok
test a_later_type_name_is_accepted_and_a_malformed_one_refused ... ok
test a_filesquid_original_v1_record_is_reported_as_an_earlier_layout ... ok
test a_virtual_collection_keeps_its_members_in_order_without_duplicates ... ok
test a_library_keeps_its_creation_record_and_a_retention_of_1_to_3650_days ... ok
test an_aggregate_carries_the_same_item_state_as_a_file ... ok
test each_built_in_type_makes_a_record_with_its_required_title ... ok
test an_unchanged_aggregate_record_round_trips_byte_for_byte_with_statements_and_a_body ... ok
test the_original_name_class_withholds_an_aggregates_title ... ok
test the_title_is_required_1_to_1024_bytes_and_not_blank ... ok
test member_100_001_of_a_virtual_collection_is_refused ... ok
test a_collection_can_be_saved_where_no_record_was ... ok
test a_commit_uses_the_callers_user_and_message_and_returns_its_receipt ... ok
test a_record_of_the_earlier_layout_is_reported_and_never_written_over ... ok
test a_concurrent_change_of_the_same_field_is_a_conflict_that_overwrites_nothing ... ok
test an_aggregate_object_holds_only_its_record_and_is_valid_ocfl ... ok
test a_save_cannot_change_the_identifier_or_replace_another_kind_of_record ... ok
test a_statements_only_save_keeps_the_aggregates_header_and_members ... ok
test an_outgoing_copy_with_its_title_withheld_is_not_saved ... ok
test an_edit_made_from_a_version_that_is_no_longer_the_head_is_a_conflict ... ok
test an_edit_whose_base_head_moved_is_rebased ... ok
test moving_hiding_deleting_or_placing_a_file_writes_one_version_of_its_record ... ok
test every_change_is_exactly_one_version_and_an_unchanged_record_publishes_nothing ... ok
```

### `cargo test -p filesquid-metadata --locked` (default features)

Exit 0: 14 `test result` lines, 213 tests passed, 0 failed. The targets that need `ocfl` or `cli` do not build without those features.

### `cargo test --workspace --locked --no-fail-fast`

Run before the merge of `origin/main` at `bac5887`, to check that no other crate breaks on the new schema identifier: exit 0, 226 `test result` lines, 3,035 tests passed, 0 failed. The full hook repeats it on the head commit.

### Clippy and rustdoc

`cargo clippy -p filesquid-metadata --all-targets --locked -- -D warnings` with `--features cli`, with default features and with `--no-default-features --features ocfl`: exit 0. `cargo doc -p filesquid-metadata --no-deps --features cli --locked`: exit 0, no warning.

## Coverage

No coverage report was produced. The suites ran, so [`REVIEW.md`](../../../../../../REVIEW.md) asks for one, and this task does not meet that: the repository sets no numeric coverage threshold, no Architecture Decision Record approves a coverage tool, and none is installed, so there was nothing to run without adding a dependency. No exemption has been approved; the owner has been asked to decide. In its place, the "SRS mapping" table names the tests of each requirement, and every public function of the two new modules is reached by at least one of them, directly or through the store.

## Sync Execution Report

- `apps/filesquid/crates/metadata/README.md`: the v2 schema identifier, and a new section "Item state and the aggregate record".
- `apps/filesquid/crates/metadata/resources/srs.md` (MD-S-015) and `resources/plan.md` (row MD-0.11): the owner's confirmation of the retention bounds, and the row's tick and Status.
- `resources/implementation-plan-checklist.md`: the MD-0.11 tick only. The derived progress parts are not redrawn on a task branch.
- No ADR, PRD or product SRS change. The wording "proposed, owner to confirm" for the same bounds remains in files this row does not own: [ADR 041](../../../../../../resources/architecture/041-owner-folder-libraries-and-home-collections.md), the product SRS (`resources/srs.md`), the UI SRS, and the API plan and SRS.

## For the API rows that build on this one

`filesquid-api` (API-F2.36) can now use: `item::ItemState`, `item::order_key_between`, `item::compare_siblings`, `item::is_uuid_v4`; `FileRecord::item` and `item_mut`; `aggregate::AggregateRecord`, `Creation` and the constants; `OcflStore::commit_aggregate_record_with` and `read_aggregate_record`; `RecordError::EarlierLayout` for the refusal `library_layout_unsupported`; `StoreError::Aggregate`.

## Mocked Environment Variables

None.

## Hook run

`FULL=1 bash scripts/pre-commit.sh` on the head commit; its `Test scope:` line is in the pull request.
