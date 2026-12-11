# Task api-writer-redaction-test-timestamp Walkthrough: a redaction test that fails on the clock

Fix branch outside the plan's task rows, found by the full-hook check of main at `478ff63` on 2026-12-11. Test-only: no production code changed.

## Summary of changes

- **The defect.** `trace_layer_journals_warnings_without_free_text_or_unlisted_fields` (`tests/unit/writer.rs`) logs a warning with the unlisted field `gps = "52.37,4.89"` and asserted that the stored entry's whole JSON line does not contain `"52.37"`. The line also holds the entry's `time`, the store's clock in RFC 3339. A warning written at second 52 with milliseconds 370 to 379 has a `time` such as `2026-12-11T04:27:52.370Z`, which contains `52.37`, so the test failed on the clock about once in 6,000 runs. It did so in the second full-hook run on main: `redaction failed for 52.37: {..."time":"2026-12-11T04:27:52.370Z",...,"target_ids":["obj-9"],"error_code":"EIO"}`. The GPS value itself was dropped as an unlisted field; nothing leaked.
- **The fix.** One check, `leaked_secrets`, reads the stored entry field by field. Every field but `time` is checked for each secret. `time` is checked to be exactly the RFC 3339 rendering of the entry's `time_ms`, so it is only the clock and cannot carry text. The other fields that are numbers (`id`, `duration_ms`) are integers and cannot hold a secret with a decimal point.
- **As strong as before, and stronger.** The secrets are the title (`Grandma`), `birthday`, the message words (`could not commit`), the whole GPS value and each of its parts (`52.37`, `4.89`); before, `4.89` and the message were not checked. `a_secret_in_any_stored_field_is_a_leak` proves the check fails when any of them reaches a stored field: a target, the error code, the operation ID, the actor, the process ID or the object reference.
- **Deterministic reproduction.** `a_time_whose_digits_match_a_secret_is_not_a_leak` builds clean entries at times whose digits match a GPS part (`…:52.370Z`, `…:52.379Z`, `…:52.371Z`, `…:04.890Z`). With the old whole-line substring check it failed (below); with the per-field check it passes.

## SRS mapping

## SRS-F-061: Activity journal and live health monitoring (Redaction)

"A test per event type MUST prove entries contain no file contents, titles, captions, pixels, keys or credentials" ([SRS-F-061](../../../../../../resources/srs.md#srs-f-061-activity-journal-and-live-health-monitoring); logging-enforce.md). The redaction test of the journal layer now checks every stored field and no longer depends on the time of day. Tests: `trace_layer_journals_warnings_without_free_text_or_unlisted_fields`, `a_time_whose_digits_match_a_secret_is_not_a_leak`, `a_secret_in_any_stored_field_is_a_leak` (`unit_writer`).

## Sibling assertions checked

Every negative substring assertion (`!….contains(…)`) in `crates/api/tests/` and in the crate's `src/` unit tests was listed and its needles read, looking for a needle that a timestamp, duration, number or generated ID could contain by chance. Only `writer.rs` had one. The others hold no such needle, or search text that cannot hold it:

- `support/navigation_steps.rs` (`handles_opaque`): node handles are `base64url` of ASCII records. The needles `"/"` and `"2025"` cannot occur there: `/` is not in the alphabet, and every 4-character group's first character encodes the top six bits of an ASCII byte (at most 31, so `A` to `f`), which no alignment of `2025` fits. `objects`, `content` and `token` could only occur over random UUID characters with odds near 2^-30 or lower.
- `integration/scope_listing.rs` (`"trips"` in a cursor): the cursor is lowercase hex, which has none of `t`, `r`, `p`, `s`.
- `unit/library_queries.rs` (`"f-1"` in a cursor): the cursor encodes a fixed key, so the result is the same every run.
- Path, SQL, file-name, title, token and operator-name needles (`navigation.rs`, `metadata.rs`, `library_routes.rs`, `files.rs`, `drive_views.rs`, `library_facts.rs`, `commit_linkage.rs`, `content_handles.rs`, `jobs.rs`, `ocfl_validation.rs`, `history.rs`, `journal_coverage.rs`, `host.rs`, `auth.rs`, `local_library.rs`, `import_review.rs`, `recently_deleted.rs`, `replica.rs`, `job_items.rs`, `library.rs`, `client_events.rs`, `location_choice.rs`, `rebuild_job.rs`, `errors.rs`): each needle has letters, a slash, a backslash or punctuation that no RFC 3339 time, integer or hex ID holds.

## Mocked Environment Variables

None.

## Test output

### Failing first

The reproduction against the old whole-line check, `cargo test -p filesquid-api --test unit_writer --locked`:

```text
running 9 tests
test a_replayed_entry_the_store_already_holds_is_announced_once ... ok
test a_secret_in_any_stored_field_is_a_leak ... ok
test an_announcing_store_publishes_and_counts_what_the_store_accepted ... ok
test live_journal_events_carry_the_redacted_entry ... ok
test trace_layer_keeps_display_formatted_whitelisted_fields ... ok
test trace_layer_journals_warnings_without_free_text_or_unlisted_fields ... ok
test a_burst_of_ten_times_capacity_loses_nothing ... ok
test written_entries_are_published_on_the_event_bus_and_counted ... ok
test a_time_whose_digits_match_a_secret_is_not_a_leak ... FAILED
thread 'a_time_whose_digits_match_a_secret_is_not_a_leak' (12600) panicked at crates/api/tests/unit/writer.rs:138:9:
  left: ["52.37"]
 right: []
test result: FAILED. 8 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
error: test failed, to rerun pass `-p filesquid-api --test unit_writer`
```

### After the fix

`cargo test -p filesquid-api --test unit_writer --locked`:

```text
     Running tests/unit/writer.rs
running 9 tests
test a_time_whose_digits_match_a_secret_is_not_a_leak ... ok
test a_secret_in_any_stored_field_is_a_leak ... ok
test a_replayed_entry_the_store_already_holds_is_announced_once ... ok
test an_announcing_store_publishes_and_counts_what_the_store_accepted ... ok
test live_journal_events_carry_the_redacted_entry ... ok
test trace_layer_keeps_display_formatted_whitelisted_fields ... ok
test trace_layer_journals_warnings_without_free_text_or_unlisted_fields ... ok
test written_entries_are_published_on_the_event_bus_and_counted ... ok
test a_burst_of_ten_times_capacity_loses_nothing ... ok
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

## Hook run

`FULL=1 bash scripts/pre-commit.sh` on the head commit; its `Test scope:` line is in the pull request.
