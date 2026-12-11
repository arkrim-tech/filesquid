# Task API-F2.26 Walkthrough: Streamed copies of any size

Branch `feat/api-f2.26-streamed-copies`, module `filesquid-api` ([plan row](../plan.md)), global Task FS-2.5. Owner decision 2026-10-31, verbatim: "build streamed copies"; the allowance in API-S-011 to refuse a copy over 64 MiB is removed.

## SRS mapping

| SRS ID and title | Covered by |
|---|---|
| [API-S-011](../srs.md) View operation, sort keys, storage use, copy, move and ZIP download: a copy of a file version of any size MUST stream through bounded ranged reads and writes and MUST NOT hold the file in memory, on every host, the desktop included | `integration_streamed_copies` (13 tests, among them a copy dropped while it streams, a copy driven without a Tokio runtime, an empty file, a retry sent while the copy stages, a copy dropped after its stage, a retry right after a dropped copy, the copy adding no head of its source, and the engine bounds bound to the promised 8 MiB and 64 MiB), `integration_streamed_copy_large` (600 MiB), the scenario outline "A copy of any size streams with bounded memory on a disk-backed staging area" (1, 65 and 600 MiB) and the scenario "A source that changes during a streamed copy fails with nothing left staged" of [`copy_provenance_and_streamed_copies_API-S-011.feature`](../../tests/features/copy_provenance_and_streamed_copies_API-S-011.feature), and `filesquid-desktop`'s `integration_streamed_copy` through the `filesquid://` scheme |
| [NFR-003](../../../../../../resources/prd.md#nfr-003-bounded-processing-and-migration-endurance) Bounded processing and migration endurance | `a_copy_above_512_mib_keeps_its_memory_bounded` (peak resident memory grows by at most 256 MiB while 600 MiB are copied), `a_copy_above_64_mib_streams_in_bounded_reads_and_writes` (no read above 8 MiB, no write above 64 MiB) |
| [OCFL-S-026](../../../ocfl/resources/srs.md) Streamed stage of one logical file from a backend | used unchanged through `ChangeModel::stage_file`; the `ocfl` crate is not edited |
| [API-S-026](../srs.md) FileSquid OCFL application profile: the copy's record cites the content its version holds | `a_copy_record_keeps_what_the_owner_sees_and_is_bound_to_the_new_object`, `a_small_copy_is_streamed_too_and_cites_its_content` |
| [API-S-002](../srs.md) Versioned API contract owned by this crate | `unit_contract` (`API_VERSION` 0.46.0), the UI contract drift test in the hook |

## What changed

- **Copy (`src/files/copy.rs`).** `FileService::copy` no longer reads the source into memory. It resolves the storage key of the source's original at its head (`Object::content_key`), stages that content into the new object's staging area with `ChangeModel::stage_file` (ranged reads of at most 8 MiB, at most two passes, multipart parts of at most 64 MiB), and commits it with `commit_staged_original`, the same pair the import uses. `MAX_COPY_BYTES` and its `400 invalid_request` refusal are removed.
- **Release A review round (2026-12-11).** A per-object stage lock, held from before the stage until the attempt settles or, for a dropped copy, until its spawned cleanup finished, so a retry of the same operation never stages while that cleanup could clear its bytes. The copy no longer reads its source's `head` before and after the stage (a filesystem `head` hashes the whole file); the staged SHA-256 must equal the one the source's record cites, whose size the copy takes. The test fixture fails on an unreadable directory, and the transfer bounds are asserted as 8 MiB and 64 MiB literals with a test binding the engine's constants to them. API-S-011 states the best-effort cleanup. `a_retry_right_after_a_dropped_copy_keeps_its_own_stage` passed before the lock as well (the race depends on timing), so it is a regression test, not a proof of the fix; `a_copy_reads_its_source_only_through_the_stage` failed first (5 large heads, now the stage's own 3).
- **Write lock.** The stage runs outside the library's write lock. The lock is taken for the commit only; under it the copy rechecks that no earlier run of the same operation committed the copy (it then answers that copy and makes a best-effort clear of its own stage) and that the source's head is still the expected revision (else `409 conflict`).
- **Failures.** Any failure makes a best-effort clear of the new object's staging area: a failure to clear is logged and the staged bytes may remain, since only an attempt that reuses the same file ID resets that area and a copy with a fresh ID never does. A copy dropped before it settles (a cancelled request, after its source was staged) is cleared by a guard that hands the clearing to a task on the Tokio runtime (CodeRabbit round 1). The spawn is native only; on `wasm32`, where storage backends need not be `Send` (API-S-010), the guard logs and leaves the stage (CodeRabbit round 2). The crate does not build for `wasm32` today, on main as on this branch (API-S-010's recorded gap); the check reports the same errors on both. A copy dropped while the OCFL stage is still streaming its source is cleaned without leaving that stage's multipart upload behind on a Tokio runtime: the stage runs as its own task, which a dropped copy leaves to finish, and the cleanup waits for it before clearing (Cubic round 1). Without a runtime, and on `wasm32`, the stage runs inline and a dropped copy may leave the multipart upload and staging area behind because the guard cannot spawn cleanup (Cubic round 2). A stored original whose two passes of the stage differ, or whose staged SHA-256 is not the one the source's record cites, is `409 conflict` with `source_changed` in the message; one that cannot be read is `409 conflict` with `source_unreadable`. Storage errors are logged, never answered, since they name a storage key.
- **Record (`src/canonical/copy.rs`).** `copy_record` takes the content's SHA-256 and size (from the stage) and not the bytes.
- **Hosts.** No host change. The copy lives in `filesquid-api`, so every host that mounts the router serves it. The desktop opens each library with a staging backend on disk under its data directory (`filesquid_native::open_fs_library_root`), so the staged bytes go there; `filesquid-server` mounts the same router and opens no file library yet (its file routes answer `not_found` until its library tasks open one with `filesquid_native::open_fs_library`, which also stages on disk), so on the server the copy is exercised through the router tests of this crate. An in-memory staging backend holds what it stages, as OCFL-S-026 documents.
- **Contract 0.46.0.** The `copyFile` description states the streaming, the lock and the refusals; no schema changed. `ui/src/api/schema.d.ts` and `contract-version.ts` are regenerated.
- **Docs.** API-S-011 states the stage, the lock and the failure rules; the README's "Run tests" names the new tests and their disk need; the plan row and the root checklist are ticked.
- **Test fixtures.** `tests/support/files_fixture.rs`: the counting backend also records its largest read, largest write, bytes written and reads of at least 1 MiB, the service under test stages through it, and a read hook now runs outside the hook lock. `tests/integration/recently_deleted.rs` opens its second library on that staging backend (one line, a type change only). `tests/support/copy_fixture.rs` is new. The desktop `ImportRig` gains `command` and `install_home_collections`.

