# Task DE-F3.7 Walkthrough: Import tests independent of the temp volume's free space

Task row: [DE-F3.7](../plan.md). Global task: Task FS-3.1 ([implementation plan](../../../../../../resources/implementation-plan.md)). Owner decisions 2026-12-11, verbatim: "Temp-directory defect: fix before the gate as a new MVP row in the desktop plan. Diagnose first; the gate wait times out at import_controls.rs:107." and "Flaky test a_failed_file_keeps_its_code_and_is_retried_alone_after_a_restart: same row as 5 if one cause, otherwise its own row. Never skip or quarantine it."

## Cause

The temp directory was not the cause. Its volume's free space was.

Before each file, the import worker requires that the volume of its staging directory keeps a reserve free after the file: max(2 GiB, 5 % of the volume's capacity) (`has_room` and `reserve_for` in `filesquid-native` `import/job.rs`, SRS-NFR-003). When the volume has less, the worker suspends the job with its checkpoint and imports nothing. That is the product doing what it must.

Every import test rig puts its staging directory under the temp directory, and the worker read the real volume there. So on a machine whose temp volume had less free space than its reserve, every test that waits for an imported file waited for a file that never came: the gate wait at `import_controls.rs:107` and at `import_review.rs:184`, 30 s each.

- `/tmp` on a 252 GiB root disk has a reserve of 12.6 GiB. A machine with less than that free fails there.
- A 16 GiB memory file system has a reserve of 2 GiB, so the same machine passes with `TMPDIR` on it. That is why moving the temp directory looked like a fix.
- A machine whose free space sits near the reserve fails now and then, as builds and other work move it. `a_failed_file_keeps_its_code_and_is_retried_alone_after_a_restart` has the same gate wait, so it looked flaky again after DE-F3.5 had fixed its real race. With room, it passed 64 runs of 64 before this change (20 alone on `/tmp`, 20 alone on the memory file system, 24 in 12 concurrent processes). Its failures on other machines were not captured, so they are attributed to this cause by the reproduction below, not by their own output.
- The owner's macOS gate run would have failed the same way on a system volume with less than 5 % free.

One cause, so one row for both of the owner's items. No test covered the suspension itself, because the check could only be driven by filling a real disk.

## Fix

- **`filesquid-native`, new module `import/space.rs`:** the port `VolumeSpace` answers the free bytes and capacity of the volume that holds a folder, or nothing when it cannot be read. `HostVolume` reads the real volume through `fs4`, as the worker did before. `ImportServices` and `ImportContext` carry the port, and `has_room` asks it. The rule is unchanged: the 10 GiB staging cap, free − size ≥ max(2 GiB, 5 % of capacity), and a suspended job when the volume is short or unreadable.
- **`filesquid-desktop`:** `start_imports` passes `HostVolume`. The product behaves as before.
- **Test rigs:** the desktop `ImportRig` and the native `unit_import_job` rig inject a volume of 100 GiB with half of it free, so they no longer read the machine's disk.
- **New native tests** (`unit_import_job`), which drive the suspension with a volume the test sets:
  - `a_volume_below_the_reserve_suspends_the_job_and_room_lets_it_go_on`: one byte below the reserve, the job is suspended, nothing is imported, no object is written, no file is blamed and the checkpoint stays at the first file; with room, the same job completes with all three files.
  - `a_file_is_staged_only_when_the_reserve_stays_free_after_it`: a 5-byte file is refused with reserve + 4 bytes free and imported with reserve + 5.
  - `a_volume_that_cannot_be_read_suspends_the_job`.
  - `a_file_over_the_staging_cap_is_quarantined_whatever_the_room`: a sparse file of 10 GiB + 1 byte is quarantined as `over_staging_cap`, never staged.
  - `the_host_volume_reads_the_volume_of_a_folder`: `HostVolume` answers a capacity and no more free bytes than that, and nothing for a folder that does not exist.

No test was skipped, relaxed or given a longer wait: the gate still holds at most 30 s and the job waits are still 30 s.

## SRS mapping

## SRS-NFR-003: Bounded processing and migration endurance

The reserve and the staging cap of an import, and the suspension of a job that has no room. Tests: the five new `unit_import_job` tests above, and `checkpoints_backoff_and_reserve_follow_their_rules` (kept). No requirement changed.

## DE-S-019: Desktop file and folder import

The desktop import through the scheme, its review, controls and retries. Tests: `integration_import_controls` (4), `integration_import_review` (4), `integration_imports` (6) and the import scenarios of [`desktop_imports_F-002.feature`](../../tests/features/desktop_imports_F-002.feature), which now pass whatever the temp volume holds. PRD [F-002](../../../../../../resources/prd.md#f-002-safe-file-folder-and-device-import).

## DE-S-014: Durable jobs and checkpoint-on-quit

A job suspended for lack of room keeps its checkpoint and goes on from it. Tests: `a_volume_below_the_reserve_suspends_the_job_and_room_lets_it_go_on`.

## Reproduction (before the fix)

On `main` at `9de882f`. The machine's own temp volume had 39 GiB free, above its 12.6 GiB reserve, so the tests passed there: `integration_import_controls` 11 runs of 11 with `TMPDIR=/tmp`. To get below the reserve without filling a disk, a private 2.2 GiB memory file system was mounted (reserve 2 GiB) and used as `TMPDIR`. On Linux, as root, with `<small-volume>` an empty directory of your choice:

```bash
mount -t tmpfs -o size=2200m tmpfs <small-volume>
head -c 250M /dev/zero > <small-volume>/fill.bin   # leaves 1.9 GiB free, below the 2 GiB reserve
```

Any volume whose free space is below max(2 GiB, 5 % of its capacity) shows the same failure; on macOS or Windows a small disk image or a nearly full volume serves. Results:

- With 2.15 GiB free: `integration_import_controls` passed, 4 of 4.
- After a 250 MiB file was written to it (1.9 GiB free): `cargo test -p filesquid-native -p filesquid-desktop --locked --no-fail-fast` failed in four test binaries, and the desktop scenarios (`--features test-webdriver --test features`) failed 9 of 79.

```text
test a_cancelled_import_ends_after_the_file_in_hand_with_no_further_file_read ... FAILED
test a_paused_import_is_not_started_by_the_next_launch_until_it_is_resumed ... FAILED
test a_resume_that_clears_the_pause_before_the_checkpoint_keeps_the_run_going ... FAILED
test a_paused_import_stops_after_the_file_in_hand_and_resumes_without_reading_it_again ... FAILED
test result: FAILED. 0 passed; 4 failed; 0 ignored; 0 measured; 0 filtered out; finished in 30.26s
error: test failed, to rerun pass `-p filesquid-desktop --test integration_import_controls`
test a_failed_file_keeps_its_code_and_is_retried_alone_after_a_restart ... FAILED
test files_the_library_already_holds_are_counted_by_digest_and_skipped ... FAILED
test a_picked_folder_is_planned_with_nothing_staged_and_started_only_when_confirmed ... FAILED
test result: FAILED. 1 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 30.28s
error: test failed, to rerun pass `-p filesquid-desktop --test integration_import_review`
test a_picked_folder_is_imported_as_one_job_and_a_repeat_answers_the_same_job ... FAILED
test a_job_the_stopped_worker_could_not_take_runs_at_the_next_launch ... FAILED
test an_operation_id_reused_for_another_import_is_refused_not_answered_with_its_job ... FAILED
test imported_files_appear_under_their_collection_and_folder ... FAILED
test result: FAILED. 2 passed; 4 failed; 0 ignored; 0 measured; 0 filtered out; finished in 30.28s
error: test failed, to rerun pass `-p filesquid-desktop --test integration_imports`
test a_deleted_file_s_path_counts_as_taken ... FAILED
test a_crash_between_a_file_s_object_and_its_registration_resumes_and_registers_once ... FAILED
test a_file_that_keeps_failing_is_quarantined_after_five_attempts_and_the_rest_go_on ... FAILED
test a_file_committed_before_a_crash_is_answered_not_imported_twice ... FAILED
test a_file_the_index_keeps_refusing_to_register_suspends_the_job_and_keeps_its_intent ... FAILED
test a_folder_imported_again_is_numbered_beside_the_first ... FAILED
test a_file_that_streams_longer_than_the_lease_keeps_the_job_s_lease_alive ... FAILED
test a_folder_is_imported_as_one_job_with_a_checkpoint_per_file ... FAILED
test a_numbered_name_over_255_bytes_is_quarantined_as_name_too_long ... FAILED
test each_file_s_state_is_kept_and_a_failed_file_is_retried_alone ... FAILED
test picked_files_are_imported_each_with_itself_as_its_root ... FAILED
test the_recovery_reports_finished_only_after_every_unfinished_job_was_tried ... FAILED
test two_picked_folders_of_one_name_land_beside_each_other ... FAILED
test a_quit_suspends_between_files_and_the_resume_imports_only_the_rest ... FAILED
test the_worker_runs_every_unfinished_job_beyond_one_queue_full ... FAILED
test result: FAILED. 8 passed; 15 failed; 0 ignored; 0 measured; 0 filtered out; finished in 300.36s
error: test failed, to rerun pass `-p filesquid-native --test unit_import_job`
```

The two failures the owner named:

```text
thread 'a_cancelled_import_ends_after_the_file_in_hand_with_no_further_file_read' panicked at crates/desktop/tests/integration/import_controls.rs:107:5:
the worker holds the first file
thread 'a_failed_file_keeps_its_code_and_is_retried_alone_after_a_restart' panicked at crates/desktop/tests/integration/import_review.rs:184:5:
the first file is in hand
```

Desktop scenarios on the same volume, before the fix:

```text
79 scenarios (70 passed, 9 failed)
347 steps (338 passed, 9 failed)
```

## Test-first evidence

The new tests were written before the port existed and did not compile:

```text
error[E0432]: unresolved import `filesquid_native::import::space`
error: could not compile `filesquid-native` (test "unit_import_job") due to 1 previous error
```

The existing import tests served as the behavioural failing tests: 26 tests and 9 scenarios failed on the volume below the reserve (above).

## Test output (after the fix)

### On the temp volume below the reserve (`TMPDIR` on the 2.2 GiB memory file system, 1.9 GiB free)

`cargo test -p filesquid-native -p filesquid-desktop --locked --no-fail-fast`: exit 0, 43 `test result` lines, 510 tests passed, 0 failed. Every test target and its result line (the paths of the built binaries are left out) is under "Every result line" below. The binaries that failed before:

```text
     Running tests/integration/import_controls.rs
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.02s
     Running tests/integration/import_review.rs
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.74s
     Running tests/integration/imports.rs
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.47s
     Running tests/unit/import_job.rs
test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.06s
```

`cargo test -p filesquid-desktop --features test-webdriver --test features --locked`, same volume: exit 0.

```text
79 scenarios (79 passed)
364 steps (364 passed)
```

#### Every result line

```text
     Running unittests src/lib.rs
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running unittests src/main.rs
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/integration/api_protocol.rs
test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.18s
     Running tests/integration/bundle_libvips.rs
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.80s
     Running tests/integration/capabilities.rs
test result: ok. 55 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
     Running tests/integration/distribution_overlay.rs
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
     Running tests/integration/durable_jobs.rs
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.61s
     Running tests/integration/event_channel.rs
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
     Running tests/integration/history_wiring.rs
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
     Running tests/integration/host_events.rs
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
     Running tests/integration/import_controls.rs
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.02s
     Running tests/integration/import_review.rs
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.74s
     Running tests/integration/imports.rs
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.47s
     Running tests/integration/ipc_gate.rs
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
     Running tests/integration/journal_sealing.rs
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.44s
     Running tests/integration/library_catalog.rs
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
     Running tests/integration/library_routes.rs
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.98s
     Running tests/integration/linked_inventory.rs
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 18.54s
     Running tests/integration/media_workers.rs
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.28s
     Running tests/integration/native_boundary.rs
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
     Running tests/integration/stdout_logging.rs
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running unittests src/lib.rs
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/catalog_features.rs
     Running tests/features.rs
     Running tests/unit/canonical_commit.rs
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
     Running tests/unit/catalog.rs
test result: ok. 37 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.94s
     Running tests/unit/files.rs
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
     Running tests/unit/findings.rs
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
     Running tests/unit/folder_libraries.rs
test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.27s
     Running tests/unit/host.rs
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
     Running tests/unit/import_facts.rs
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
     Running tests/unit/import_file.rs
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
     Running tests/unit/import_items.rs
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
     Running tests/unit/import_job.rs
test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.06s
     Running tests/unit/import_large.rs
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.05s
     Running tests/unit/installation.rs
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
     Running tests/unit/jobs.rs
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
     Running tests/unit/journal.rs
test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
     Running tests/unit/journal_objects.rs
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
     Running tests/unit/library_host.rs
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
     Running tests/unit/media.rs
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.93s
     Running tests/unit/recently_deleted.rs
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.68s
     Running tests/unit/recently_deleted_settings.rs
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests filesquid_desktop_lib
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests filesquid_native
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### The formerly flaky test alone, 20 runs on each temp volume

The test binary was run directly. `/tmp` is the default temp directory of the machine used (39 GiB free there); `<roomy-volume>` is a directory on a memory file system with room; `<small-volume>` is the volume below the reserve, set up as "Reproduction" describes.

```text
$ TMPDIR=/tmp integration_import_review --exact a_failed_file_keeps_its_code_and_is_retried_alone_after_a_restart   (run 1 of 20)
test a_failed_file_keeps_its_code_and_is_retried_alone_after_a_restart ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.77s
$ TMPDIR=/tmp integration_import_review --exact a_failed_file_keeps_its_code_and_is_retried_alone_after_a_restart   (run 20 of 20)
test a_failed_file_keeps_its_code_and_is_retried_alone_after_a_restart ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.77s
TMPDIR=/tmp: 20 of 20 passed
$ TMPDIR=<roomy-volume> integration_import_review --exact a_failed_file_keeps_its_code_and_is_retried_alone_after_a_restart   (run 1 of 20)
test a_failed_file_keeps_its_code_and_is_retried_alone_after_a_restart ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.71s
$ TMPDIR=<roomy-volume> integration_import_review --exact a_failed_file_keeps_its_code_and_is_retried_alone_after_a_restart   (run 20 of 20)
test a_failed_file_keeps_its_code_and_is_retried_alone_after_a_restart ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.71s
TMPDIR=<roomy-volume>: 20 of 20 passed
$ TMPDIR=<small-volume> integration_import_review --exact a_failed_file_keeps_its_code_and_is_retried_alone_after_a_restart   (run 1 of 20)
test a_failed_file_keeps_its_code_and_is_retried_alone_after_a_restart ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.71s
$ TMPDIR=<small-volume> integration_import_review --exact a_failed_file_keeps_its_code_and_is_retried_alone_after_a_restart   (run 20 of 20)
test a_failed_file_keeps_its_code_and_is_retried_alone_after_a_restart ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.70s
TMPDIR=<small-volume>: 20 of 20 passed
```

### With the default temp directory and on a memory file system

The import tests and scenarios are part of the full hook runs, one with the default temp directory (`/tmp`) and one with `TMPDIR` on a memory file system. Their summary lines are in the pull request.

## Coverage

No coverage report was produced. The suites ran, so [`REVIEW.md`](../../../../../../REVIEW.md) asks for one, and this task does not meet that: the repository sets no numeric coverage threshold, no Architecture Decision Record approves a coverage tool, and none is installed in the Cargo workspace, so there was nothing to run without adding a dependency. No exemption has been approved; the owner has been asked to decide. In place of a report: every branch of the changed function `has_room` has a test (over the cap, unreadable volume, below the reserve, exactly at it, with room), and `HostVolume::read` is tested for a folder it can read and for a folder that does not exist.

## Mocked Environment Variables

None. `TMPDIR` was set to choose the temp volume of each run, as stated with each result.
