# Task API-F2.38 Walkthrough: Fix the flaky Recent row-facts test

Task row: [API-F2.38](../plan.md). Global task: Task FS-3.1 ([implementation plan](../../../../../../resources/implementation-plan.md)).

Owner decision 2026-12-11, verbatim: "fix the row_facts flake before my macOS run".

The row was opened as API-F2.36. It was renumbered API-F2.38 on 2026-12-11, when `main` gave API-F2.36 and API-F2.37 to the rows of Task FS-2.12. Review replies and the first commits of the branch use the earlier number.

## SRS mapping

## API-S-011: The API MUST expose one paged view operation, with the Recent view computed only from the caller's own succeeded journal entries

No requirement changed. The test that checks one case of the Recent view, a file with no home collection that its library lets the caller read, now reads the view reliably. It still uploads through the router and reads entries that the real journal writer (`JournalWriter`) wrote; nothing is added to the journal by hand. The store behind the writer is the test rig's in-memory `MemoryJournal`, not a host's durable store, so this test says nothing about a durable backend. It asserts the same three facts: the row's action is `uploaded`, and its `collection_id` and `collection_title` are `null`.

## The failure

`recent_guards_a_file_with_no_home_collection_by_its_library` in [`row_facts.rs`](../../tests/integration/row_facts.rs) failed once, in the "Module crate alone: filesquid-api" step of a full hook run on 2026-12-11. It passed in the workspace step of the same run.

```text
---- recent_guards_a_file_with_no_home_collection_by_its_library stdout ----

thread 'recent_guards_a_file_with_no_home_collection_by_its_library' (4020) panicked at crates/api/tests/integration/row_facts.rs:98:28:
no row loose.bin: []
```

## Cause: a race in the test

- A file route answers once its journal entry is queued: `files/command.rs` awaits `journal_entry`, which calls `JournalSender::send`, and then returns the answer. The writer thread of `journal_writer.rs` appends the entry to the store afterwards.
- The Recent view (`files/recent.rs`, `latest_actions`) queries the journal store. It does not wait for the queue.
- The test uploaded a file and read `view=recent` with the plain `view` helper. Every other Recent read in the file that depends on a change just made waits first, through the `recent` helper or an explicit `rig.monitor.journal().flush()`. This read did not. When the read ran before the writer thread, the view was empty.

## Reproduction before the fix

Built as the failing step builds it, the module crate alone, from `apps/filesquid/`:

```text
cargo test -p filesquid-api --test integration_row_facts --locked --no-run
```

The test binary was then run directly from `apps/filesquid/crates/api/`, with `TMPDIR` on a memory file system. The machine has 4 cores. "Load" is 8 busy-loop shell processes (`while :; do :; done`) started before the runs and stopped by PID after them. `$B` is the test binary and `$T` the test's name.

Two sets of runs were made before the fix. The first, during the diagnosis, kept only its counts:

```text
single test, idle: 0/50 failed
single test, 8 busy loops: 2/50 failed
whole binary, 8 busy loops: 1/20 failed
      1 test recent_guards_a_file_with_no_home_collection_by_its_library ... FAILED
      1 test result: FAILED. 19 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.28s
      1 thread 'recent_guards_a_file_with_no_home_collection_by_its_library' (30478) panicked at crates/api/tests/integration/row_facts.rs:98:28:
```

The second kept the output of every run. The test file of `main` (commit `d3aa253`) was built, and under load:

```text
for i in $(seq 1 50); do $B --exact $T 2>&1 | grep "^test \|^test result\|panicked\|^no row"; done
for i in $(seq 1 10); do $B 2>&1 | grep "FAILED\|^test result\|panicked\|^no row"; done
```

The lines of the 50 single-test runs, counted with `sort | uniq -c` after the thread number and the run time were masked (`(tid)`, `N s`):

```text
      8 no row loose.bin: []
      8 test recent_guards_a_file_with_no_home_collection_by_its_library ... FAILED
     42 test recent_guards_a_file_with_no_home_collection_by_its_library ... ok
      8 test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 19 filtered out; finished in N s
     42 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 19 filtered out; finished in N s
      8 thread 'recent_guards_a_file_with_no_home_collection_by_its_library' (tid) panicked at crates/api/tests/integration/row_facts.rs:98:28:
```

The lines of the 10 runs of the whole binary, counted the same way:

```text
      1 no row loose.bin: []
      1 test recent_guards_a_file_with_no_home_collection_by_its_library ... FAILED
      1 test result: FAILED. 19 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in N s
      9 test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in N s
      1 thread 'recent_guards_a_file_with_no_home_collection_by_its_library' (tid) panicked at crates/api/tests/integration/row_facts.rs:98:28:
```

Before the fix the test failed 8 times in 50 alone and once in 10 runs of the binary. No other test of the binary failed in any run.

## The fix

Test only, in `tests/integration/row_facts.rs`:

- A new helper, `recent_rows`, waits for the journal writer (`rig.monitor.journal().flush()`) and then reads the Recent view's rows.
- The `recent` helper is built on it, so the wait lives in one place.
- The failing test reads through `recent_rows`. So does the second read of `the_recent_view_never_shows_another_callers_actions`, which was already safe because a flush ran just before it.

There is no retry, no sleep, no longer timeout and no skipped test. No product code changed.

## Proof after the fix

Same build command, same machine, same load, same two loops, with the fixed test file. The lines of the 50 single-test runs:

```text
     50 test recent_guards_a_file_with_no_home_collection_by_its_library ... ok
     50 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 19 filtered out; finished in N s
```

The lines of the 10 runs of the whole binary:

```text
     10 test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in N s
```

An earlier set of runs after the fix, under the same load, kept only its counts:

```text
after fix, single test, 8 busy loops: 0/50 failed
after fix, whole binary, 8 busy loops: 0/10 failed
after fix, single test, 8 busy loops, further runs: 0/250 failed
```

After the fix the test passed 350 times in 350 alone and the binary 20 times in 20, all under load.

No coverage report was made: the change is one test helper, and no product line gained or lost coverage.

## Reported to the owner, not changed

No product read waits for the journal queue. On a real host, a Recent or journal read made right after a change is acknowledged can miss that change's entry until the writer thread has written it. The gap is normally far below a millisecond; behind a long backlog on the 1,024-entry queue it could be longer. Whether the product should close it (for example by writing the entry before the answer) is an owner decision and is outside this test fix.

## Plan and checklist

- `resources/plan.md`: row API-F2.38, ticked.
- Implementation plan: Task FS-3.1 names the row and rises by 2 hours, to 40 after DE-F3.7 (proposed); the module table lists it; Phase F3 rises from 91 to 93 hours, the MVP total from 1,273 to 1,275 and phases F0 to F3 from 1,413 to 1,415.
- Checklist: the row under Task FS-3.1, ticked; the MVP progress block redrawn.

The row sits under Task FS-3.1 because it is the open MVP task that already carries the flaky-test fixes (DE-F3.5, DE-F3.6). Task FS-2.5, whose API-F2.21 added the test, is closed.

## Mocked Environment Variables

None.

## Hook

The full hook run on the head commit (`FULL=1 bash scripts/pre-commit.sh`, summary line `Test scope: full`) is recorded under "Verification" in the pull request description, with the commit it ran on. It cannot be written here, because this file is part of that commit.
