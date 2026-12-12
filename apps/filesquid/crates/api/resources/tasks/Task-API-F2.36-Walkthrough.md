# Task API-F2.36 Walkthrough: Aggregate objects, parent links and the derived snapshot in the profile

Module row of global Task FS-2.12 ([plan](../plan.md)), on branch `feat/api-f2.36-aggregate-profile`. Written 2026-12-12 (UTC).

## API-S-039: Aggregate objects, parent links and the derived snapshot

Requirements covered: [API-S-039](../srs.md) (Aggregate objects, parent links and the derived snapshot), with the read bounds of [API-S-026](../srs.md) (FileSquid OCFL application profile), the same-logical-path rule of [API-S-011](../srs.md) and the "no PROV-O record on a snapshot version" amendment of [API-S-028](../srs.md); [MD-S-015](../../../metadata/resources/srs.md) (Parent link, item state and the aggregate record); [ADR 042](../../../../../../resources/architecture/042-aggregate-objects-and-parent-links.md); [PRD F-042](../../../../../../resources/prd.md#f-042-ocfl-preservation-and-portable-recovery), [PRD F-004](../../../../../../resources/prd.md#f-004-collections-folders-and-navigation), [PRD NFR-001](../../../../../../resources/prd.md#nfr-001-preservation-and-transactional-integrity).

## What was built

The `canonical` module of `filesquid-api` gained the profile of the aggregate layout. It is generic over the host's storage backend and does no storage I/O of its own. `filesquid-ocfl` and `filesquid-metadata` are unchanged. The API contract is unchanged at 0.46.0: no route, answer or refusal of the contract changed.

| File | Holds |
|---|---|
| `src/canonical/aggregate.rs` | Pure layout: `aggregates/<aggregate-id>`, `urn:uuid:<aggregate-id>`, `metadata/<aggregate-uuid>.metadata.md`, and the derived snapshot's identifier `urn:filesquid:snapshot:<library-id>` |
| `src/canonical/hierarchy.rs` | Pure: `LibraryIndex` (one entry per object, read from its own record), the parent rules, the home collection, the collection logical path, the effective deleted state, the numbering of a taken name, a virtual collection's listed members |
| `src/canonical/refusal.rs` | `ParentRefusal` and `ProfileError` with their fixed codes, and `Guard`, which journals a refusal once through the journal the host hands in |
| `src/canonical/derived.rs` | Pure: the derived snapshot's entities (`library.json`, `aggregates/<id>.json`, `files/<id>.json`, schema 2) and the difference between an index and a stored snapshot |
| `src/canonical/objects.rs` | Reads every file object and aggregate object at its head, through the `metadata` codec, within the bounds of API-S-026 |
| `src/canonical/profile.rs` | `Profile`: create the library aggregate, write one version of one object, bring the snapshot up to date last, find and resume a pending operation, rebuild the snapshot from the objects alone, refuse a snapshot-only storage root |
| `tests/unit/aggregate_profile.rs`, `tests/support/aggregate_fixture.rs` | Unit and integration tests on the in-memory backend |
| `tests/features/aggregate_objects_and_derived_snapshot_API-S-039.feature`, `tests/support/aggregate_steps.rs` | The BDD scenarios |
| `tests/performance/aggregate_profile.rs` | The measurements, ignored by default |

How a write goes:

1. The hierarchy rules are checked against the index. A refusal is journaled once and nothing is staged.
2. The record is committed as one version of its own object, through `filesquid-metadata`'s `ocfl` store and codec, with the caller's commit options (the version `user`, the operation message and the bound PROV-O record).
3. The index takes the new entry and answers which snapshot entities changed: the object's own, and those of the objects beneath it only when its deleted state changed.
4. The snapshot gets one version under the same operation ID, with no PROV-O record. A change of more than 256 entities is handed to the engine as the whole derived state at once.

A host that stops between steps 2 and 4 leaves an object version the snapshot does not show. `Profile::pending` finds it by comparing each object's head version with the version its snapshot entity names, and `Profile::resume` writes the missing snapshot version under the operation ID the object version carries.

## SRS traceability

| Requirement of API-S-039 | Test |
|---|---|
| Aggregate objects at `aggregates/<id>`, `urn:uuid:<id>`; the snapshot identified apart | `the_layout_names_aggregates_and_the_snapshot_apart`, `a_new_library_has_exactly_one_library_aggregate_and_a_snapshot_derived_from_it` |
| An aggregate holds only its record and provenance, through the codec | `a_collection_a_folder_and_a_virtual_collection_are_each_an_aggregate_object` |
| `library` is reserved; the library aggregate holds name, creation record and retention | `the_library_type_is_reserved_and_a_library_is_created_once`, `the_library_aggregate_keeps_the_name_and_the_retention_period` |
| `parent_id` on the child only; no version of the parent | `an_upload_writes_the_file_object_with_its_parent_and_no_version_of_its_folder` |
| The four refusals stage nothing and are journaled once; 17 parents | `each_parent_refusal_stages_nothing_and_is_journaled_once`, `a_file_may_not_have_a_file_or_no_parent`, `a_chain_of_seventeen_parents_is_refused_as_too_deep`, `the_index_alone_answers_the_hierarchy_rules` |
| Home collection, collection logical path, same-logical-path numbering | `derived_facts_follow_the_parent_chain` |
| One version per changed object: move, rename | `moving_a_file_writes_exactly_one_version_of_that_file`, `moving_or_renaming_a_folder_writes_exactly_one_version_of_that_folder` |
| Hide, unhide, delete, restore, reorder write one version of that object | `hide_delete_restore_and_reorder_each_write_one_version_of_that_object` |
| Deleting an aggregate; effective deleted state; restoring the ancestor | `items_beneath_a_deleted_folder_read_as_deleted_with_its_dates`, `restoring_a_deleted_folder_clears_only_its_own_state` |
| A deleted object keeps its `parent_id` | `a_deleted_file_keeps_its_parent_after_the_parent_is_deleted` |
| Virtual collections: ordered members, one parent, a gone member skipped | `a_virtual_collection_lists_a_file_that_keeps_its_one_parent` |
| Derived snapshot: rebuild from the objects, the object wins, journaled once | `a_snapshot_deleted_or_altered_is_rebuilt_from_the_objects_alone` |
| Objects first, snapshot last, pending and resumable under one operation ID | `a_crash_between_the_object_and_the_snapshot_resumes_once_under_the_same_operation` |
| Read bounds of API-S-026 | `an_entity_file_over_the_read_bound_is_refused_unread_and_replaced_by_a_rebuild`, `a_snapshot_entity_that_does_not_match_its_digest_is_refused_with_a_fixed_reason` |
| A change of many objects is one snapshot version | `a_change_of_many_objects_is_committed_as_the_whole_derived_state` |
| What a read of the objects refuses and reports (review round 1) | `a_read_of_the_objects_reports_parent_links_the_rules_refuse`, `one_identifier_for_a_file_and_an_aggregate_is_refused_by_a_read`, `an_object_outside_the_layout_is_reported_and_not_read`, `a_stored_snapshot_of_another_library_or_with_a_repeated_identifier_is_refused`, `only_a_canonical_uuid_names_an_object_and_messages_name_the_failure` |
| Derived facts on stored data the rules would refuse (review round 1) | `a_title_that_is_no_path_segment_gives_no_logical_path`, `removing_a_deleted_aggregate_names_what_was_beneath_it` |
| No PROV-O record on a snapshot version | `a_collection_a_folder_and_a_virtual_collection_are_each_an_aggregate_object`, feature scenario "A deleted snapshot is rebuilt from the objects alone" |
| No migration: `library_layout_unsupported`, unchanged, journaled once | `a_snapshot_only_storage_root_is_refused_and_left_unchanged`, `nothing_reads_converts_or_repairs_a_snapshot_only_storage_root`, `a_new_storage_root_and_one_in_the_aggregate_layout_are_accepted` |
| `filesquid-ocfl` unchanged | `git diff origin/main -- crates/ocfl crates/metadata` is empty (below) |

The feature file `tests/features/aggregate_objects_and_derived_snapshot_API-S-039.feature` holds 16 scenarios over the same profile: three happy paths, four edge cases and nine error cases (seven of them one outline).

## Tests first

The unit tests were committed before the modules they name (commit `5613679`). Their first run:

```text
$ cargo test -p filesquid-api --test unit_aggregate_profile --locked
error[E0432]: unresolved import `filesquid_api::canonical::hierarchy`
  --> crates/api/tests/unit/aggregate_profile.rs:12:31
   |
12 | use filesquid_api::canonical::hierarchy::{
   |                               ^^^^^^^^^ could not find `hierarchy` in `canonical`

error[E0432]: unresolved import `filesquid_api::canonical::profile`
  --> crates/api/tests/unit/aggregate_profile.rs:15:31
   |
15 | use filesquid_api::canonical::profile::{ItemRecord, Profile};
   |                               ^^^^^^^ could not find `profile` in `canonical`

error[E0432]: unresolved import `filesquid_api::canonical::refusal`
  --> crates/api/tests/unit/aggregate_profile.rs:16:31
   |
16 | use filesquid_api::canonical::refusal::{
   |                               ^^^^^^^ could not find `refusal` in `canonical`

error[E0432]: unresolved import `filesquid_api::canonical::ItemKind`
  --> crates/api/tests/unit/aggregate_profile.rs:21:83
   |
21 |     new_upload_record, operation_message, read_file_original, snapshot_object_id, ItemKind,
   |                                                                                   ^^^^^^^^ no `ItemKind` in `canonical`

For more information about this error, try `rustc --explain E0432`.
error: could not compile `filesquid-api` (test "unit_aggregate_profile") due to 6 previous errors
```

## Test output

Unit and integration tests on the in-memory backend:

```text
$ cargo test -p filesquid-api --test unit_aggregate_profile --locked
     Running tests/unit/aggregate_profile.rs

running 33 tests
test a_collection_a_folder_and_a_virtual_collection_are_each_an_aggregate_object ... ok
test a_crash_between_the_object_and_the_snapshot_resumes_once_under_the_same_operation ... ok
test a_deleted_file_keeps_its_parent_after_the_parent_is_deleted ... ok
test a_new_library_has_exactly_one_library_aggregate_and_a_snapshot_derived_from_it ... ok
test a_new_storage_root_and_one_in_the_aggregate_layout_are_accepted ... ok
test a_file_may_not_have_a_file_or_no_parent ... ok
test a_read_of_the_objects_reports_parent_links_the_rules_refuse ... ok
test a_snapshot_deleted_or_altered_is_rebuilt_from_the_objects_alone ... ok
test a_snapshot_only_storage_root_is_refused_and_left_unchanged ... ok
test a_snapshot_entity_that_does_not_match_its_digest_is_refused_with_a_fixed_reason ... ok
test a_title_that_is_no_path_segment_gives_no_logical_path ... ok
test a_stored_snapshot_of_another_library_or_with_a_repeated_identifier_is_refused ... ok
test a_virtual_collection_lists_a_file_that_keeps_its_one_parent ... ok
test an_object_outside_the_layout_is_reported_and_not_read ... ok
test an_upload_writes_the_file_object_with_its_parent_and_no_version_of_its_folder ... ok
test an_entity_file_over_the_read_bound_is_refused_unread_and_replaced_by_a_rebuild ... ok
test a_chain_of_seventeen_parents_is_refused_as_too_deep ... ok
test each_parent_refusal_stages_nothing_and_is_journaled_once ... ok
test derived_facts_follow_the_parent_chain ... ok
test moving_a_file_writes_exactly_one_version_of_that_file ... ok
test items_beneath_a_deleted_folder_read_as_deleted_with_its_dates ... ok
test nothing_reads_converts_or_repairs_a_snapshot_only_storage_root ... ok
test one_identifier_for_a_file_and_an_aggregate_is_refused_by_a_read ... ok
test only_a_canonical_uuid_names_an_object_and_messages_name_the_failure ... ok
test removing_a_deleted_aggregate_names_what_was_beneath_it ... ok
test moving_or_renaming_a_folder_writes_exactly_one_version_of_that_folder ... ok
test the_index_alone_answers_the_hierarchy_rules ... ok
test the_layout_names_aggregates_and_the_snapshot_apart ... ok
test the_library_aggregate_keeps_the_name_and_the_retention_period ... ok
test the_library_type_is_reserved_and_a_library_is_created_once ... ok
test hide_delete_restore_and_reorder_each_write_one_version_of_that_object ... ok
test restoring_a_deleted_folder_clears_only_its_own_state ... ok
test a_change_of_many_objects_is_committed_as_the_whole_derived_state ... ok

test result: ok. 33 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.59s
```

The scenarios of API-S-039, from the crate's cucumber run:

```text
$ cargo test -p filesquid-api --test features --locked
Feature: Aggregate objects, parent links and the derived snapshot
  Scenario: A new library has one library aggregate and a snapshot derived from it
   ✔  Given aggregate-layout library "Family archive" was just created
   ✔  Then aggregate-layout storage root should hold exactly one library aggregate named "Family archive"
   ✔  And aggregate-layout snapshot should be identified apart from the library aggregate
   ✔  And aggregate-layout snapshot should equal a rebuild from the objects alone
  Scenario: Moving a folder writes one version of that folder
   ✔  Given aggregate-layout library with a collection, the folders "Letters" and "Other" and a file in "Other"
   ✔  When aggregate-layout owner moves the folder "Other" into the folder "Letters"
   ✔  Then aggregate-layout change should write exactly one object version, of the folder "Other"
   ✔  And aggregate-layout file should have the collection logical path "Letters/Other/a.jpg"
   ✔  And aggregate-layout snapshot should equal a rebuild from the objects alone
  Scenario: Everything beneath a deleted folder reads as deleted with its dates
   ✔  Given aggregate-layout library with a collection, the folders "Letters" and "Other" and a file in "Other"
   ✔  When aggregate-layout owner deletes the folder "Other"
   ✔  Then aggregate-layout change should write exactly one object version, of the folder "Other"
   ✔  And aggregate-layout file should read as deleted with the folder's dates
   ✔  And aggregate-layout file's own record should hold no deleted state
  Scenario: A file deleted before its folder keeps its own dates
   ✔  Given aggregate-layout library with a collection, the folders "Letters" and "Other" and a file in "Other"
   ✔  And aggregate-layout owner deleted the file earlier
   ✔  When aggregate-layout owner deletes the folder "Other"
   ✔  And aggregate-layout owner restores the folder "Other"
   ✔  Then aggregate-layout file should still read as deleted with its own earlier dates
   ✔  And aggregate-layout file should still name the folder "Other" as its parent
  Scenario: A virtual collection lists a file that keeps its one parent
   ✔  Given aggregate-layout library with a collection, the folders "Letters" and "Other" and a file in "Other"
   ✔  When aggregate-layout owner lists the file and a purged file in a virtual collection
   ✔  Then aggregate-layout change should write exactly one object version, of the virtual collection
   ✔  And aggregate-layout virtual collection should list the file only
   ✔  And aggregate-layout file should still name the folder "Other" as its parent
  Scenario: A crash before the snapshot resumes once under the same operation ID
   ✔  Given aggregate-layout library with a collection, the folders "Letters" and "Other" and a file in "Other"
   ✔  And aggregate-layout host stopped after renaming the folder "Other" and before the snapshot
   ✔  When aggregate-layout host resumes
   ✔  Then aggregate-layout resume should write one snapshot version under the same operation ID
   ✔  And aggregate-layout second resume should write nothing
   ✔  And aggregate-layout snapshot should equal a rebuild from the objects alone
  Scenario: A deleted snapshot is rebuilt from the objects alone
   ✔  Given aggregate-layout library with a collection, the folders "Letters" and "Other" and a file in "Other"
   ✔  And aggregate-layout snapshot object was deleted
   ✔  When aggregate-layout host rebuilds the snapshot
   ✔  Then aggregate-layout snapshot should equal the one before
   ✔  And aggregate-layout rebuild should be journaled once
   ✔  And aggregate-layout snapshot versions should carry no PROV-O record
  Scenario Outline: A parent that is not allowed is refused before anything is staged
   ✔  Given aggregate-layout library with a collection, the folders "Letters" and "Other" and a file in "Other"
   ✔  When aggregate-layout owner moves the folder "Letters" into an aggregate that does not exist
   ✔  Then aggregate-layout change should be refused as invalid_request with the code "parent_not_found"
   ✔  And aggregate-layout storage should be unchanged with nothing staged
   ✔  And aggregate-layout refusal should be journaled once
  Scenario Outline: A parent that is not allowed is refused before anything is staged
   ✔  Given aggregate-layout library with a collection, the folders "Letters" and "Other" and a file in "Other"
   ✔  When aggregate-layout owner moves the folder "Letters" into an aggregate of another library
   ✔  Then aggregate-layout change should be refused as invalid_request with the code "parent_not_allowed"
   ✔  And aggregate-layout storage should be unchanged with nothing staged
   ✔  And aggregate-layout refusal should be journaled once
  Scenario Outline: A parent that is not allowed is refused before anything is staged
   ✔  Given aggregate-layout library with a collection, the folders "Letters" and "Other" and a file in "Other"
   ✔  When aggregate-layout owner moves the folder "Letters" into the library aggregate
   ✔  Then aggregate-layout change should be refused as invalid_request with the code "parent_not_allowed"
   ✔  And aggregate-layout storage should be unchanged with nothing staged
   ✔  And aggregate-layout refusal should be journaled once
  Scenario Outline: A parent that is not allowed is refused before anything is staged
   ✔  Given aggregate-layout library with a collection, the folders "Letters" and "Other" and a file in "Other"
   ✔  When aggregate-layout owner moves the folder "Letters" into a virtual collection
   ✔  Then aggregate-layout change should be refused as invalid_request with the code "parent_not_allowed"
   ✔  And aggregate-layout storage should be unchanged with nothing staged
   ✔  And aggregate-layout refusal should be journaled once
  Scenario Outline: A parent that is not allowed is refused before anything is staged
   ✔  Given aggregate-layout library with a collection, the folders "Letters" and "Other" and a file in "Other"
   ✔  When aggregate-layout owner moves the folder "Letters" into itself
   ✔  Then aggregate-layout change should be refused as invalid_request with the code "parent_not_allowed"
   ✔  And aggregate-layout storage should be unchanged with nothing staged
   ✔  And aggregate-layout refusal should be journaled once
  Scenario Outline: A parent that is not allowed is refused before anything is staged
   ✔  Given aggregate-layout library with a collection, the folders "Letters" and "Other" and a file in "Other"
   ✔  When aggregate-layout owner moves the folder "Letters" into a folder beneath it
   ✔  Then aggregate-layout change should be refused as invalid_request with the code "parent_cycle"
   ✔  And aggregate-layout storage should be unchanged with nothing staged
   ✔  And aggregate-layout refusal should be journaled once
  Scenario Outline: A parent that is not allowed is refused before anything is staged
   ✔  Given aggregate-layout library with a collection, the folders "Letters" and "Other" and a file in "Other"
   ✔  When aggregate-layout owner moves the folder "Letters" into a chain sixteen parents deep
   ✔  Then aggregate-layout change should be refused as invalid_request with the code "parent_too_deep"
   ✔  And aggregate-layout storage should be unchanged with nothing staged
   ✔  And aggregate-layout refusal should be journaled once
  Scenario: A request cannot make a second library aggregate
   ✔  Given aggregate-layout library "Family archive" was just created
   ✔  When aggregate-layout request writes an aggregate of the type "library"
   ✔  Then aggregate-layout change should be refused as invalid_request with the code "aggregate_type_reserved"
   ✔  And aggregate-layout storage should be unchanged with nothing staged
  Scenario: A library of a development build is refused and left as it is
   ✔  Given aggregate-layout storage root in the snapshot-only layout
   ✔  When aggregate-layout host opens the storage root
   ✔  Then aggregate-layout change should be refused as conflict with the code "library_layout_unsupported"
   ✔  And aggregate-layout refusal should say the library has to be created again
   ✔  And aggregate-layout storage should be unchanged with nothing staged
   ✔  And aggregate-layout refusal should be journaled once
[Summary]
48 features
589 scenarios (447 passed, 142 skipped)
2211 steps (2069 passed, 142 skipped)
```

The 142 skipped scenarios are those of other features whose step definitions wait for later tasks; none is of this feature.

`filesquid-ocfl` and `filesquid-metadata` have no change:

```text
$ git diff origin/main -- crates/ocfl crates/metadata | wc -l
0
```

Coverage: no coverage report is included. No ADR names a coverage tool or a threshold for the Rust crates, `scripts/verify_tests.sh` runs none, and `cargo llvm-cov` is not installed in this environment (`error: no such command: llvm-cov`). In its place, the traceability table above names the tests for each requirement; the claim made here is only that each requirement of API-S-039 this task builds has a test, not a measured line coverage.

## Measurements

Taken on 2026-12-12 with the release build, on the filesystem backend the desktop host uses, in a directory on a memory-backed filesystem (4 cores, 15 GiB). The in-memory test backend lists every stored key for each listing, so it was not used. Each file is a 10-byte original with its record. "Object versions" are versions of file objects and aggregate objects; the snapshot is brought up to date once, last, under the operation's ID.

```text
$ cargo test -p filesquid-api --release --locked --test performance_aggregate_profile -- --ignored --nocapture --test-threads 1
MEASURED import of 10,000 files into one folder: 26.048 s (10.368 s object versions, 15.681 s snapshot); 10000 object version(s); 1 snapshot version(s) writing 10000 entity file(s)
MEASURED moving a folder of 10,000 files: 0.584 s (0.003 s object versions, 0.582 s snapshot); 1 object version(s); 1 snapshot version(s) writing 1 entity file(s)
MEASURED moving one item to a new position in a folder of 10,000: 0.697 s (0.002 s object versions, 0.696 s snapshot); 1 object version(s); 1 snapshot version(s) writing 1 entity file(s)
MEASURED hiding 10,000 selected files: 33.436 s (16.537 s object versions, 16.899 s snapshot); 10000 object version(s); 0 snapshot version(s) writing 0 entity file(s)
MEASURED hiding 10,000 selected files: the snapshot version was REFUSED (unavailable)
MEASURED deleting a collection of 10,000 files: 18.057 s (0.009 s object versions, 18.048 s snapshot); 1 object version(s); 0 snapshot version(s) writing 0 entity file(s)
MEASURED deleting a collection of 10,000 files: the snapshot version was REFUSED (unavailable)
operations left pending by a refused snapshot version: 2
MEASURED snapshot rebuild of a library of 10,000 files: 29.703 s (0.000 s object versions, 29.703 s snapshot); 0 object version(s); 1 snapshot version(s) writing 10004 entity file(s)
setup: 100,000 file object versions in 116.784 s
MEASURED snapshot rebuild of a library of 100,000 files: reading the objects was REFUSED (unavailable) after 2.645 s
```

| Measurement of the row | Time | Versions written |
|---|---|---|
| Import of 10,000 files into one folder | 26.0 s (10.4 s objects, 15.7 s snapshot) | 10,000 file object versions, no version of the folder, 1 snapshot version of 10,000 entity files |
| Moving a folder of 10,000 files | 0.58 s | 1 version of the folder, 1 snapshot version of 1 entity file |
| Moving one item to a new position in a folder of 10,000 | 0.70 s | 1 version of the item (order key of MD-S-015), 1 snapshot version of 1 entity file |
| Hiding 10,000 selected files | 16.5 s for the object versions (the records were read before the clock started) | 10,000 file object versions; **the snapshot version was refused** after 16.9 s |
| Deleting a collection of 10,000 files | under 0.01 s for the object version | 1 version of the collection; **the snapshot version was refused** after 18.0 s |
| Snapshot rebuild of a library of 100,000 files | **refused** after 2.6 s | none: the engine refused to list the storage root |
| Snapshot rebuild of a library of 10,000 files (added, because the row's size is refused) | 29.7 s | 1 snapshot version of 10,004 entity files |

What the figures say:

- **Object versions cost what ADR 042 assumed.** About 1 ms for a new file object and 1.7 ms for one more version of a file's record. A move of a folder of 10,000 files and a delete of a collection of 10,000 files write one small object version each.
- **A command that changes one object spends its time on the snapshot.** The half second of a move or a reorder is the engine reading and rewriting the snapshot's inventory, which holds one line for each of the 10,000 entity files in each version.
- **The snapshot versions of the hide and of the delete were refused.** The import, the move and the reorder each got their snapshot version. After them the snapshot's inventory was near the engine's bound of 8 MiB for one stored file, and the snapshot version of "hide 10,000" and of "delete the collection" were refused (`unavailable`). No object version was lost: both operations were left pending and resumable (`operations left pending by a refused snapshot version: 2`). This is written up for the owner in [Task-API-F2.36-Conflict.md](./Task-API-F2.36-Conflict.md). It holds for the snapshot of the layout on `main` as well.
- **A library of 100,000 files cannot be rebuilt through the engine's root listing.** This refusal is a different bound from the inventory's and happens before any snapshot is derived. `StorageRoot::open` visits at most 1,000,000 directory entries, and 100,000 file objects of one version each have more. A first attempt that committed the snapshot of 100,000 files in one change set, before the commit was changed to stage the whole state at once, was stopped after 52 minutes; a second, staging the whole state, was stopped after 11 minutes with 56,985 of 100,004 entity files staged. Neither could have been published: one version of 100,000 entity files needs an inventory of about 30 MB.
- **A change of more than 256 entities is staged as the whole derived state.** The engine's change model reads the head inventory for each file staged one by one, so a staged change cost (files staged) × (entities in the snapshot). `Profile::sync_snapshot` and `Profile::rebuild_snapshot` now hand a large change to the engine as one tree (`MAX_STAGED_ENTITIES`).

## Decisions to confirm

The row left these choices open. Each was taken as ADR 042 and the SRS support it best, and each is the owner's to confirm or change.

1. **The profile is added beside the snapshot-only functions; nothing a command calls was changed.** The commands, the routes and the desktop catalog still write the snapshot-only layout through `commit_snapshot_with` and `read_snapshot`, and Task API-F2.37 moves them onto `Profile` and removes those functions. So in this task the open route does not yet call `Profile::check_layout`, and library creation does not yet call `Profile::create_library`. The other reading, switching the live write path in this task, would have left `main` between the two tasks with commands that write one layout and an open route that refuses it.
2. **`urn:filesquid:snapshot:<library-id>` is the identifier the new profile gives its snapshot; `snapshot_object_id` still answers `urn:uuid:<library-id>` for the commands.** `GET /api/v1/files/{library-id}/history` and the repair routes address the snapshot of today's libraries as `urn:uuid:<library-id>`; changing that before the library aggregate exists would leave that identifier naming no object. Task API-F2.37 changes it together with the commands.
3. **The derived snapshot's entity files.** One file per object: `library.json`, `aggregates/<id>.json` (every aggregate type, since the vocabulary of types is open) and `files/<id>.json`, each `{"schema": 2, "entity": {...}}`. An entity holds the record's hierarchy and state facts, the effective deleted state and the head version of the object it was derived from. It does **not** hold the home collection or the collection logical path: API-S-039 says neither is stored, and holding them would make a folder move rewrite one entity per file beneath it. A reader derives both from the parent links (`LibraryIndex::home_collection`, `LibraryIndex::logical_path`). Schema 1 stays the encoding of the snapshot-only layout until Task API-F2.37 removes it.
4. **"An aggregate of another library" is answered by the host.** A storage root holds one library, and a record does not name its library, so the profile cannot tell a missing aggregate from one of another library. `Guard::elsewhere` is a question the host answers ("does this identifier name an aggregate of another library I know?"): yes is `parent_not_allowed`, no is `parent_not_found`.
5. **A file or a folder with an empty `parent_id` is refused as `parent_not_allowed`**, and so is a file named as a parent. API-S-039 says a file's and a folder's parent "MUST be a collection or a folder" and ADR 042 Decision 4 says there is still no file at a library's top level. An aggregate of a further type (the open vocabulary of ADR 042 Decision 2) may have any aggregate as parent except a `library` or a `virtual-collection`.
6. **A change of state alone is not checked against the parent rules again.** Hiding, deleting, restoring or reordering an item whose `parent_id` is the one the index already records does not run the parent check, so such a change is never refused for its place.
7. **`parent_too_deep` counts what is beneath the moved object too.** Moving a folder is refused when the folder, or anything beneath it, would have more than 16 parents.
8. **A request that writes a second `library` aggregate, or changes an object's type, is refused as `invalid_request` with the code `aggregate_type_reserved`.** A library created twice in one storage root is refused as `conflict` (`library_exists`). API-S-039 names neither code.
9. **Refusals are journaled through a journal the host hands in** (`RefusalJournal`), under the journal operation name and operation ID of the command. The profile has no journal of its own. A rebuild that found the snapshot and the objects apart is journaled as `library.snapshot.rebuild` with the code `snapshot_disagreed`, at level `warn`.
10. **The snapshot-only layout is recognised without opening the snapshot:** a snapshot object declaration and no key under `aggregates/`. A root that holds aggregates and no `library` aggregate is not that layout; reading it fails as `library_aggregate_missing`.
11. **An aggregate object also holds `provenance/<version>.journal.jsonl`.** API-S-039 says an aggregate object holds "only" its record and `provenance/<version>.jsonld`. The commit recorder of API-S-028 and API-S-032 writes the version's journal entries beside the PROV-O record in every object, and the profile does not strip them. The tests assert that an aggregate object holds nothing outside `metadata/` and `provenance/`.
12. **The namespace registry `namespaces.md` still lives in the snapshot object** (MD-S-012, Task API-F2.7). That is information the snapshot holds of its own, which API-S-039 forbids, and a rebuild from the objects cannot bring it back. This task does not move it: the profile's rebuild leaves every file of the snapshot object that is not an entity file as it is. Where the registry should live (an aggregate object may hold only its record and provenance) needs an owner decision before Task API-F2.37 is done.
13. **A snapshot version's message names the operation and carries no receipt:** `filesquid.operation.v1 {"operation_id": ...}`. The receipt is on the object version the caller commits.
14. **Sibling names at the top of the hierarchy.** The same-logical-path numbering counts every child of the same parent. For an empty parent that is every collection and virtual collection together (not the library aggregate), so a collection and a virtual collection with one title would be numbered apart.
15. **A resume writes one snapshot version per pending operation, oldest first, for at most 64 pending operations** (`MAX_RESUMED_OPERATIONS`); more are brought in together in one version that names no operation.
16. **A change of more than 256 entity files is committed as the whole derived state** (`MAX_STAGED_ENTITIES`, see Measurements), still as one snapshot version. A file of the snapshot object that is no entity file, such as `namespaces.md`, is carried over.
17. **A read of the objects reports a stored parent link the rules refuse; it does not refuse the library** (`ObjectsRead::invalid_links`). A record written by another tool, or by two writers at once, can break the rules. Refusing the whole read would make a library unreadable for one bad link, so the object is read, every walk stays bounded, and the host is told which links to journal and repair. In the same way an object root outside the layout is reported (`ObjectsRead::other_roots`) and not read. One identifier carried by a file object and an aggregate object is refused.
18. **A title that is no path segment gives no collection logical path.** An aggregate's title may hold `/` and up to 1,024 bytes (MD-S-015); a path segment may not (API-S-026). `LibraryIndex::logical_path` answers `None` for an object with such a title on its way, and no path is invented.
19. **Every write checks the layout first**, so a snapshot-only storage root is refused by `commit_item` and `write_item` too, at the cost of one existence check per write.
20. **The six measurements.** The row asks for a snapshot rebuild of 100,000 files. The engine refuses it, so the walkthrough records the refusal and adds a rebuild of 10,000 files. The two measurements whose snapshot version was refused are recorded as refused, not repeated on a fresh library.

## Known limits

- **The snapshot object outgrows the engine's inventory bound** (measured; [Task-API-F2.36-Conflict.md](./Task-API-F2.36-Conflict.md)). Its inventory grows as versions × entity files, and the engine refuses an inventory over 8 MiB. A library of 1,000 files accepted 55 commands, and one version cannot hold more than about 27,000 new entity files (an estimate from that measurement). The layout on `main` has the same bound. An owner decision is needed before Task API-F2.37 can be useful at real library sizes.
- **The rebuild lists the whole storage root once, and the engine bounds that listing at 1,000,000 directory entries** (`MAX_WALK_ENTRIES`, through `StorageRoot::open`; measured: refused at 100,000 files). The existing rebuild job has the same bound. Lifting it needs a listing by one directory level in `filesquid-ocfl`, which this row may not change.
- **The parent rules are checked against the index of one writer.** Two writers that move two folders into each other at the same moment each pass the check, because the engine fences each object by itself. Readers stay safe: every walk up the parent links stops after 16 links. A host that serialises a library's commands, as the desktop does, cannot produce the case.
- **A snapshot content file that no longer matches its digest stops a rebuild** with a fixed decode reason. A new version cannot repair stored content; that is the repair path of API-S-022 and API-S-023, or deleting the snapshot object and rebuilding it.
- **Records are stored owner-readable.** The profile transform of the encrypted profile is not applied to an aggregate record, as it is not applied to a streamed original and its record (API-S-026: deferred until the ADR 009 cipher lands).
- **The envelope's expected revision** (API-S-039 **Expected revision**) is Task API-F2.37's. The `metadata` store already refuses a write whose pinned base version is not the head, which is what that task will use.

## Sync Execution Report

- [`apps/filesquid/crates/api/resources/plan.md`](../plan.md): the row of Task API-F2.36 is ticked and its status says what was built. Global Task FS-2.12 stays open: API-F2.37, DE-1.10 and UI-F2.24 remain.
- Root [`README.md`](../../../../../../README.md), "Run tests": the command of the measurements.
- [`Task-API-F2.36-Conflict.md`](./Task-API-F2.36-Conflict.md): the Conflict Artifact of [sync-logic.md](../../../../../../.agents/rules/sync-logic.md) for the snapshot's inventory bound.
- No change to the PRD, the SRS, an ADR or the API contract (`openapi.json` stays at 0.46.0): the task builds what API-S-039 and ADR 042 already state. The points where the requirement and the code differ are listed under "Decisions to confirm" for the owner and are not written into the SRS here.
- `resources/implementation-plan-checklist.md` is not edited (owner decision 2026-12-12: it is updated when all pull requests are merged).

## Mocked Environment Variables

None. The tests use no credentials and no environment file.

## Checks

Run from `apps/filesquid/` and passing: `cargo fmt --all`, `cargo clippy -p filesquid-api --all-targets --locked -- -D warnings`, `cargo test -p filesquid-api --test unit_aggregate_profile --locked`, `cargo test -p filesquid-api --test features --locked`. An ordinary `bash scripts/pre-commit.sh` passed on the first implementation commit with `Test scope: rust:filesquid-api,filesquid-cli,filesquid-desktop,filesquid-native,filesquid-server`. `origin/main` was merged twice while the task ran (pull requests 225 and 226, the second a change to `filesquid-metadata`'s reading of a malformed file record); the suites were run again after each. The `FULL=1 bash scripts/pre-commit.sh` run on the head commit, with its `Test scope:` line and the commit it ran on, is in the pull request description, because this file is part of that commit.
