# Walkthrough: derived progress parts are redrawn on a regeneration branch only

Work on branch `build/decouple-derived-progress`, 2026-12-12, at the owner's request of that day, verbatim: "Yes, dispatch a docs lane to draft that change (hook check, the two rules, and the regeneration step) as a pull request". A tooling and rules change with no plan row of its own, like the earlier gate changes ([change-aware pre-commit](./Task-build-change-aware-pre-commit-Walkthrough.md)); it serves NFR-008 and implements no functional requirement.

## NFR-008: Maintainability and verified engineering

## The problem

Almost every pull request went `dirty` on GitHub as soon as another merged. Each task branch ticked its rows and also rewrote lines computed from everyone's rows: the MVP progress block and its bar, the list of open pull requests inside the block, and the hour totals of the plan. The `mvp-progress` merge driver removed those conflicts in a local merge only; GitHub does not run it.

## What is derived, and who writes it

| Part | File | Written by |
|---|---|---|
| MVP progress block (summary, In progress, Up next, recorded pull requests, timestamp) | `resources/implementation-plan-checklist.md`, between the `mvp-progress` markers | `scripts/docs/update_mvp_progress.py` |
| Progress bar | `resources/assets/mvp-progress.svg` | the same script |
| `(N of M done)` under `## MVP` | the checklist | the same script |
| Hours column of the `\| Phase \| Hours \|` table | `resources/implementation-plan.md` | the same script, **new in this change**. Until now it was kept by hand |
| `Total Estimated Time` bullet | the plan | by hand. It is prose with a history of the totals, so it stays manual and moves to the regeneration pull request |

Not derived, and still edited in the task branch: task rows, ticks, each row's **Estimated Time**, the `(N of M done)` counts of the sections after `## MVP`, and the ordinal numbers of the checklist's global rows. The last two are hand-kept and can still collide when two branches add a global task; see "Left open".

The phase table can be computed because every cell on `main` already equals the sum of its phase's task estimates with superseded tasks left out. `update_mvp_progress.py --check` passed on `main` with the new computation and no change to the table.

## What changed

