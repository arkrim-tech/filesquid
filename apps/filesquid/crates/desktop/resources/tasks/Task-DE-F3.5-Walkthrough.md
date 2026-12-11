# Task DE-F3.5 Walkthrough: Fix the flaky import retry test

Task row: [DE-F3.5](../plan.md). Global task: Task FS-3.1 ([implementation plan](../../../../../../resources/implementation-plan.md)). Test: `a_failed_file_keeps_its_code_and_is_retried_alone_after_a_restart` in [`tests/integration/import_review.rs`](../../tests/integration/import_review.rs) (test target `integration_import_review`).

## What was wrong, and what was already fixed

- **The flake (fixed on `main` before this task).** The test waited until both files were counted (`done == 2`), then asserted that the job waited for a retry (`pending`). The run counts its last file before it settles the job's state, so the test could read the job while it was still `running`: one failure in a full hook run, and four in five runs alone, in November. On 2026-12-10, commit 3b2bee8 on `main` made the wait also require that the job has left `running`. That wait is a bounded poll on a real state change (every 50 ms, at most 30 s), not a disguised sleep, and it is kept.
- **A fixed sleep (fixed by this task).** After the restart, the test slept a fixed 1,000 ms, then asserted that the launch had not started the job again (`attempts == 1`). A fixed sleep cannot prove a negative. The assertion could pass before the launch's recovery had even looked at the job, so the check was a timing assumption, against the row's "no sleep". Nothing outside the worker could see when the recovery had finished: it tries every unfinished job once, and leaves a job that waits for a retry alone without a journal entry.

## Changes

- **`filesquid-native`:** the import worker shares where this launch's recovery of unfinished jobs stands: running, finished or gave up. `ImportWorker::recovery_finished()` is true once every unfinished job was tried once, and always for a worker that does not recover. `ImportWorker::recovery_gave_up()` is true once the recovery stopped looking after its 5 failed reads of the plans; finished is then never reported, so a caller waiting for it times out rather than passing (Cubic round 1 on #200). Nothing else changes in the worker.
- **Desktop test rig:** `ImportRig::wait_recovered()` waits, at most `IMPORT_WAIT` (30 s), for that flag, like the rig's other waits.
- **The test:** the fixed `sleep(1_000 ms)` is replaced by `assert!(rig.wait_recovered(), ...)`. The assertion that the launch did not start the job now runs once the recovery has provably finished.
- **New native tests:**
  - `unit_import_job::the_recovery_reports_finished_only_after_every_unfinished_job_was_tried`: a worker that does not recover reports finished at once; a recovering worker reports finished only after every one of 3 unfinished jobs was tried (all 3 files imported).
  - `unit_import_job::a_recovery_that_gives_up_after_failed_reads_never_reports_finished`: with the plans table dropped, every read fails; the recovery journals 5 `recovery_unavailable` failures, reports that it gave up, and never reports finished.

The cause was in the test, not in the product. The new method gives the product an observable signal and changes no behaviour.

## SRS mapping

## DE-S-019: Desktop file and folder import

The retry of one failed file after a restart, without reading a finished file again, is what the test exercises. Tests: `integration_import_review::a_failed_file_keeps_its_code_and_is_retried_alone_after_a_restart`.

## DE-S-020: Desktop job routes

"A paused job MUST NOT be started by the launch-time replay of unfinished import jobs": the test now asserts this after the replay has finished, and the native tests show that "finished" means every unfinished job was tried, never a recovery that gave up. Tests: the same desktop test, `unit_import_job::the_recovery_reports_finished_only_after_every_unfinished_job_was_tried` and `unit_import_job::a_recovery_that_gives_up_after_failed_reads_never_reports_finished`.

No requirement changed.

## Test-first evidence

The changed tests were compiled before `recovery_finished` existed and did not compile, so the old behaviour was never run against them:

```text
error[E0599]: no method named `recovery_finished` found for reference `&ImportWorker` in the current scope
error[E0599]: no method named `recovery_finished` found for struct `Arc<ImportWorker>` in the current scope
error[E0599]: no method named `recovery_finished` found for struct `ImportWorker` in the current scope
```

The give-up test was likewise written before `recovery_gave_up` existed and did not compile (`error[E0599]: no method named recovery_gave_up found for struct ImportWorker`). A behavioural failure of the flake itself could not be shown: it did not reproduce on `main` in 60 runs, because the 2026-12-10 fix already holds. The old one-second sleep never failed; its defect was that it could pass without proving anything, which no run can show.

No `Task-DE-F3.5-Plan.md` or `-ToDos.md` was written; the row's constraints (reproduce first, fix the cause, no retry loop and no sleep, 20 passes alone and one full hook run) are met and recorded here.

## Test output

The test binary was run directly, with `TMPDIR` on a scratch directory. "Under load" means four CPU-bound processes, one per core, ran during the runs; they were started and stopped by PID.