TDD: `a_copy_dropped_after_its_stage_leaves_nothing_staged` (CodeRabbit round 1) was written first and failed, leaving the staged blob and index, before the guard was added. `integration_streamed_copies` was written first and failed (4 of 5) against the read-whole copy. The desktop test and the step definitions were written after the service change.

Constraints checked (the gates of the deleted ToDos): no size refusal; reads at most 8 MiB and writes at most 64 MiB; memory bounded above 512 MiB; the desktop scheme; staged bytes on disk; lock for the commit only; a changed or unreadable source fails with nothing committed and its stage cleared on a best-effort basis (the tests see it empty); the copy cites the source's SHA-256 and size; the earlier copy tests pass; contract bumped and types regenerated; no change in the `ocfl` crate.

## Mocked Environment Variables

None.

## Test output

`cargo test -p filesquid-api --locked --test integration_streamed_copies` before the change (the copy still read its source whole and held the write lock from the start):

```text
test a_source_that_cannot_be_read_fails_with_nothing_staged ... FAILED
test a_source_that_changes_while_it_is_read_fails_with_nothing_staged ... FAILED
test a_copy_above_64_mib_streams_in_bounded_reads_and_writes ... FAILED
test another_write_completes_while_a_copy_stages_and_the_stale_copy_is_refused ... FAILED
thread 'a_source_that_cannot_be_read_fails_with_nothing_staged' (5778) panicked at crates/api/tests/integration/streamed_copies.rs:40:5:
thread 'a_source_that_changes_while_it_is_read_fails_with_nothing_staged' (5779) panicked at crates/api/tests/integration/streamed_copies.rs:40:5:
thread 'a_copy_above_64_mib_streams_in_bounded_reads_and_writes' (5776) panicked at crates/api/tests/integration/streamed_copies.rs:73:5:
thread 'tokio-rt-worker' (5788) panicked at crates/api/tests/integration/streamed_copies.rs:134:14:
the rename completes while the copy is staging: Timeout
thread 'another_write_completes_while_a_copy_stages_and_the_stale_copy_is_refused' (5785) panicked at crates/api/tests/integration/streamed_copies.rs:151:10:
the write lock is free while a copy is staging: Elapsed(())
test result: FAILED. 1 passed; 4 failed; 0 ignored; 0 measured; 0 filtered out; finished in 60.41s
```

After the change, `cargo test -p filesquid-api --locked --test integration_streamed_copies --test integration_streamed_copy_large --test unit_canonical --test unit_contract` (the two new binaries in full, then the two changed tests of the others):