- `scripts/docs/derived_parts.py` (new): pure functions that name, compare, restore and compute the derived parts.
- `scripts/docs/check_derived_parts.py` (new): the check. On a task branch it compares the working tree with the commit shared with `origin/main` and fails when a derived part differs. On a branch named `docs/progress-<anything>` it runs `update_mvp_progress.py --check` instead. `--restore` puts the base's derived parts back and keeps the rows.
- `scripts/docs/update_mvp_progress.py`: also writes and checks the phase hours table; `--offline` writes without asking GitHub; the block's own explanatory sentence now describes the new procedure (it appears at the first regeneration).
- `scripts/verify_docs.sh`: the step "MVP progress bar" became "Derived progress parts" and runs the new check.
- `.gitattributes`: the two `merge=mvp-progress` lines are removed. A driver that redraws the block during a merge would make every task branch fail the new check after merging `main`. With ordinary text merge a task branch, which no longer changes the block, takes `main`'s copy.
- `scripts/docs/merge_mvp_progress.py` and its tests are kept, unrouted, with a status note; the tests carry their own routing fixture. `scripts/setup-dev-environment.sh` still registers the driver in the clone's git config, which now has no effect. Removing the script, its tests and that registration is a follow-up, not done here to keep this change small.
- Rules: [task-workflow.md](../../.agents/rules/task-workflow.md#derived-progress-parts) has a new section and no longer tells a task to run the generator; [local-verification.md](../../.agents/rules/local-verification.md) describes the gate; the instructions block of the orchestrator role tells workers to leave the derived parts alone. `pr-documentation-update.md`, `sync-logic.md` and `pr-review-loop.md` do not ask for the block or the totals in a branch and are unchanged, as is the owner-only "Current milestone" section.
- [README](../../README.md), "Run tests": the five commands.

This pull request changes no derived part itself.

## Day-to-day procedure

1. A task branch ticks its own boxes and edits its own rows. It does not run `update_mvp_progress.py`.
2. If the hook says a derived part changed, run `python3 scripts/docs/check_derived_parts.py --restore`.
3. After a batch of task pull requests merges, start `docs/progress-<date>` from `origin/main` and run `python3 scripts/docs/update_mvp_progress.py`.
4. On that branch, bring the `Total Estimated Time` bullet in line with the phase table by hand, and open a pull request that holds nothing else.
5. Keep one regeneration pull request open at a time; merge it before starting the next.

## Open pull requests when this merges

A branch that already redrew the block (#212 and #213 on 2026-12-12) fails the new check after it merges `main`. Its author merges `origin/main`, resolves any conflict in the block or the totals by taking `main`'s side, runs `python3 scripts/docs/check_derived_parts.py --restore`, and commits. Its ticks and rows stay. The first `docs/progress-<date>` pull request after this one then redraws everything, including the block's new sentence.

## Left open

- The ordinal numbers of the checklist's global rows and the `(N of M done)` counts after `## MVP` are kept by hand, so two branches that each add a global task can still conflict there.
- Removing the unrouted merge driver, its tests and its registration in the setup script.
- How the next free row ID is allocated is proposed in the pull request description; it is not a rule yet.

## Test output

Tests were written first and failed on the missing modules; then:

```
$ python3 -m unittest discover -s scripts/docs -p 'test_derived_parts.py' -v
test_other_branch_names (test_derived_parts.BranchModeTests.test_other_branch_names) ... ok
test_regeneration_branch_names (test_derived_parts.BranchModeTests.test_regeneration_branch_names) ... ok
test_a_changed_estimate_changes_no_derived_part_of_the_plan (test_derived_parts.ChangedPartsTests.test_a_changed_estimate_changes_no_derived_part_of_the_plan) ... ok
test_a_count_outside_the_mvp_section_is_not_derived (test_derived_parts.ChangedPartsTests.test_a_count_outside_the_mvp_section_is_not_derived) ... ok
test_adding_a_row_changes_no_derived_part (test_derived_parts.ChangedPartsTests.test_adding_a_row_changes_no_derived_part) ... ok
test_an_edited_mvp_count_is_reported (test_derived_parts.ChangedPartsTests.test_an_edited_mvp_count_is_reported) ... ok
test_an_edited_phase_table_is_reported (test_derived_parts.ChangedPartsTests.test_an_edited_phase_table_is_reported) ... ok
test_an_edited_progress_block_is_reported (test_derived_parts.ChangedPartsTests.test_an_edited_progress_block_is_reported) ... ok
test_an_edited_total_is_reported (test_derived_parts.ChangedPartsTests.test_an_edited_total_is_reported) ... ok
test_ticking_a_row_changes_no_derived_part (test_derived_parts.ChangedPartsTests.test_ticking_a_row_changes_no_derived_part) ... ok
test_feature_branch_passes_after_merging_a_regenerated_main (test_derived_parts.CheckScriptTests.test_feature_branch_passes_after_merging_a_regenerated_main) ... ok
test_feature_branch_that_only_ticks_a_row_passes (test_derived_parts.CheckScriptTests.test_feature_branch_that_only_ticks_a_row_passes) ... ok
test_feature_branch_that_regenerates_fails_and_names_the_parts (test_derived_parts.CheckScriptTests.test_feature_branch_that_regenerates_fails_and_names_the_parts) ... ok
test_missing_origin_main_fails_with_the_fix (test_derived_parts.CheckScriptTests.test_missing_origin_main_fails_with_the_fix) ... ok
test_regeneration_branch_fails_while_the_parts_are_stale (test_derived_parts.CheckScriptTests.test_regeneration_branch_fails_while_the_parts_are_stale) ... ok
test_regeneration_branch_passes_once_regenerated (test_derived_parts.CheckScriptTests.test_regeneration_branch_passes_once_regenerated) ... ok
test_restore_makes_a_regenerated_feature_branch_pass_and_keeps_its_tick (test_derived_parts.CheckScriptTests.test_restore_makes_a_regenerated_feature_branch_pass_and_keeps_its_tick) ... ok
test_a_phase_with_no_numeric_estimate_keeps_its_cell (test_derived_parts.PhaseHoursTests.test_a_phase_with_no_numeric_estimate_keeps_its_cell) ... ok
test_a_plan_without_the_table_is_returned_unchanged (test_derived_parts.PhaseHoursTests.test_a_plan_without_the_table_is_returned_unchanged) ... ok
test_sums_estimates_per_phase_and_leaves_out_superseded_tasks (test_derived_parts.PhaseHoursTests.test_sums_estimates_per_phase_and_leaves_out_superseded_tasks) ... ok
test_table_cell_follows_a_changed_estimate (test_derived_parts.PhaseHoursTests.test_table_cell_follows_a_changed_estimate) ... ok
test_table_is_unchanged_when_it_already_matches (test_derived_parts.PhaseHoursTests.test_table_is_unchanged_when_it_already_matches) ... ok
test_restore_checklist_keeps_ticks_and_takes_the_base_block_and_count (test_derived_parts.RestoreTests.test_restore_checklist_keeps_ticks_and_takes_the_base_block_and_count) ... ok
test_restore_plan_keeps_estimates_and_takes_the_base_table_and_total (test_derived_parts.RestoreTests.test_restore_plan_keeps_estimates_and_takes_the_base_table_and_total) ... ok

----------------------------------------------------------------------
Ran 24 tests in 2.018s

OK

$ python3 scripts/docs/check_derived_parts.py; echo "exit $?"
exit 0

$ python3 scripts/docs/update_mvp_progress.py --check; echo "exit $?"   # on this task branch: the block wording changed, so the block is behind until the first regeneration
resources/implementation-plan-checklist.md is stale: run python3 scripts/docs/update_mvp_progress.py
exit 1
```

The regeneration branch and the restore, tried locally on a branch that was not pushed:

```
$ git checkout -q -b docs/progress-trial   # a local trial of the regeneration branch, not pushed
$ python3 scripts/docs/check_derived_parts.py; echo "exit $?"
resources/implementation-plan-checklist.md is stale: run python3 scripts/docs/update_mvp_progress.py
exit 1
$ python3 scripts/docs/update_mvp_progress.py --offline
Wrote resources/implementation-plan-checklist.md
$ python3 scripts/docs/check_derived_parts.py; echo "exit $?"
exit 0
$ git diff --stat -- resources
 resources/implementation-plan-checklist.md | 2 +-
 1 file changed, 1 insertion(+), 1 deletion(-)
$ git checkout -q build/decouple-derived-progress   # the redrawn files travel with the working tree
$ python3 scripts/docs/check_derived_parts.py; echo "exit $?"
Branch 'build/decouple-derived-progress' changes parts that are derived from the task rows:
  - the MVP progress block of the checklist (between the mvp-progress markers)
A task branch changes its own rows only. Put them back with: python3 scripts/docs/check_derived_parts.py --restore
They are redrawn on a regeneration branch (docs/progress-<date>) with: python3 scripts/docs/update_mvp_progress.py
exit 1
$ python3 scripts/docs/check_derived_parts.py --restore
Restored the derived parts of resources/implementation-plan-checklist.md
$ python3 scripts/docs/check_derived_parts.py; echo "exit $?"
exit 0
```

The pre-commit summary line (`Test scope:`) for the head commit is in the pull request description.
