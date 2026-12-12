# Walkthrough: the checklist is brought up to date on a regeneration branch only

Work on branch `build/checklist-on-regeneration-branch-only`, 2026-12-12. Owner decision of that day, verbatim: "Add a rule to skip having to update the implementation checklist which keeps causing merge conflicts. You can update it at the very end when all PRs are merged." A tooling and rules change with no plan row of its own, like [the change it extends](./Task-build-decouple-derived-progress-Walkthrough.md).

## NFR-008: Maintainability and verified engineering

Traceability: [NFR-008](../prd.md#nfr-008-maintainability-and-verified-engineering). No SRS row, feature file or product code changes.

## The problem

[The earlier change](./Task-build-decouple-derived-progress-Walkthrough.md) moved the progress block, the bar, the count and the phase hours onto regeneration branches. Task branches still ticked boxes and added lines in `resources/implementation-plan-checklist.md`. Two branches that tick neighbouring lines, or add a line in the same place, still collide, so pull requests kept going `dirty`.

## What changed

- **Rule.** [task-workflow.md](../../.agents/rules/task-workflow.md#derived-progress-parts): the whole checklist is a derived part. A task branch ticks its box and edits its row only in its module `plan.md` and, for a global task, in `resources/implementation-plan.md`. A regeneration branch (`docs/progress-<date>`), opened once every open task pull request of the batch is merged (a pull request left open for the owner does not hold it back), copies the ticks into the checklist, has its missing lines added or moved by hand, and then redraws the progress parts as before. The rule records the owner's sentence, says that the checklist on `main` can be behind the plans between regenerations and that the plans are the record, and takes precedence over the phrase "and the matching boxes in the repository-root resources/implementation-plan-checklist.md" in a row's Agent Prompt or Description. That phrase and its variants occur 389 times in the plans, and none was rewritten.
- **Other statements brought in line.** "Global versus module prompts" in the same rule; step 6 of the three engineer role files; the start-up steps, the instructions block, the Merge procedure bullet and the closing summary of the orchestrator role; the "Checkboxes and artifacts" table, the shared prompt template, the sentence under it and instruction 12 of [implementation-plan.md](../implementation-plan.md#instructions); the gate table of [local-verification.md](../../.agents/rules/local-verification.md#the-gates); the [README](../../README.md), "Run tests".
- **Gate.** `scripts/docs/check_derived_parts.py`, run by `scripts/verify_docs.sh`: on a branch that is not a regeneration branch, any difference in the checklist from the commit shared with `origin/main` fails, with the fix in the message. `--restore` puts the file back. The block and the count are still named when they differ, and every earlier check still runs.
- **Tooling.** `scripts/docs/checklist_ticks.py` (pure functions) and `scripts/docs/sync_checklist_ticks.py` (reads and writes). The script sets each checklist box to the tick of the row in the plan its line links. It reports every plan row with no checklist line and every checklist line with no plan row, and proposes no position. `--check` writes nothing. It fails closed: a checkbox line it cannot read, in the checklist or in a plan, and a task ID with two rows in one plan are named as faults, nothing is written while one exists, and an argument other than `--check` is refused with exit code 2. On a regeneration branch the gate runs `sync_checklist_ticks.py --check` and then `update_mvp_progress.py --check`.

Nothing is regenerated and nothing is ticked in this pull request. The checklist, the bar, the phase table and the total bullet are byte-identical to `origin/main`.

## Choices made

- **Which plans are read.** The implementation plan and the module plans that `update_mvp_progress.py` already reads: every `apps/filesquid/crates/*/resources/plan.md` and `apps/filesquid/ui/resources/plan.md`. ImageSquid's plan is not read, because its rows are not listed in the checklist.
- **Which rows need a line.** Every row of those plans whose Status does not begin `**Superseded**`. That is wider than "rows of a listed global task", and it is what `origin/main` already satisfies (see below). When a listed global task's row links the module row, the message names that task as a hint. It never names a position.
- **A row or line with no counterpart fails the check on a regeneration branch**, and makes the write mode exit 1 after it has copied the ticks. The rule has the regeneration branch add those lines, so the gate holds it to that.
- **`--restore` now puts the whole checklist back.** It used to keep the branch's checklist ticks. Those ticks belong in the plans now, and the plans are not touched by the restore, apart from the phase table and the total bullet as before.

## The state of `origin/main`

Checked at `origin/main` 0809a25 with the new script, before any other edit:

- Checklist ticks that differ from the plans: **none**. All 394 box lines carry the tick of their plan row.
- Checklist lines with no plan row: **none**.
- Plan rows with no checklist line: ten, all superseded, so none is reported. They are global Tasks 0.7, 1.9, 9.5 and 10.4, and module rows CP-0.8, CO-9.2, DE-D.1, MD-0.6, IO-1.3 and IO-D.2.

So there is nothing to leave for the next regeneration branch from this pull request.

## Review round 1

The reviewer's nine findings were all taken. In the tooling: checkbox lines that the parsers cannot read and repeated task IDs are now faults (tests in `FaultTests`); only a global task's Description is read for the placement hint (`NamingTests`); an unknown argument is refused; the prose-box test now checks the line that holds the prose box. In the documents: the orchestrator's Merge procedure bullet points at the rule's numbered steps and no longer repeats part of them, and its trigger covers every change to a task row; this walkthrough states the owner-held exception and carries the coverage summary below.

## Review round 2

Two findings, both taken. A task row with a blank ID is a fault and is not read (`test_a_task_row_with_a_blank_id_is_named_and_not_read`). The rule now says where a faulty line is corrected: a checklist line on the regeneration branch, a plan line in a pull request of its own that merges first.

The new test before its fix:

```
$ cd scripts/docs && python3 -m unittest test_checklist_ticks 2>&1 | grep -E '^(ERROR|FAIL):|^Ran|^FAILED|^OK'
FAIL: test_a_task_row_with_a_blank_id_is_named_and_not_read (test_checklist_ticks.FaultTests.test_a_task_row_with_a_blank_id_is_named_and_not_read)
Ran 37 tests in 0.006s
FAILED (failures=1)
```

## Review round 3

One finding, taken: the output of that failing run is now quoted above.

## Left open

- Pull requests that are open now and already tick the checklist will fail the hook after they merge `origin/main` with this change. The fix is the one the message names: `python3 scripts/docs/check_derived_parts.py --restore`. Their ticks in the plans are kept.
- The "Current milestone" table of [pr-review-loop.md](../../.agents/rules/pr-review-loop.md#current-milestone) defines the milestone's scope as the "MVP" section of the checklist. A row that a task branch adds to the plans is not in that section until the next regeneration. Only the owner edits that table, so it is not changed here.
- [capability-register.md](../capability-register.md) and [foundation-evidence.md](../foundation-evidence.md) name the checklist's ticks as their source. Both are snapshots taken at Task 0.8, when the two agreed, and are left as they are.
- The position of a checklist line is still decided and reviewed by a person. No script checks it.

## Mocked Environment Variables

None. The tests set `GIT_CONFIG_GLOBAL` to the null device and `GIT_CONFIG_NOSYSTEM=1` for their throwaway repositories only.

## Test output

TDD: the tests were written first. The run before any implementation (95 tests found; the new test file could not be imported, and the changed expectations failed):

```
$ python3 -m unittest discover -s scripts/docs -p 'test_*.py' 2>&1 | grep -E '^(ERROR|FAIL):|^Ran|^FAILED'
ERROR: test_checklist_ticks (unittest.loader._FailedTest.test_checklist_ticks)
ERROR: test_a_count_outside_the_mvp_section_is_reported_as_the_whole_file (test_derived_parts.ChangedPartsTests.test_a_count_outside_the_mvp_section_is_reported_as_the_whole_file)
ERROR: test_adding_a_checklist_line_is_reported_as_the_whole_file (test_derived_parts.ChangedPartsTests.test_adding_a_checklist_line_is_reported_as_the_whole_file)
ERROR: test_an_edited_mvp_count_is_still_named (test_derived_parts.ChangedPartsTests.test_an_edited_mvp_count_is_still_named)
ERROR: test_an_edited_progress_block_is_still_named (test_derived_parts.ChangedPartsTests.test_an_edited_progress_block_is_still_named)
ERROR: test_editing_the_hand_written_words_of_the_checklist_is_reported (test_derived_parts.ChangedPartsTests.test_editing_the_hand_written_words_of_the_checklist_is_reported)
ERROR: test_ticking_a_checklist_box_is_reported_as_the_whole_file (test_derived_parts.ChangedPartsTests.test_ticking_a_checklist_box_is_reported_as_the_whole_file)
ERROR: test_a_bar_the_base_does_not_have_is_not_reported (test_derived_parts.CheckScriptTests.test_a_bar_the_base_does_not_have_is_not_reported)
ERROR: test_feature_branch_passes_after_merging_a_regenerated_main (test_derived_parts.CheckScriptTests.test_feature_branch_passes_after_merging_a_regenerated_main)
ERROR: test_feature_branch_that_adds_a_checklist_line_fails (test_derived_parts.CheckScriptTests.test_feature_branch_that_adds_a_checklist_line_fails)
ERROR: test_feature_branch_that_commits_a_checklist_tick_still_fails (test_derived_parts.CheckScriptTests.test_feature_branch_that_commits_a_checklist_tick_still_fails)
ERROR: test_feature_branch_that_regenerates_fails_and_names_the_parts (test_derived_parts.CheckScriptTests.test_feature_branch_that_regenerates_fails_and_names_the_parts)
ERROR: test_feature_branch_that_ticks_its_plan_row_passes (test_derived_parts.CheckScriptTests.test_feature_branch_that_ticks_its_plan_row_passes)
ERROR: test_feature_branch_that_ticks_the_checklist_fails_and_names_the_fix (test_derived_parts.CheckScriptTests.test_feature_branch_that_ticks_the_checklist_fails_and_names_the_fix)
ERROR: test_missing_origin_main_fails_with_the_fix (test_derived_parts.CheckScriptTests.test_missing_origin_main_fails_with_the_fix)
ERROR: test_offline_write_is_refused_without_a_recorded_timestamp (test_derived_parts.CheckScriptTests.test_offline_write_is_refused_without_a_recorded_timestamp)
ERROR: test_regeneration_branch_fails_when_a_box_is_ticked_by_hand_without_its_plan_row (test_derived_parts.CheckScriptTests.test_regeneration_branch_fails_when_a_box_is_ticked_by_hand_without_its_plan_row)
ERROR: test_regeneration_branch_fails_while_a_plan_row_has_no_checklist_line (test_derived_parts.CheckScriptTests.test_regeneration_branch_fails_while_a_plan_row_has_no_checklist_line)
ERROR: test_regeneration_branch_fails_while_the_checklist_is_behind_the_plans (test_derived_parts.CheckScriptTests.test_regeneration_branch_fails_while_the_checklist_is_behind_the_plans)
ERROR: test_regeneration_branch_fails_while_the_parts_are_stale (test_derived_parts.CheckScriptTests.test_regeneration_branch_fails_while_the_parts_are_stale)
ERROR: test_regeneration_branch_passes_once_synced_and_regenerated (test_derived_parts.CheckScriptTests.test_regeneration_branch_passes_once_synced_and_regenerated)
ERROR: test_restore_puts_the_checklist_back_and_keeps_the_plan_tick (test_derived_parts.CheckScriptTests.test_restore_puts_the_checklist_back_and_keeps_the_plan_tick)
FAIL: test_restore_checklist_takes_the_whole_base_file (test_derived_parts.RestoreTests.test_restore_checklist_takes_the_whole_base_file)
Ran 95 tests in 3.676s
FAILED (failures=1, errors=22)
```

After the implementation:

```
$ cd scripts/docs && python3 -m unittest -v test_checklist_ticks test_derived_parts
test_each_difference_names_the_line_the_task_and_the_plan (test_checklist_ticks.DifferenceTests.test_each_difference_names_the_line_the_task_and_the_plan) ... ok
test_no_difference_when_in_step (test_checklist_ticks.DifferenceTests.test_no_difference_when_in_step) ... ok
test_a_checklist_box_in_another_bullet_style_is_named (test_checklist_ticks.FaultTests.test_a_checklist_box_in_another_bullet_style_is_named) ... ok
test_a_plan_box_in_another_form_is_named (test_checklist_ticks.FaultTests.test_a_plan_box_in_another_form_is_named) ... ok
test_a_repeated_task_id_in_one_plan_is_named (test_checklist_ticks.FaultTests.test_a_repeated_task_id_in_one_plan_is_named) ... ok
test_a_task_row_with_a_blank_id_is_named_and_not_read (test_checklist_ticks.FaultTests.test_a_task_row_with_a_blank_id_is_named_and_not_read) ... ok
test_well_formed_documents_have_no_fault (test_checklist_ticks.FaultTests.test_well_formed_documents_have_no_fault) ... ok
test_a_description_that_continues_in_nested_bullets_is_read_whole (test_checklist_ticks.NamingTests.test_a_description_that_continues_in_nested_bullets_is_read_whole) ... ok
test_a_link_in_another_field_is_not_a_dispatch (test_checklist_ticks.NamingTests.test_a_link_in_another_field_is_not_a_dispatch) ... ok
test_a_box_in_prose_is_not_a_checklist_line (test_checklist_ticks.ParseTests.test_a_box_in_prose_is_not_a_checklist_line) ... ok
test_a_repeated_plan_row_keeps_the_first_tick (test_checklist_ticks.ParseTests.test_a_repeated_plan_row_keeps_the_first_tick) ... ok
test_checklist_boxes_name_their_task_and_source_plan (test_checklist_ticks.ParseTests.test_checklist_boxes_name_their_task_and_source_plan) ... ok
test_plan_rows_carry_their_tick_and_whether_they_are_superseded (test_checklist_ticks.ParseTests.test_plan_rows_carry_their_tick_and_whether_they_are_superseded) ... ok
test_the_source_plan_is_the_link_target_seen_from_the_checklist (test_checklist_ticks.ParseTests.test_the_source_plan_is_the_link_target_seen_from_the_checklist) ... ok
test_a_line_with_no_row_fails_both_modes (test_checklist_ticks.ScriptTests.test_a_line_with_no_row_fails_both_modes) ... ok
test_a_repeated_plan_row_fails_both_modes_and_nothing_is_written (test_checklist_ticks.ScriptTests.test_a_repeated_plan_row_fails_both_modes_and_nothing_is_written) ... ok
test_a_row_with_no_line_fails_both_modes_and_is_left_for_a_person_to_place (test_checklist_ticks.ScriptTests.test_a_row_with_no_line_fails_both_modes_and_is_left_for_a_person_to_place) ... ok
test_an_unknown_argument_is_refused_before_anything_is_read_or_written (test_checklist_ticks.ScriptTests.test_an_unknown_argument_is_refused_before_anything_is_read_or_written) ... ok
test_an_unreadable_checklist_line_fails_both_modes_and_nothing_is_written (test_checklist_ticks.ScriptTests.test_an_unreadable_checklist_line_fails_both_modes_and_nothing_is_written) ... ok
test_check_mode_fails_on_a_difference_names_the_fix_and_writes_nothing (test_checklist_ticks.ScriptTests.test_check_mode_fails_on_a_difference_names_the_fix_and_writes_nothing) ... ok
test_check_mode_passes_when_in_step (test_checklist_ticks.ScriptTests.test_check_mode_passes_when_in_step) ... ok
test_write_mode_copies_the_ticks_and_names_each_changed_box (test_checklist_ticks.ScriptTests.test_write_mode_copies_the_ticks_and_names_each_changed_box) ... ok
test_write_mode_still_copies_the_ticks_when_a_row_has_no_line (test_checklist_ticks.ScriptTests.test_write_mode_still_copies_the_ticks_when_a_row_has_no_line) ... ok
test_write_mode_writes_nothing_when_in_step (test_checklist_ticks.ScriptTests.test_write_mode_writes_nothing_when_in_step) ... ok
test_a_checklist_in_step_is_returned_unchanged (test_checklist_ticks.SyncTests.test_a_checklist_in_step_is_returned_unchanged) ... ok
test_a_line_whose_plan_was_not_read_keeps_its_tick (test_checklist_ticks.SyncTests.test_a_line_whose_plan_was_not_read_keeps_its_tick) ... ok
test_a_line_with_no_plan_row_keeps_its_tick (test_checklist_ticks.SyncTests.test_a_line_with_no_plan_row_keeps_its_tick) ... ok
test_every_box_takes_the_tick_of_its_plan_row (test_checklist_ticks.SyncTests.test_every_box_takes_the_tick_of_its_plan_row) ... ok
test_only_the_tick_marks_change (test_checklist_ticks.SyncTests.test_only_the_tick_marks_change) ... ok
test_a_checklist_line_that_links_a_plan_that_was_not_read_is_reported (test_checklist_ticks.UnmatchedTests.test_a_checklist_line_that_links_a_plan_that_was_not_read_is_reported) ... ok
test_a_checklist_line_with_no_plan_row_is_reported (test_checklist_ticks.UnmatchedTests.test_a_checklist_line_with_no_plan_row_is_reported) ... ok
test_a_global_row_with_no_line_is_reported (test_checklist_ticks.UnmatchedTests.test_a_global_row_with_no_line_is_reported) ... ok
test_a_line_under_another_plan_does_not_count_for_a_row (test_checklist_ticks.UnmatchedTests.test_a_line_under_another_plan_does_not_count_for_a_row) ... ok
test_a_module_row_with_no_line_is_reported_with_the_listed_task_that_names_it (test_checklist_ticks.UnmatchedTests.test_a_module_row_with_no_line_is_reported_with_the_listed_task_that_names_it) ... ok
test_a_superseded_row_needs_no_line_until_it_is_no_longer_superseded (test_checklist_ticks.UnmatchedTests.test_a_superseded_row_needs_no_line_until_it_is_no_longer_superseded) ... ok
test_naming_tasks_maps_each_linked_module_row_to_its_global_tasks (test_checklist_ticks.UnmatchedTests.test_naming_tasks_maps_each_linked_module_row_to_its_global_tasks) ... ok
test_nothing_is_reported_when_every_row_has_a_line (test_checklist_ticks.UnmatchedTests.test_nothing_is_reported_when_every_row_has_a_line) ... ok
test_other_branch_names (test_derived_parts.BranchModeTests.test_other_branch_names) ... ok
test_regeneration_branch_names (test_derived_parts.BranchModeTests.test_regeneration_branch_names) ... ok
test_a_changed_estimate_changes_no_derived_part_of_the_plan (test_derived_parts.ChangedPartsTests.test_a_changed_estimate_changes_no_derived_part_of_the_plan) ... ok
test_a_count_outside_the_mvp_section_is_reported_as_the_whole_file (test_derived_parts.ChangedPartsTests.test_a_count_outside_the_mvp_section_is_reported_as_the_whole_file) ... ok
test_adding_a_checklist_line_is_reported_as_the_whole_file (test_derived_parts.ChangedPartsTests.test_adding_a_checklist_line_is_reported_as_the_whole_file) ... ok
test_an_edited_mvp_count_is_still_named (test_derived_parts.ChangedPartsTests.test_an_edited_mvp_count_is_still_named) ... ok
test_an_edited_phase_table_is_reported (test_derived_parts.ChangedPartsTests.test_an_edited_phase_table_is_reported) ... ok
test_an_edited_progress_block_is_still_named (test_derived_parts.ChangedPartsTests.test_an_edited_progress_block_is_still_named) ... ok
test_an_edited_total_is_reported (test_derived_parts.ChangedPartsTests.test_an_edited_total_is_reported) ... ok
test_an_unchanged_checklist_changes_no_derived_part (test_derived_parts.ChangedPartsTests.test_an_unchanged_checklist_changes_no_derived_part) ... ok
test_editing_the_hand_written_words_of_the_checklist_is_reported (test_derived_parts.ChangedPartsTests.test_editing_the_hand_written_words_of_the_checklist_is_reported) ... ok
test_ticking_a_checklist_box_is_reported_as_the_whole_file (test_derived_parts.ChangedPartsTests.test_ticking_a_checklist_box_is_reported_as_the_whole_file) ... ok
test_a_bar_the_base_does_not_have_is_not_reported (test_derived_parts.CheckScriptTests.test_a_bar_the_base_does_not_have_is_not_reported) ... ok
test_feature_branch_passes_after_merging_a_regenerated_main (test_derived_parts.CheckScriptTests.test_feature_branch_passes_after_merging_a_regenerated_main) ... ok
test_feature_branch_that_adds_a_checklist_line_fails (test_derived_parts.CheckScriptTests.test_feature_branch_that_adds_a_checklist_line_fails) ... ok
test_feature_branch_that_commits_a_checklist_tick_still_fails (test_derived_parts.CheckScriptTests.test_feature_branch_that_commits_a_checklist_tick_still_fails) ... ok
test_feature_branch_that_regenerates_fails_and_names_the_parts (test_derived_parts.CheckScriptTests.test_feature_branch_that_regenerates_fails_and_names_the_parts) ... ok
test_feature_branch_that_ticks_its_plan_row_passes (test_derived_parts.CheckScriptTests.test_feature_branch_that_ticks_its_plan_row_passes) ... ok
test_feature_branch_that_ticks_the_checklist_fails_and_names_the_fix (test_derived_parts.CheckScriptTests.test_feature_branch_that_ticks_the_checklist_fails_and_names_the_fix) ... ok
test_missing_origin_main_fails_with_the_fix (test_derived_parts.CheckScriptTests.test_missing_origin_main_fails_with_the_fix) ... ok
test_offline_write_is_refused_without_a_recorded_timestamp (test_derived_parts.CheckScriptTests.test_offline_write_is_refused_without_a_recorded_timestamp) ... ok
test_regeneration_branch_fails_when_a_box_is_ticked_by_hand_without_its_plan_row (test_derived_parts.CheckScriptTests.test_regeneration_branch_fails_when_a_box_is_ticked_by_hand_without_its_plan_row) ... ok
test_regeneration_branch_fails_while_a_plan_row_has_no_checklist_line (test_derived_parts.CheckScriptTests.test_regeneration_branch_fails_while_a_plan_row_has_no_checklist_line) ... ok
test_regeneration_branch_fails_while_the_checklist_is_behind_the_plans (test_derived_parts.CheckScriptTests.test_regeneration_branch_fails_while_the_checklist_is_behind_the_plans) ... ok
test_regeneration_branch_fails_while_the_parts_are_stale (test_derived_parts.CheckScriptTests.test_regeneration_branch_fails_while_the_parts_are_stale) ... ok
test_regeneration_branch_passes_once_synced_and_regenerated (test_derived_parts.CheckScriptTests.test_regeneration_branch_passes_once_synced_and_regenerated) ... ok
test_restore_puts_the_checklist_back_and_keeps_the_plan_tick (test_derived_parts.CheckScriptTests.test_restore_puts_the_checklist_back_and_keeps_the_plan_tick) ... ok
test_check_fails_when_a_base_file_cannot_be_shown (test_derived_parts.GitFailureTests.test_check_fails_when_a_base_file_cannot_be_shown) ... ok
test_check_fails_when_the_base_tree_cannot_be_listed (test_derived_parts.GitFailureTests.test_check_fails_when_the_base_tree_cannot_be_listed) ... ok
test_check_fails_when_the_branch_cannot_be_named (test_derived_parts.GitFailureTests.test_check_fails_when_the_branch_cannot_be_named) ... ok
test_restore_fails_and_writes_nothing_when_a_base_file_cannot_be_shown (test_derived_parts.GitFailureTests.test_restore_fails_and_writes_nothing_when_a_base_file_cannot_be_shown) ... ok
test_restore_fails_and_writes_nothing_when_the_base_tree_cannot_be_listed (test_derived_parts.GitFailureTests.test_restore_fails_and_writes_nothing_when_the_base_tree_cannot_be_listed) ... ok
test_a_phase_with_no_numeric_estimate_keeps_its_cell (test_derived_parts.PhaseHoursTests.test_a_phase_with_no_numeric_estimate_keeps_its_cell) ... ok
test_a_plan_without_the_table_is_returned_unchanged (test_derived_parts.PhaseHoursTests.test_a_plan_without_the_table_is_returned_unchanged) ... ok
test_a_superseded_status_after_the_estimate_still_leaves_the_task_out (test_derived_parts.PhaseHoursTests.test_a_superseded_status_after_the_estimate_still_leaves_the_task_out) ... ok
test_sums_estimates_per_phase_and_leaves_out_superseded_tasks (test_derived_parts.PhaseHoursTests.test_sums_estimates_per_phase_and_leaves_out_superseded_tasks) ... ok
test_table_cell_follows_a_changed_estimate (test_derived_parts.PhaseHoursTests.test_table_cell_follows_a_changed_estimate) ... ok
test_table_is_unchanged_when_it_already_matches (test_derived_parts.PhaseHoursTests.test_table_is_unchanged_when_it_already_matches) ... ok
test_restore_checklist_takes_the_whole_base_file (test_derived_parts.RestoreTests.test_restore_checklist_takes_the_whole_base_file) ... ok
test_restore_plan_keeps_estimates_and_takes_the_base_table_and_total (test_derived_parts.RestoreTests.test_restore_plan_keeps_estimates_and_takes_the_base_table_and_total) ... ok

----------------------------------------------------------------------
Ran 77 tests in 3.431s

OK
```

```
$ python3 -m unittest discover -s scripts/docs -p 'test_*.py'   # the whole scripts/docs suite
...................................................................................................................................
----------------------------------------------------------------------
Ran 131 tests in 7.072s

OK
```

The tests for the review findings, before their fixes:

```
$ cd scripts/docs && python3 -m unittest test_checklist_ticks 2>&1 | grep -E '^(ERROR|FAIL):|^Ran|^FAILED|^OK'
ERROR: test_a_checklist_box_in_another_bullet_style_is_named (test_checklist_ticks.FaultTests.test_a_checklist_box_in_another_bullet_style_is_named)
ERROR: test_a_plan_box_in_another_form_is_named (test_checklist_ticks.FaultTests.test_a_plan_box_in_another_form_is_named)
ERROR: test_a_repeated_task_id_in_one_plan_is_named (test_checklist_ticks.FaultTests.test_a_repeated_task_id_in_one_plan_is_named)
ERROR: test_well_formed_documents_have_no_fault (test_checklist_ticks.FaultTests.test_well_formed_documents_have_no_fault)
FAIL: test_a_description_that_continues_in_nested_bullets_is_read_whole (test_checklist_ticks.NamingTests.test_a_description_that_continues_in_nested_bullets_is_read_whole)
FAIL: test_a_link_in_another_field_is_not_a_dispatch (test_checklist_ticks.NamingTests.test_a_link_in_another_field_is_not_a_dispatch)
FAIL: test_a_repeated_plan_row_keeps_the_first_tick (test_checklist_ticks.ParseTests.test_a_repeated_plan_row_keeps_the_first_tick)
FAIL: test_a_repeated_plan_row_fails_both_modes_and_nothing_is_written (test_checklist_ticks.ScriptTests.test_a_repeated_plan_row_fails_both_modes_and_nothing_is_written)
FAIL: test_an_unknown_argument_is_refused_before_anything_is_read_or_written (test_checklist_ticks.ScriptTests.test_an_unknown_argument_is_refused_before_anything_is_read_or_written)
FAIL: test_an_unreadable_checklist_line_fails_both_modes_and_nothing_is_written (test_checklist_ticks.ScriptTests.test_an_unreadable_checklist_line_fails_both_modes_and_nothing_is_written)
Ran 36 tests in 0.006s
FAILED (failures=6, errors=4)
```

Coverage. The repository has no coverage tool or threshold for the Python checkers under `scripts/docs/`, so this is the line count of the standard library's `trace` module over the two test files. It counts only lines run inside the test process. The tests of `check_derived_parts.py` that use a throwaway git repository run the script as a separate process, so its git and file functions show as not run here although those tests run them; the two new modules are tested in process.

```
$ cd scripts/docs && python3 -m trace --count --summary --missing -C "$TMPDIR/checklist-rule-trace" --ignore-dir=/usr --module unittest test_checklist_ticks test_derived_parts
lines   cov%   module   (path)
  115    55%   check_derived_parts   (scripts/docs/check_derived_parts.py)
  128   100%   checklist_ticks   (scripts/docs/checklist_ticks.py)
  103    98%   derived_parts   (scripts/docs/derived_parts.py)
   68    94%   sync_checklist_ticks   (scripts/docs/sync_checklist_ticks.py)
```

The lines of `sync_checklist_ticks.py` not run in process are its two one-line file functions, which the tests replace, and the `__main__` guard. The git repository tests run all three through the real script.

The new script on this branch, which leaves the checklist as `origin/main` has it:

```
$ python3 scripts/docs/sync_checklist_ticks.py --check; echo "exit $?"
The checklist's ticks match the plans.
exit 0
```

The gate on this branch after ticking one checklist box by hand, then the restore (the working tree was put back and compared byte for byte with the copy taken before):

```
$ python3 scripts/docs/check_derived_parts.py; echo "exit $?"
Branch 'build/checklist-on-regeneration-branch-only' changes parts that are derived from the task rows of the plans:
  - the checklist resources/implementation-plan-checklist.md (the whole file: a task branch ticks the plans only)
A task branch ticks and edits its own rows in the plans only. Put the derived parts back with: python3 scripts/docs/check_derived_parts.py --restore
They are brought up to date on a regeneration branch (docs/progress-<date>) with: python3 scripts/docs/sync_checklist_ticks.py
and then: python3 scripts/docs/update_mvp_progress.py
exit 1
$ python3 scripts/docs/check_derived_parts.py --restore; echo "exit $?"
Restored the derived parts of resources/implementation-plan-checklist.md
exit 0
$ python3 scripts/docs/check_derived_parts.py; echo "exit $?"
exit 0
```

The regeneration steps, rehearsed on a throwaway copy of the plans, the checklist and the scripts under `TMPDIR`, on a branch named `docs/progress-dry-run` there. The copy was deleted afterwards and nothing from it is in this pull request:

```
$ # a merged task branch ticked API-F2.36 in its module plan only
$ python3 scripts/docs/check_derived_parts.py
The checklist's ticks differ from the plans:
  - line 182: API-F2.36 is open in the checklist and ticked in apps/filesquid/crates/api/resources/plan.md
On a regeneration branch (docs/progress-<date>), copy the plans' ticks with: python3 scripts/docs/sync_checklist_ticks.py
exit 1
$ python3 scripts/docs/sync_checklist_ticks.py
Copied these ticks from the plans into the checklist:
  - line 182: API-F2.36 is open in the checklist and ticked in apps/filesquid/crates/api/resources/plan.md
exit 0
$ git diff --stat
 apps/filesquid/crates/api/resources/plan.md | 2 +-
 resources/implementation-plan-checklist.md  | 2 +-
 2 files changed, 2 insertions(+), 2 deletions(-)
$ python3 scripts/docs/update_mvp_progress.py --offline
Wrote resources/implementation-plan-checklist.md
Wrote resources/assets/mvp-progress.svg
exit 0
$ python3 scripts/docs/check_derived_parts.py
The checklist's ticks match the plans.
exit 0
$ # a task branch added a row to a module plan and no checklist line exists yet
$ python3 scripts/docs/sync_checklist_ticks.py
These have no counterpart, and no position is guessed for them:
  - apps/filesquid/crates/api/resources/plan.md: API-F2.99 has no checklist line
Add, move or remove the checklist line by hand on the regeneration branch, then run: python3 scripts/docs/sync_checklist_ticks.py
exit 1
```

The docs gate:

```
$ bash scripts/verify_docs.sh 2>&1 | grep -E '^(✅|❌|🚨)'
✅ ADR structure (ISO 42010) passed.
✅ PRD allocation passed.
✅ Plan traceability passed.
✅ Relative links and anchors passed.
✅ FileSquid and ImageSquid document boundary passed.
✅ MVP queue, derived parts, checklist ticks and merge driver tests passed.
✅ Derived progress parts passed.
✅ Task cleanup passed.
✅ Documentation validation passed.
```

The head-commit run of the full hook (`FULL=1 bash scripts/pre-commit.sh`) and its `Test scope:` line are in the pull request description, against the exact head SHA.