```text
     Running tests/integration/streamed_copies.rs (<target>/debug/deps/integration_streamed_copies-403e3c96a3a24c12)
running 13 tests
test a_copy_reads_its_source_only_through_the_stage ... ok
test a_copy_dropped_after_its_stage_leaves_nothing_staged ... ok
test a_copy_runs_on_a_host_without_a_tokio_runtime ... ok
test a_retry_while_the_copy_stages_is_refused_and_leaves_its_stage_alone ... ok
test a_small_copy_is_streamed_too_and_cites_its_content ... ok
test a_source_that_cannot_be_read_fails_with_nothing_staged ... ok
test a_retry_right_after_a_dropped_copy_keeps_its_own_stage ... ok
test an_empty_file_is_copied_too ... ok
test a_source_that_changes_while_it_is_read_fails_with_nothing_staged ... ok
test the_engine_bounds_are_the_bounds_the_copy_promises ... ok
test another_write_completes_while_a_copy_stages_and_the_stale_copy_is_refused ... ok
test a_copy_dropped_while_it_streams_leaves_no_upload_behind ... ok
test a_copy_above_64_mib_streams_in_bounded_reads_and_writes ... ok
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.11s
     Running tests/integration/streamed_copy_large.rs (<target>/debug/deps/integration_streamed_copy_large-91507eb0c6796068)
running 1 test
test a_copy_above_512_mib_keeps_its_memory_bounded ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 18.64s
test a_copy_record_keeps_what_the_owner_sees_and_is_bound_to_the_new_object ... ok
test contract_is_openapi_3_1_with_the_crate_api_version ... ok
```

`cargo test -p filesquid-api --locked` (every test binary passed; the feature harness's section for this task and its totals):

```text
Feature: Copy provenance and streamed copies
  Scenario: A copy's record derives it from its source
   ?  Given copy-history file "report.pdf" at version v3 in collection "Work"
      Step skipped: tests/features/copy_provenance_and_streamed_copies_API-S-011.feature:16:5
  Scenario Outline: A copy of any size streams with bounded memory on a disk-backed staging area
   ✔  Given copy-history file of 1 MiB in collection "Work" of a library whose staging area is on disk
   ✔  When copy-history caller copies it into collection "Archive"
   ✔  Then copy-history copy should have the source's SHA-256 and size
   ✔  And copy-history copy should never hold the whole file in memory, its staged bytes going to the staging area on disk
  Scenario Outline: A copy of any size streams with bounded memory on a disk-backed staging area
   ✔  Given copy-history file of 65 MiB in collection "Work" of a library whose staging area is on disk
   ✔  When copy-history caller copies it into collection "Archive"
   ✔  Then copy-history copy should have the source's SHA-256 and size
   ✔  And copy-history copy should never hold the whole file in memory, its staged bytes going to the staging area on disk
  Scenario Outline: A copy of any size streams with bounded memory on a disk-backed staging area
   ✔  Given copy-history file of 600 MiB in collection "Work" of a library whose staging area is on disk
   ✔  When copy-history caller copies it into collection "Archive"
   ✔  Then copy-history copy should have the source's SHA-256 and size
   ✔  And copy-history copy should never hold the whole file in memory, its staged bytes going to the staging area on disk
  Scenario: The history route of the copy names its source
   ?  Given copy-history copy of "report.pdf" at version v3
      Step skipped: tests/features/copy_provenance_and_streamed_copies_API-S-011.feature:35:5
  Scenario: A source that changes during a streamed copy fails with nothing left staged
   ✔  Given copy-history file of 65 MiB that changes while it is read
   ✔  When copy-history caller copies it into collection "Archive"
   ✔  Then copy-history copy should fail with nothing committed and nothing left staged
47 features
571 scenarios (375 passed, 196 skipped)
1980 steps (1784 passed, 196 skipped)
```

The two skipped scenarios of that feature are the provenance scenarios of Task API-F2.23.

`cargo test -p filesquid-desktop --locked --test integration_streamed_copy`:

```text
     Running tests/integration/streamed_copy.rs (<target>/debug/deps/integration_streamed_copy-97f3eb377cc5ddf3)
test a_copy_above_64_mib_streams_through_the_scheme ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.06s
```

## Coverage

No coverage report is attached. No ADR in `resources/architecture/` names a coverage tool, none is installed here (`cargo llvm-cov` and `cargo tarpaulin` are absent), and no other walkthrough of this crate carries one; adding one is a tooling decision for the owner (reported in the hand-back). The tests above exercise these native paths of `src/files/copy.rs`: the committed copy (0 bytes, 1 MiB, 9 MiB, 65 MiB, 72 MiB, 600 MiB), the stale source at the commit, the changed source, the unreadable source, the retry refused while in flight, the copy dropped after its stage, the copy dropped while it streams, the copy driven without a Tokio runtime (inline stage), the retry right after a dropped copy, and the cleared stage after each failure. Not exercised: the `wasm32` branches (the crate does not build for that target), the no-runtime path of the drop cleanup (a copy dropped with no runtime), a failure of the clearing itself, and a failed stage task.

## Hook

The head-commit run and its `Test scope:` line are in the pull request.
