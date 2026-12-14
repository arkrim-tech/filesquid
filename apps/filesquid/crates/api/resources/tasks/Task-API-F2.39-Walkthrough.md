# Task API-F2.39 Walkthrough: The derived snapshot as one current state outside OCFL versioning

Module row of global Task FS-2.12 ([plan](../plan.md)), on branch `feat/api-f2.39-derived-snapshot-outside-ocfl`. Written 2026-12-14 (UTC).

## API-S-039: Aggregate objects, parent links and the derived snapshot

Requirements covered: [API-S-039](../srs.md) (**Derived snapshot**, **No migration**, **Aggregate objects**), [API-S-026](../srs.md) (FileSquid OCFL application profile), [API-S-035](../srs.md) (Namespace registry on the library aggregate), [MD-S-012](../../../metadata/resources/srs.md) (Namespace registry), [OCFL-S-004](../../../ocfl/resources/srs.md) (Bounded object-root discovery, Task IO-1.9), [ADR 042](../../../../../../resources/architecture/042-aggregate-objects-and-parent-links.md) (Decision 11 as amended 2026-12-12), [PRD F-042](../../../../../../resources/prd.md#f-042-ocfl-preservation-and-portable-recovery), [SRS-F-042](../../../../../../resources/srs.md#srs-f-042-ocfl-preservation-and-portable-recovery), [PRD NFR-001](../../../../../../resources/prd.md#nfr-001-preservation-and-transactional-integrity).

## What was built

The derived snapshot of the `canonical` aggregate profile (`Profile`) was moved from an OCFL object at `snapshot/` to one current state under `extensions/filesquid-snapshot/` of the storage root, with no change to `filesquid-ocfl`, `filesquid-metadata`, or the API contract (`openapi.json` unchanged). Commands and routes remain on the snapshot-only functions until Task API-F2.37.

| File | Holds |
|---|---|
| `src/canonical/aggregate.rs` | Retired `SNAPSHOT_ID_PREFIX`, `derived_snapshot_id` and `snapshot_library_of`; documented that the derived snapshot is not an OCFL object and has no identifier, and that the library aggregate may hold `metadata/namespaces.md`. |
| `src/canonical/derived.rs` | Schema `filesquid.snapshot.v3` manifest (`SnapshotManifest`, `SnapshotState`: `complete` \| `updating` \| `rebuilding` \| `stale`), fixed root description `SNAPSHOT_DESCRIPTION` (`filesquid-snapshot.md`), JSONL shard encoding/decoding in ascending identifier order (`shard_prefix`, `shard_key`, `encode_shard`, `decode_shard`), `DerivedAggregate::member_count` (without member list), and all named constant bounds (`MAX_SHARDS`, `MAX_ENTITY_LINE_BYTES`, `MAX_SHARD_BYTES`, `MAX_CAS_ATTEMPTS`, `MAX_SNAPSHOT_ENTITIES`, `MAX_MANIFEST_BYTES`) with the `SnapshotBounds` test seam. |
| `src/canonical/snapshot_store.rs` | Conditional storage I/O (`put_if`) for `snapshot.json`, `filesquid-snapshot.md`, and `shards/<prefix>.jsonl`, bounded `head`-before-read (`read_bounded`), up to `MAX_CAS_ATTEMPTS` (8) CAS rebase retries re-reading object heads, `read_complete_snapshot`, `snapshot_matches`, and `mark_manifest_stale`. Never touches any OCFL object. |
| `src/canonical/objects.rs` | Switched `read_objects` / `read_objects_with_limit` to `filesquid-ocfl`'s bounded paged `StorageRoot::discover` (Task IO-1.9, OCFL-S-004), plus `read_head_entry` for CAS rebase. |
| `src/canonical/refusal.rs` | Added `ProfileError::EntityLimit` (`invalid_request` / `library_entity_limit`), `STALE_OPERATION` (`library.snapshot.stale`), `SNAPSHOT_STALE` (`snapshot_shard_bound_exceeded`), and `Guard::record_stale`. |
| `src/canonical/profile.rs` | Updated `Profile` with `bounds: SnapshotBounds`, entity-limit refusal before staging, strict `check_layout` refusing any OCFL object at `snapshot/` (with or without a library aggregate), single-shard and multi-shard (`updating` -> shards -> `complete`) `sync_snapshot`, `read_derived`, `pending`, `resume`, and paged `rebuild_snapshot` (`rebuilding` -> changed shards -> remove empty shards -> `complete`). |
| `tests/unit/derived_snapshot.rs`, `tests/unit/aggregate_profile.rs`, `tests/support/aggregate_fixture.rs` | Unit and integration tests on both `MemoryBackend` (with `CountingBackend`) and `FsBackend` (OCFL 1.1 validation and recursive copy). |
| `tests/features/aggregate_objects_and_derived_snapshot_API-S-039.feature`, `tests/support/aggregate_steps.rs` | Updated and expanded BDD feature tests (19 scenarios, 98 steps). |
| `tests/performance/aggregate_profile.rs` | Updated acceptance measurements for the sharded current-state snapshot with spread UUID v4 identifiers across all 7 scenarios. |

## SRS traceability

| Requirement of API-S-039 / ADR 042 Decision 11 | Test |
|---|---|
| Named constant bounds (`filesquid.snapshot.v3`, 4,096 shards, 16 KiB line, 4 MiB shard, 8 CAS attempts, 1,000,000 entities) | `named_constants_match_srs_bounds` |
| No OCFL object at `snapshot/`; `extensions/filesquid-snapshot/snapshot.json` (`complete`), `filesquid-snapshot.md`, shard `<prefix>.jsonl` | `new_library_has_current_state_snapshot_outside_ocfl_and_no_snapshot_object`, BDD "A new library has one library aggregate and a snapshot derived from it" |
| Storage root and recursive copy validate as OCFL 1.1; deleting `extensions/filesquid-snapshot/` rebuilds identically | `storage_root_and_recursive_copy_validate_as_ocfl_1_1_and_rebuild_identically` |
| Single-object command rewrites 1 shard; 60 commands stay within bounds; zero OCFL mutations during snapshot sync/rebuild | `single_object_command_rewrites_one_shard_and_sixty_commands_succeed_without_ocfl_mutation` |
| Conditional writes (CAS) rebase concurrent shard; conflict reported & operation pending after 8th failure | `cas_conflict_rebases_concurrent_shard_and_reports_conflict_after_eighth_failure` |
| Multi-shard update marks `updating` with op ID; crash mid-update leaves `updating`; non-resuming reader treats as absent; resume completes idempotently | `mid_update_crash_leaves_updating_manifest_and_resumes_cleanly`, `a_crash_between_the_object_and_the_snapshot_resumes_once_under_the_same_operation`, `single_shard_crash_before_manifest_update_is_detected_and_repaired_by_resume`, `stranded_updating_manifest_and_ownerless_updating_manifest_both_recover`, BDD "A crash before the snapshot resumes once under the same operation ID" |
| Shard > 4 MiB marks manifest `stale` without refusing command, journaled once | `shard_over_bound_marks_manifest_stale_without_refusing_command`, `resume_preserves_stale_on_overflow_and_virtual_collection_member_count`, BDD "A shard over its bound marks the snapshot stale without refusing the command" |
| Entity limit (1,000,000, lowered via `SnapshotBounds` seam) refuses next create before staging, journaled once | `entity_limit_refuses_next_create_before_staging`, BDD "A library at its entity limit refuses the next create before anything is staged" |
| Virtual collection entity holds `member_count` only, never member list | `a_virtual_collection_lists_a_file_that_keeps_its_one_parent`, `resume_preserves_stale_on_overflow_and_virtual_collection_member_count` |
| Absent, corrupt, oversized, wrong-library, or wrong-schema snapshot treated as absent and rebuilt from objects (object wins, journaled once) | `a_snapshot_deleted_or_altered_is_rebuilt_from_the_objects_alone`, `a_shard_over_the_read_bound_is_treated_as_absent_unread_and_replaced_by_a_rebuild`, `over_limit_manifest_refuses_unread_without_reading_any_shard`, `a_stored_snapshot_of_another_library_or_wrong_schema_is_treated_as_absent_and_rebuilt`, `rebuild_discovers_more_than_one_page_of_object_roots`, BDD "A deleted snapshot is rebuilt from the objects alone" |
| Storage root with OCFL object at `snapshot/` (with or without library aggregate) refused as `conflict` (`library_layout_unsupported`), unchanged, journaled once | `snapshot_object_beside_library_aggregate_is_refused_and_unchanged`, `a_snapshot_only_storage_root_is_refused_and_left_unchanged`, `nothing_reads_converts_or_repairs_a_snapshot_only_storage_root`, BDD "A storage root with a snapshot object beside a library aggregate is refused" |
| Library aggregate keeps `metadata/namespaces.md` through rebuild | `library_aggregate_keeps_namespaces_md_through_rebuild` |
| All 7 acceptance measurements on filesystem backend (none refused) | `performance_aggregate_profile` (raw output below) |

## Tests first (TDD)

`tests/unit/derived_snapshot.rs` was written before `profile.rs` was migrated to the sharded current-state snapshot, verified to fail to compile/pass against the old OCFL snapshot object implementation, and then driven green by implementing `snapshot_store.rs` and updating `profile.rs`.

## Test output

### Unit and integration tests

```text
$ cargo test -p filesquid-api --test unit_derived_snapshot --test unit_aggregate_profile --locked
     Running tests/unit/aggregate_profile.rs

running 32 tests
test a_new_storage_root_and_one_in_the_aggregate_layout_are_accepted ... ok
test a_new_library_has_exactly_one_library_aggregate_and_a_snapshot_derived_from_it ... ok
test a_collection_a_folder_and_a_virtual_collection_are_each_an_aggregate_object ... ok
test a_shard_over_the_read_bound_is_treated_as_absent_unread_and_replaced_by_a_rebuild ... ok
test a_snapshot_only_storage_root_is_refused_and_left_unchanged ... ok
test a_title_that_is_no_path_segment_gives_no_logical_path ... ok
test a_deleted_file_keeps_its_parent_after_the_parent_is_deleted ... ok
test a_file_may_not_have_a_file_or_no_parent ... ok
test a_crash_between_the_object_and_the_snapshot_resumes_once_under_the_same_operation ... ok
test an_object_outside_the_layout_is_reported_and_not_read ... ok
test a_stored_snapshot_of_another_library_or_wrong_schema_is_treated_as_absent_and_rebuilt ... ok
test an_upload_writes_the_file_object_with_its_parent_and_no_version_of_its_folder ... ok
test a_read_of_the_objects_reports_parent_links_the_rules_refuse ... ok
test a_virtual_collection_lists_a_file_that_keeps_its_one_parent ... ok
test nothing_reads_converts_or_repairs_a_snapshot_only_storage_root ... ok
test a_snapshot_deleted_or_altered_is_rebuilt_from_the_objects_alone ... ok
test only_a_canonical_uuid_names_an_object_and_messages_name_the_failure ... ok
test each_parent_refusal_stages_nothing_and_is_journaled_once ... ok
test removing_a_deleted_aggregate_names_what_was_beneath_it ... ok
test the_index_alone_answers_the_hierarchy_rules ... ok
test the_layout_names_aggregates_and_shards_the_snapshot ... ok
test derived_facts_follow_the_parent_chain ... ok
test the_library_type_is_reserved_and_a_library_is_created_once ... ok
test one_identifier_for_a_file_and_an_aggregate_is_refused_by_a_read ... ok
test the_library_aggregate_keeps_the_name_and_the_retention_period ... ok
test a_chain_of_seventeen_parents_is_refused_as_too_deep ... ok
test moving_a_file_writes_exactly_one_version_of_that_file ... ok
test items_beneath_a_deleted_folder_read_as_deleted_with_its_dates ... ok
test moving_or_renaming_a_folder_writes_exactly_one_version_of_that_folder ... ok
test restoring_a_deleted_folder_clears_only_its_own_state ... ok
test hide_delete_restore_and_reorder_each_write_one_version_of_that_object ... ok
test a_change_of_many_objects_updates_changed_shards_and_deletes_collection_cleanly ... ok

test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.20s

     Running tests/unit/derived_snapshot.rs

running 15 tests
test named_constants_match_srs_bounds ... ok
test new_library_has_current_state_snapshot_outside_ocfl_and_no_snapshot_object ... ok
test library_aggregate_keeps_namespaces_md_through_rebuild ... ok
test entity_limit_refuses_next_create_before_staging ... ok
test over_limit_manifest_refuses_unread_without_reading_any_shard ... ok
test shard_over_bound_marks_manifest_stale_without_refusing_command ... ok
test snapshot_object_beside_library_aggregate_is_refused_and_unchanged ... ok
test single_shard_crash_before_manifest_update_is_detected_and_repaired_by_resume ... ok
test cas_conflict_rebases_concurrent_shard_and_reports_conflict_after_eighth_failure ... ok
test mid_update_crash_leaves_updating_manifest_and_resumes_cleanly ... ok
test resume_preserves_stale_on_overflow_and_virtual_collection_member_count ... ok
test single_object_command_rewrites_one_shard_and_sixty_commands_succeed_without_ocfl_mutation ... ok
test storage_root_and_recursive_copy_validate_as_ocfl_1_1_and_rebuild_identically ... ok
test rebuild_discovers_more_than_one_page_of_object_roots ... ok
test stranded_updating_manifest_and_ownerless_updating_manifest_both_recover ... ok

test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.41s
```

### BDD feature tests

```text
$ cargo test -p filesquid-api --test features --locked -- --input tests/features/aggregate_objects_and_derived_snapshot_API-S-039.feature
     Running tests/features.rs
Feature: Aggregate objects, parent links and the derived snapshot
  Scenario: A new library has one library aggregate and a snapshot derived from it ... passed (5 steps)
  Scenario: Moving a folder writes one version of that folder ... passed (5 steps)
  Scenario: Everything beneath a deleted folder reads as deleted with its dates ... passed (5 steps)
  Scenario: A file deleted before its folder keeps its own dates ... passed (6 steps)
  Scenario: A virtual collection lists a file that keeps its one parent ... passed (5 steps)
  Scenario: A crash before the snapshot resumes once under the same operation ID ... passed (6 steps)
  Scenario: A deleted snapshot is rebuilt from the objects alone ... passed (6 steps)
  Scenario: A shard over its bound marks the snapshot stale without refusing the command ... passed (4 steps)
  Scenario Outline: A parent that is not allowed is refused before anything is staged (7 examples) ... passed (35 steps)
  Scenario: A request cannot make a second library aggregate ... passed (4 steps)
  Scenario: A library at its entity limit refuses the next create before anything is staged ... passed (5 steps)
  Scenario: A library of a development build is refused and left as it is ... passed (6 steps)
  Scenario: A storage root with a snapshot object beside a library aggregate is refused ... passed (6 steps)
[Summary]
1 feature
19 scenarios (19 passed)
98 steps (98 passed)
```

Coverage: no coverage report is included; no ADR names a Rust coverage tool or threshold, `scripts/verify_tests.sh` runs none, and `cargo llvm-cov` is not installed in this environment.

## Acceptance measurements

Taken on 2026-12-14 with the release build (`--release`), on the filesystem backend (`FsBackend`) on macOS APFS SSD. All seven measurements passed with **zero refusals**, **zero stale transitions**, and **zero pending operations**.

### Five 10,000-file operations

```text
$ cargo test -p filesquid-api --release --test performance_aggregate_profile measure_ten_thousand_files_in_one_folder --locked -- --ignored --nocapture --test-threads 1
running 1 test
test measure_ten_thousand_files_in_one_folder ... MEASURED import of 10,000 files into one folder: 998.900 s (975.277 s object versions, 23.623 s snapshot); 10000 object version(s); 0 snapshot version(s), 4096 shard(s) written
MEASURED moving a folder of 10,000 files: 0.070 s (0.056 s object versions, 0.014 s snapshot); 1 object version(s); 0 snapshot version(s), 1 shard(s) written
MEASURED moving one item to a new position in a folder of 10,000: 0.074 s (0.057 s object versions, 0.016 s snapshot); 1 object version(s); 0 snapshot version(s), 1 shard(s) written
MEASURED hiding 10,000 selected files: 719.006 s (694.383 s object versions, 24.623 s snapshot); 10000 object version(s); 0 snapshot version(s), 4096 shard(s) written
MEASURED deleting a collection of 10,000 files: 24.361 s (0.078 s object versions, 24.283 s snapshot); 1 object version(s); 0 snapshot version(s), 4096 shard(s) written
operations left pending: 0
ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 1778.65s
```

### Snapshot rebuilds (10,000 files and 100,000 files via Task IO-1.9 paged discovery)

```text
$ cargo test -p filesquid-api --release --test performance_aggregate_profile measure_a_snapshot_rebuild --locked -- --ignored --nocapture --test-threads 1
running 2 tests
test measure_a_snapshot_rebuild_of_a_library_of_100_000_files ... setup: 100,000 file object versions in 51.344 s
MEASURED snapshot rebuild of a library of 100,000 files: 166.806 s (0.000 s object versions, 166.806 s snapshot); 0 object version(s); 0 snapshot version(s), 4096 shard(s) written
ok
test measure_a_snapshot_rebuild_of_a_library_of_10_000_files ... MEASURED snapshot rebuild of a library of 10,000 files: 29.562 s (0.000 s object versions, 29.562 s snapshot); 0 object version(s); 0 snapshot version(s), 4096 shard(s) written
ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 362.48s
```

### Comparison with API-F2.36 (OCFL snapshot object vs. current-state sharded snapshot)

| Measurement | API-F2.36 (OCFL snapshot object, tmpfs) | API-F2.39 (sharded current state, APFS SSD) |
|---|---|---|
| Import 10,000 files into one folder | 26.048 s (15.681 s snapshot; 1 snapshot version) | 998.900 s (23.623 s snapshot; 0 snapshot versions, 4,096 shards) |
| Move folder of 10,000 files | 0.584 s (0.582 s snapshot; 1 snapshot version) | 0.070 s (0.014 s snapshot; 0 snapshot versions, 1 shard) |
| Move 1 item in folder of 10,000 | 0.697 s (0.696 s snapshot; 1 snapshot version) | 0.074 s (0.016 s snapshot; 0 snapshot versions, 1 shard) |
| Hide 10,000 selected files | **REFUSED** (inventory > 8 MiB bound) | **PASSED** — 719.006 s (24.623 s snapshot; 4,096 shards) |
| Delete collection of 10,000 files | **REFUSED** (inventory > 8 MiB bound) | **PASSED** — 24.361 s (24.283 s snapshot; 4,096 shards) |
| Snapshot rebuild of 10,000 files | Passed (OCFL snapshot) | **PASSED** — 29.562 s (4,096 shards) |
| Snapshot rebuild of 100,000 files | **REFUSED** (root listing > 1,000,000 entries) | **PASSED** — 166.806 s (4,096 shards, IO-1.9 paged discovery) |

Note: API-F2.36 ran on Linux tmpfs (no `F_FULLFSYNC`), whereas API-F2.39 ran on macOS APFS SSD where each `FsBackend` write issues `sync_all()`. Even on APFS SSD, single-object snapshot updates dropped from ~600–700 ms to ~14–16 ms, and all three previously refused 10k/100k operations now pass cleanly.

## Pre-commit verification

`FULL=1 bash scripts/pre-commit.sh` passed on the head commit:

```text
✅ All Pre-Commit Hooks Passed! Test scope: full
```