| Code | Runs | Passed |
|---|---|---|
| `main` at 478ff63, before this change | the test alone | 20 of 20 |
| `main` at 478ff63 | the test alone, under load | 20 of 20 |
| `main` at 478ff63 | the whole `integration_import_review` binary (4 tests on parallel threads), under load | 20 of 20 |
| this change | the test alone | 20 of 20 |
| this change | the test alone, under load | 20 of 20 |
| this change | the whole binary, under load | 20 of 20 |

The failure described in the row did not reproduce on `main` in 60 runs: the fix of 2026-12-10 holds. A sample of the raw output, first and last runs of this change:

```text
$ integration_import_review --exact a_failed_file_keeps_its_code_and_is_retried_alone_after_a_restart
running 1 test
test a_failed_file_keeps_its_code_and_is_retried_alone_after_a_restart ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.72s

$ integration_import_review   (run 20 of the whole binary, under load)
test a_picked_folder_is_planned_with_nothing_staged_and_started_only_when_confirmed ... ok
test files_the_library_already_holds_are_counted_by_digest_and_skipped ... ok
test a_failed_file_keeps_its_code_and_is_retried_alone_after_a_restart ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.78s

$ cargo test -p filesquid-native --features desktop --test unit_import_job --locked
test the_recovery_reports_finished_only_after_every_unfinished_job_was_tried ... ok
test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.84s
```

Without the fixed sleep, the test takes 0.72 s alone; it took 1.44 s before.

<details>
<summary>The result line of every one of the 120 runs</summary>

```text
# main, the test alone
run 1: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.44s
run 2: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.44s
run 3: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.43s
run 4: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.45s
run 5: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.44s
run 6: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.45s
run 7: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.45s
run 8: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.46s
run 9: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.45s
run 10: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.44s
run 11: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.45s
run 12: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.43s
run 13: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.44s
run 14: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.44s
run 15: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.44s
run 16: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.45s
run 17: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.44s
run 18: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.44s
run 19: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.44s
run 20: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.44s
# main, the test alone under load
run 1: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.48s
run 2: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.51s
run 3: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.50s
run 4: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.52s
run 5: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.52s
run 6: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.54s
run 7: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.49s
run 8: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.50s
run 9: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.52s
run 10: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.50s
run 11: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.53s
run 12: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.51s
run 13: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.50s
run 14: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.50s
run 15: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.50s
run 16: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.51s
run 17: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.52s
run 18: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.51s
run 19: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.51s
run 20: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1.50s
# main, the whole binary under load
run 1: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.54s
run 2: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.55s
run 3: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.53s
run 4: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.54s
run 5: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.56s
run 6: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.52s
run 7: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.52s
run 8: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.53s
run 9: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.54s
run 10: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.53s
run 11: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.55s
run 12: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.53s
run 13: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.51s
run 14: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.52s
run 15: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.55s
run 16: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.53s
run 17: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.52s
run 18: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.53s
run 19: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.51s
run 20: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.53s
# this change, the test alone
run 1: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.72s
run 2: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.70s
run 3: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.72s
run 4: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.69s
run 5: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.70s
run 6: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.70s
run 7: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.70s
run 8: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.70s
run 9: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.69s
run 10: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.69s
run 11: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.68s
run 12: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.69s
run 13: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.70s
run 14: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.69s
run 15: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.70s
run 16: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.70s
run 17: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.70s
run 18: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.69s
run 19: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.69s
run 20: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.69s
# this change, the test alone under load
run 1: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.76s
run 2: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.75s
run 3: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.76s
run 4: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.73s
run 5: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.75s
run 6: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.76s
run 7: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.75s
run 8: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.75s
run 9: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.73s
run 10: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.75s
run 11: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.71s
run 12: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.74s
run 13: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.76s
run 14: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.72s
run 15: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.78s
run 16: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.77s
run 17: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.70s
run 18: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.66s
run 19: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.75s
run 20: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.76s
# this change, the whole binary under load
run 1: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.74s
run 2: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.76s
run 3: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.72s
run 4: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.80s
run 5: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.76s
run 6: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.79s
run 7: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.80s
run 8: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.77s
run 9: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.74s
run 10: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.76s
run 11: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.78s
run 12: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.76s
run 13: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.77s
run 14: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.76s
run 15: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.73s
run 16: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.72s
run 17: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.79s
run 18: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.70s
run 19: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.78s
run 20: test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.78s
```

</details>

Coverage was not collected for this task: the repository sets no numeric threshold, and the change is a test wait and one worker signal, each with its own tests above.

## Mocked Environment Variables

None.

## Pre-commit hook

The head-commit run is `FULL=1 bash scripts/pre-commit.sh`. Its summary line is recorded in the pull request body, because the run follows the last commit.
