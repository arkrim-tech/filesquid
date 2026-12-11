# Task docs-phase-hours-recount Walkthrough

Owner decision, 2026-12-11, verbatim: "Phase F2 hours (784 on the timeline, 840 summed): one docs pull request that recounts every phase row from its tasks. Arithmetic only; report each difference."

## Method

The Summary Timeline of [`implementation-plan.md`](../implementation-plan.md) states its own rule: numeric `Estimated Time` values only, superseded rows count zero, and gated "after gates" rows count their stated hours. A task belongs to the phase whose `## Phase` heading it sits under. A throwaway script outside the repository read each task's `Estimated Time` (the first number on the line) and its `Status`, and summed per heading. Phases F2, F3 and F5 were also added by hand.

No task estimate, scope, order or wording changed.

## Result

Every phase row equals the sum of its tasks. No number in the table changed.

| Phase row | Stated before | Summed from tasks | Difference | Changed |
|---|---|---|---|---|
| Phase F0 | 266 | 266 | 0 | No |
| Phase F1 | 178 | 178 | 0 | No |
| Phase F2 | 784 | 784 | 0 | No |
| Phase F3 | 87 | 87 | 0 | No |
| Phase F4 | 272 | 272 | 0 | No |
| Phase F3R | 378 | 378 | 0 | No |
| Phase F5 | 120 | 120 | 0 | No |
| Phase C | 221 | 221 | 0 | No |
| Phase I1 | 112 | 112 | 0 | No |
| Phase I2 | 146 | 146 | 0 | No |
| Phase I3 | 46 | 46 | 0 | No |
| Phase I4 | 70 | 70 | 0 | No |
| Phase I5 | 48 | 48 | 0 | No |
| Phase I6 | 82 | 82 | 0 | No |
| Phase I7 | 94 | 94 | 0 | No |
| Phase A | 184 | 184 | 0 | No |
| Phase L | 98 | 98 | 0 | No |
| Phase V | 52 | 52 | 0 | No |
| All 18 rows | 3,238 | 3,238 | 0 | No |

Phase F2 by hand: 48 + 46 + 51 + 214 + 72 + 111 + 79 + 70 + 87 + 6 = 784 (Tasks FS-2.1, FS-2.2, FS-2.4, FS-2.5, 1.1, 1.2, FS-2.8, FS-2.9, FS-2.10 and FS-2.11). Task 1.9 (56 hours) is superseded and counts zero; with it the sum is 840.

## Derived totals

| Total | Stated | Recounted | Changed |
|---|---|---|---|
| Phases F0 to F3 | about 1,315 | 266 + 178 + 784 + 87 = 1,315 | No |
| MVP (closed by Task FS-3.9) | about 1,181 | 1,315 less Tasks FS-2.10 (87), FS-2.11 (6) and FS-3.4 (41) = 1,181 | No |
| Phase F5 | 120 | 68 + 24 + 28 = 120 | No |
| MVP progress block of the checklist | 1181 | generated; `python3 scripts/docs/update_mvp_progress.py --check` exits 0 | No |

Outside the plan and the generated checklist block, no requirements document, `README.md`, module plan or rule repeats a phase total. Task walkthroughs do record the totals of their day, and those are history that is not rewritten. One of them names current values, and they agree with the table: [Task-API-F2.35-Walkthrough.md](../../apps/filesquid/crates/api/resources/tasks/Task-API-F2.35-Walkthrough.md) (Phase F2 784, Phase F5 120, MVP 1,181).

## Review

Cubic round 1 (1 finding, P3): the sentence above first said that no other document repeats a phase total, which the task walkthroughs contradict. It now names what was searched and the walkthrough that holds current values.

## Rows left for the owner

These were not changed, because the plan supports two readings.

| Row | By the table's rule (superseded rows count zero) | With superseded rows | Superseded task |
|---|---|---|---|
| Phase F0 | 266 | 298 | Task 0.7, 32 hours |
| Phase F2 | 784 | 840 | Task 1.9, 56 hours |
| Phase F3R | 378 | 402 | Task 10.4, 24 hours (Task 9.5 is superseded and unscheduled) |
| Total Estimated Time, "about 3,000 developer hours of FileSquid work" | 3,238 for all 18 rows | 2,956 without the gated phases A (184) and L (98) | The plan does not say which rows the figure covers |

With superseded rows counted, all 18 rows sum to 3,350.

## Verification

Raw output of `python3 scripts/docs/update_mvp_progress.py --check`:

```text
exit=0
```

Final line of `bash scripts/pre-commit.sh` on this branch:

```text
✅ All Pre-Commit Hooks Passed! Test scope: docs
```
