# Task DE-F3.6 Walkthrough: Fix the flaky event resync scenario

Task row: [DE-F3.6](../plan.md). Global task: Task FS-3.1 ([implementation plan](../../../../../../resources/implementation-plan.md)). Owner decision 2026-12-10, verbatim: "add a plan row for the second flaky test".

## Cause

The defect was in the test, not in the event channel. The step that forwards a subscription to the window, `DesktopWorld::drain` in `crates/desktop/tests/features.rs`, ran the forwarder (`pump`) and stopped it with a separate task that set the stop flag after a fixed 50 ms, whether or not anything had been delivered. `pump` checks the stop flag before each read. On a loaded machine (the full hook runs many test binaries at once) the stopper's 50 ms passed before the forwarder's first read, the loop ended with the events still waiting in the subscription, and the window had received nothing: the assertion `world.received.first().expect("an event")` panicked with "an event".

The event channel itself behaves as `desktop_transport_F-057.feature` states: a subscription that lagged yields the `events.resync` hint as its first item (`EventSubscription::next` turns the broadcast channel's `Lagged` into the hint before any later event), so no hint can be overtaken by an event. Every failing run received no event at all, never an event before the hint, which fits a forwarder stopped before its first read and not a reordering.

## Fix

`drain` now takes the scenario's last published event and stops the forwarder when the window has received it: the test sink (`KeepingSink`) sets the stop flag on delivering that event. The process-update scenario stops on its `process.update` event, and the overflow scenario on its last marker (`n` = `EVENT_BUFFER`), the newest event, which the lagged subscription still holds. The forwarder runs inside `tokio::time::timeout` with a 30 s bound (`DRAIN_BOUND`, AGENTS.md §22): it is a bound, not a pause, and a drain that reaches it fails the scenario outright, whatever arrived: the overflow scenario's assertion checks only the first event, so a forwarder that delivered the hint and then stalled must not pass (review round 1). There is no retry around the assertion and no sleep. No product code changed.

## SRS mapping

## DE-S-005: Every API request through the scheme MUST carry a per-launch token, except the public liveness probe `GET /api/v1/health/live` (API-S-015) and the content route `/api/v1/content/<handle>`, whose only credential is a content handle minted with that token

The clause this task exercises: "The event channel MUST use one counted event-bus subscription, forward its resync hints, and reach only the app's own webviews."

Scenarios "A window that fell behind is told to reread" and "An app window receives a published event" of [`desktop_transport_F-057.feature`](../../tests/features/desktop_transport_F-057.feature), PRD [F-057](../../../../../../resources/prd.md#f-057-desktop-and-server-hosts).

## Reproduction (before the fix)

The features target (`cargo test -p filesquid-desktop --features test-webdriver --test features`, the test-instrumented build the hook runs) was built once and its binary run 20 times while eight busy-loop processes kept the machine's four CPUs loaded. Alone, the failure had not reproduced on 2026-12-10. It failed 3 times in 20:

```text
run 1: passed
run 2: passed
run 3: passed
run 4: FAILED (1 step)
run 5: passed
run 6: passed
run 7: passed
run 8: passed
run 9: passed
run 10: passed
run 11: passed
run 12: passed
run 13: passed
run 14: passed
run 15: FAILED (1 step)
run 16: passed
run 17: passed
run 18: FAILED (1 step)
run 19: passed
run 20: passed
```

The failing output, the same in all three runs:

```text
   ✔> Then the activity journal should record one token issue for the owner without the secret
   ✔  Given an app window subscribed to the event channel that is not reading
   ✔  When one more event than the buffer holds is published
   ✘  Then the window should first receive an "events.resync" hint for 1 missed event
      Step failed:
      Defined: tests/features/desktop_transport_F-057.feature:40:5
      Matched: crates/desktop/tests/features.rs:339:1
      Step panicked. Captured output: an event
71 scenarios (70 passed, 1 failed)
335 steps (334 passed, 1 failed)
```

## After the fix

The same binary, rebuilt, run 20 times under the same load:

```text
run 1: 71 scenarios (71 passed)
run 2: 71 scenarios (71 passed)
run 3: 71 scenarios (71 passed)
run 4: 71 scenarios (71 passed)
run 5: 71 scenarios (71 passed)
run 6: 71 scenarios (71 passed)
run 7: 71 scenarios (71 passed)
run 8: 71 scenarios (71 passed)
run 9: 71 scenarios (71 passed)
run 10: 71 scenarios (71 passed)
run 11: 71 scenarios (71 passed)
run 12: 71 scenarios (71 passed)
run 13: 71 scenarios (71 passed)
run 14: 71 scenarios (71 passed)
run 15: 71 scenarios (71 passed)
run 16: 71 scenarios (71 passed)
run 17: 71 scenarios (71 passed)
run 18: 71 scenarios (71 passed)
run 19: 71 scenarios (71 passed)
run 20: 71 scenarios (71 passed)
```

Those 20 runs used the first fix, in which a drain that reached its bound kept what arrived. Review round 1 made reaching the bound fail the scenario outright. The rebuilt binary with that stricter drain, run 10 times under the same load:

```text
run 1: 71 scenarios (71 passed)
run 2: 71 scenarios (71 passed)
run 3: 71 scenarios (71 passed)
run 4: 71 scenarios (71 passed)
run 5: 71 scenarios (71 passed)
run 6: 71 scenarios (71 passed)
run 7: 71 scenarios (71 passed)
run 8: 71 scenarios (71 passed)
run 9: 71 scenarios (71 passed)
run 10: 71 scenarios (71 passed)
```

Clippy: `cargo clippy -p filesquid-desktop --features test-webdriver --all-targets --locked -- -D warnings` exits 0.

## Coverage

The repository sets no numeric coverage threshold for the Rust crates and installs no coverage tool. The change is to a test step; both scenarios that use it ran in every run above.

## Mocked Environment Variables

None.

## Hook run

The head-commit run, `FULL=1 bash scripts/pre-commit.sh`, is recorded in the pull request.
