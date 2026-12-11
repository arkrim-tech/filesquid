# Task API-F2.36 Walkthrough: Fix the flaky Recent row-facts test

Task row: [API-F2.36](../plan.md). Global task: Task FS-3.1 ([implementation plan](../../../../../../resources/implementation-plan.md)).

Owner decision 2026-12-11, verbatim: "fix the row_facts flake before my macOS run".

## SRS mapping

## API-S-011: The API MUST expose one paged view operation, with the Recent view computed only from the caller's own succeeded journal entries

No requirement changed. The test that checks one case of the Recent view, a file with no home collection that its library lets the caller read, now reads the view reliably. It still uploads through the router, reads the real journal store through the real journal writer, and asserts the same three facts: the row's action is `uploaded`, and its `collection_id` and `collection_title` are `null`.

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

Built as the failing step builds it, the module crate alone: `cargo test -p filesquid-api --test integration_row_facts --locked --no-run` from `apps/filesquid/`. The test binary was then run directly from `apps/filesquid/crates/api/`, with `TMPDIR` on a memory file system. The machine has 4 cores. "Load" is 8 busy-loop shell processes started before the runs and stopped by PID after them.

```text
single test, idle: 0/50 failed
single test, 8 busy loops: 2/50 failed
whole binary, 8 busy loops: 1/20 failed
      1 test recent_guards_a_file_with_no_home_collection_by_its_library ... FAILED
      1 test result: FAILED. 19 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.28s
      1 thread 'recent_guards_a_file_with_no_home_collection_by_its_library' (30478) panicked at crates/api/tests/integration/row_facts.rs:98:28:
```

No other test of the binary failed in those runs.

## The fix

Test only, in `tests/integration/row_facts.rs`:

- A new helper, `recent_rows`, waits for the journal writer (`rig.monitor.journal().flush()`) and then reads the Recent view's rows.
- The `recent` helper is built on it, so the wait lives in one place.
- The failing test reads through `recent_rows`. So does the second read of `the_recent_view_never_shows_another_callers_actions`, which was already safe because a flush ran just before it.

There is no retry, no sleep, no longer timeout and no skipped test. No product code changed.

## Proof after the fix

Same build, same machine, same load.

```text
after fix, single test, 8 busy loops: 0/50 failed
after fix, whole binary, 8 busy loops: 0/10 failed
after fix, single test, 8 busy loops, further runs: 0/250 failed
test the_recent_view_says_incomplete_when_its_journal_page_bound_cut_it_off ... ok

test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.16s
```

Before the fix the single test failed 2 times in 50 under this load. After it, none of 300 runs failed.

## Reported to the owner, not changed

No product read waits for the journal queue. On a real host, a Recent or journal read made right after a change is acknowledged can miss that change's entry until the writer thread has written it. The gap is normally far below a millisecond; behind a long backlog on the 1,024-entry queue it could be longer. Whether the product should close it (for example by writing the entry before the answer) is an owner decision and is outside this test fix.

## Plan and checklist

- `resources/plan.md`: row API-F2.36, ticked.
- Implementation plan: Task FS-3.1 names the row and rises from 34 to 36 hours (proposed); the module table lists it; Phase F3 rises from 87 to 89 hours, the MVP total from 1,181 to 1,183 and phases F0 to F3 from 1,319 to 1,321.
- Checklist: the row under Task FS-3.1, ticked; the MVP progress block redrawn.

The row sits under Task FS-3.1 because it is the open MVP task that already carries the flaky-test fixes (DE-F3.5, DE-F3.6). Task FS-2.5, whose API-F2.21 added the test, is closed.

## Mocked Environment Variables

None.

## Hook

The full hook run on the head commit (`FULL=1 bash scripts/pre-commit.sh`, summary line `Test scope: full`) is recorded in the pull request description with the commit it ran on.
