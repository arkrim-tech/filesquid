#!/usr/bin/env python3
"""Tests for copying the plans' ticks into the checklist.

Purpose:
    `checklist_ticks.py` holds the pure functions: read the boxes of the
    checklist and the task rows of the plans, set each checklist box to its
    plan row's tick, and report the rows and lines that have no counterpart.
    `sync_checklist_ticks.py` reads the files, writes the checklist and prints
    the reports. The unit tests use small synthetic documents. The script tests
    replace the script's two file functions, so nothing is read from or
    written to the repository.

Run with `python3 -m unittest discover -s scripts/docs -p 'test_*.py'` from the
repository root; `scripts/verify_docs.sh` runs them as part of the docs gate.
"""
import contextlib
import io
import pathlib
import sys
import unittest
from unittest import mock

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import checklist_ticks as ticks  # noqa: E402
import sync_checklist_ticks as sync  # noqa: E402

GLOBAL_PLAN = "resources/implementation-plan.md"
CORE_PLAN = "apps/filesquid/crates/core/resources/plan.md"

PLAN = """# Implementation Plan

## Phase F0: Foundation

- [x] **Task 0.1: Alpha** <a name="task-0.1"></a>
  - **Description:** Execute [CO-0.1](../apps/filesquid/crates/core/resources/plan.md) and [CO-0.2](../apps/filesquid/crates/core/resources/plan.md).
- [ ] **Task 0.2: Beta** <a name="task-0.2"></a>
  - **Description:** Execute [CO-0.3](../apps/filesquid/crates/core/resources/plan.md).
- [ ] **Task 0.3: Old** <a name="task-0.3"></a>
  - **Status:** **Superseded** by Task 0.2.
"""

MODULE_PLAN = """# Core plan

- [x] **Task CO-0.1: Row 1**
  - **Dependencies:** None
- [x] **Task CO-0.2: Row 2**
  - **Dependencies:** CO-0.1
- [ ] **Task CO-0.3: Row 3**
  - **Dependencies:** CO-0.2
- [ ] **Task CO-9.9: Dropped row**
  - **Status:** **Superseded** — see CO-0.3.
"""

CHECKLIST = """# Checklist

Hand-written words with a box in prose: - [ ] not a row.

## MVP

The MVP (0 of 2 done).

1. [ ] [Task 0.1](./implementation-plan.md#task-0.1) Alpha
    - [ ] [CO-0.1](../apps/filesquid/crates/core/resources/plan.md#phase-f0) Row 1
    - [x] [CO-0.2](../apps/filesquid/crates/core/resources/plan.md#phase-f0) Row 2
2. [x] [Task 0.2](./implementation-plan.md#task-0.2) Beta
    - [x] [CO-0.3](../apps/filesquid/crates/core/resources/plan.md#phase-f0) Row 3
"""

IN_STEP = """# Checklist

## MVP

1. [x] [Task 0.1](./implementation-plan.md#task-0.1) Alpha
    - [x] [CO-0.1](../apps/filesquid/crates/core/resources/plan.md#phase-f0) Row 1
    - [x] [CO-0.2](../apps/filesquid/crates/core/resources/plan.md#phase-f0) Row 2
2. [ ] [Task 0.2](./implementation-plan.md#task-0.2) Beta
    - [ ] [CO-0.3](../apps/filesquid/crates/core/resources/plan.md#phase-f0) Row 3
"""


def plans(plan: str = PLAN, module: str = MODULE_PLAN) -> dict:
    """Return the parsed plans of the synthetic repository, keyed by path."""
    return {GLOBAL_PLAN: ticks.parse_plan_ticks(plan), CORE_PLAN: ticks.parse_plan_ticks(module)}


class ParseTests(unittest.TestCase):
    """The checklist's boxes and the plans' rows are read with their ticks."""

    def test_plan_rows_carry_their_tick_and_whether_they_are_superseded(self):
        rows = ticks.parse_plan_ticks(MODULE_PLAN)
        self.assertEqual(list(rows), ["CO-0.1", "CO-0.2", "CO-0.3", "CO-9.9"])
        self.assertEqual([(row.done, row.superseded) for row in rows.values()], [(True, False), (True, False), (False, False), (False, True)])

    def test_checklist_boxes_name_their_task_and_source_plan(self):
        boxes = ticks.parse_boxes(CHECKLIST)
        self.assertEqual([(box.task_id, box.done, box.plan) for box in boxes], [
            ("0.1", False, GLOBAL_PLAN), ("CO-0.1", False, CORE_PLAN), ("CO-0.2", True, CORE_PLAN),
            ("0.2", True, GLOBAL_PLAN), ("CO-0.3", True, CORE_PLAN),
        ])

    def test_a_box_in_prose_is_not_a_checklist_line(self):
        self.assertIn("- [ ] not a row.", CHECKLIST.split("\n")[2])
        self.assertNotIn(3, [box.line for box in ticks.parse_boxes(CHECKLIST)])

    def test_a_repeated_plan_row_keeps_the_first_tick(self):
        repeated = MODULE_PLAN + "- [ ] **Task CO-0.1: Row 1 again**\n"
        self.assertTrue(ticks.parse_plan_ticks(repeated)["CO-0.1"].done)

    def test_the_source_plan_is_the_link_target_seen_from_the_checklist(self):
        self.assertEqual(ticks.plan_path("./implementation-plan.md"), GLOBAL_PLAN)
        self.assertEqual(ticks.plan_path("../apps/filesquid/ui/resources/plan.md"), "apps/filesquid/ui/resources/plan.md")


class SyncTests(unittest.TestCase):
    """A checklist box is ticked exactly when its plan row is ticked."""

    def test_every_box_takes_the_tick_of_its_plan_row(self):
        wanted = CHECKLIST.replace("1. [ ] [Task 0.1]", "1. [x] [Task 0.1]").replace("- [ ] [CO-0.1]", "- [x] [CO-0.1]")
        wanted = wanted.replace("2. [x] [Task 0.2]", "2. [ ] [Task 0.2]").replace("- [x] [CO-0.3]", "- [ ] [CO-0.3]")
        self.assertEqual(ticks.sync_ticks(CHECKLIST, plans()), wanted)

    def test_only_the_tick_marks_change(self):
        synced = ticks.sync_ticks(CHECKLIST, plans())
        self.assertEqual(synced.replace("[x]", "[ ]"), CHECKLIST.replace("[x]", "[ ]"))

    def test_a_checklist_in_step_is_returned_unchanged(self):
        self.assertEqual(ticks.sync_ticks(IN_STEP, plans()), IN_STEP)

    def test_a_line_with_no_plan_row_keeps_its_tick(self):
        extra = IN_STEP + "    - [x] [CO-0.7](../apps/filesquid/crates/core/resources/plan.md) Gone\n"
        self.assertEqual(ticks.sync_ticks(extra, plans()), extra)

    def test_a_line_whose_plan_was_not_read_keeps_its_tick(self):
        extra = IN_STEP + "    - [x] [IS-1.1](../apps/imagesquid/resources/plan.md) View\n"
        self.assertEqual(ticks.sync_ticks(extra, plans()), extra)


class DifferenceTests(unittest.TestCase):
    """Each box that disagrees with its plan row is named with both states."""

    def test_no_difference_when_in_step(self):
        self.assertEqual(ticks.tick_differences(IN_STEP, plans()), [])

    def test_each_difference_names_the_line_the_task_and_the_plan(self):
        found = ticks.tick_differences(CHECKLIST, plans())
        self.assertEqual(len(found), 4)
        self.assertIn(f"line 9: Task 0.1 is open in the checklist and ticked in {GLOBAL_PLAN}", found)
        self.assertIn(f"line 10: CO-0.1 is open in the checklist and ticked in {CORE_PLAN}", found)
        self.assertIn(f"line 12: Task 0.2 is ticked in the checklist and open in {GLOBAL_PLAN}", found)
        self.assertIn(f"line 13: CO-0.3 is ticked in the checklist and open in {CORE_PLAN}", found)


class UnmatchedTests(unittest.TestCase):
    """Rows and lines with no counterpart are reported, and no position is guessed."""

    def test_nothing_is_reported_when_every_row_has_a_line(self):
        self.assertEqual(ticks.lines_without_plan_row(IN_STEP, plans()), [])
        self.assertEqual(ticks.plan_rows_without_line(IN_STEP, plans(), ticks.naming_tasks(PLAN)), [])

    def test_a_checklist_line_with_no_plan_row_is_reported(self):
        extra = IN_STEP + "    - [ ] [CO-0.7](../apps/filesquid/crates/core/resources/plan.md) Gone\n"
        self.assertEqual(ticks.lines_without_plan_row(extra, plans()), [f"line 10: CO-0.7 has no task row in {CORE_PLAN}"])

    def test_a_checklist_line_that_links_a_plan_that_was_not_read_is_reported(self):
        extra = IN_STEP + "    - [ ] [IS-1.1](../apps/imagesquid/resources/plan.md) View\n"
        self.assertEqual(ticks.lines_without_plan_row(extra, plans()), ["line 10: IS-1.1 links apps/imagesquid/resources/plan.md, which is not one of the plans read"])

    def test_a_module_row_with_no_line_is_reported_with_the_listed_task_that_names_it(self):
        short = IN_STEP.replace("    - [x] [CO-0.2](../apps/filesquid/crates/core/resources/plan.md#phase-f0) Row 2\n", "")
        self.assertEqual(ticks.plan_rows_without_line(short, plans(), ticks.naming_tasks(PLAN)), [f"{CORE_PLAN}: CO-0.2 has no checklist line (named by Task 0.1, which is listed)"])

    def test_a_global_row_with_no_line_is_reported(self):
        short = IN_STEP.split("2. [ ]")[0]
        found = ticks.plan_rows_without_line(short, plans(), ticks.naming_tasks(PLAN))
        self.assertEqual(found, [f"{GLOBAL_PLAN}: Task 0.2 has no checklist line", f"{CORE_PLAN}: CO-0.3 has no checklist line"])

    def test_a_superseded_row_needs_no_line_until_it_is_no_longer_superseded(self):
        revived = MODULE_PLAN.replace("  - **Status:** **Superseded** — see CO-0.3.\n", "")
        found = ticks.plan_rows_without_line(IN_STEP, plans(module=revived), {})
        self.assertEqual(found, [f"{CORE_PLAN}: CO-9.9 has no checklist line"])

    def test_a_line_under_another_plan_does_not_count_for_a_row(self):
        moved = IN_STEP.replace("[CO-0.3](../apps/filesquid/crates/core/resources/plan.md#phase-f0)", "[CO-0.3](./implementation-plan.md)")
        self.assertIn(f"{CORE_PLAN}: CO-0.3 has no checklist line (named by Task 0.2, which is listed)", ticks.plan_rows_without_line(moved, plans(), ticks.naming_tasks(PLAN)))

    def test_naming_tasks_maps_each_linked_module_row_to_its_global_tasks(self):
        self.assertEqual(ticks.naming_tasks(PLAN), {"CO-0.1": ["0.1"], "CO-0.2": ["0.1"], "CO-0.3": ["0.2"]})


class FaultTests(unittest.TestCase):
    """A line that looks like a task box and cannot be read is named, never skipped."""

    def test_well_formed_documents_have_no_fault(self):
        self.assertEqual(ticks.unread_checklist_lines(CHECKLIST), [])
        self.assertEqual(ticks.plan_faults(CORE_PLAN, MODULE_PLAN), [])
        self.assertEqual(ticks.plan_faults(GLOBAL_PLAN, PLAN), [])

    def test_a_checklist_box_in_another_bullet_style_is_named(self):
        for line in ("    * [x] [CO-0.3](../apps/filesquid/crates/core/resources/plan.md) Row 3", "2) [ ] [Task 0.2](./implementation-plan.md) Beta",
                     "    - [X] [CO-0.3](../apps/filesquid/crates/core/resources/plan.md) Row 3", "    - [ ] CO-0.3 Row 3 without a link"):
            found = ticks.unread_checklist_lines(IN_STEP + line + "\n")
            self.assertEqual(len(found), 1, line)
            self.assertTrue(found[0].startswith("line 10: a checkbox line that is not in the checklist's form"), found)

    def test_a_plan_box_in_another_form_is_named(self):
        for line in ("* [x] **Task CO-0.4: Row 4**", "- [X] **Task CO-0.4: Row 4**", "- [ ] Task CO-0.4: Row 4", "  - [ ] **Task CO-0.4: Row 4**"):
            found = ticks.plan_faults(CORE_PLAN, MODULE_PLAN + line + "\n")
            self.assertEqual(found, [f"{CORE_PLAN} line 11: a checkbox line that is not a task row of the form '- [ ] **Task ID: title**'"], line)

    def test_a_task_row_with_a_blank_id_is_named_and_not_read(self):
        blank = MODULE_PLAN + "- [x] **Task  : No ID**\n"
        self.assertEqual(ticks.plan_faults(CORE_PLAN, blank), [f"{CORE_PLAN} line 11: a checkbox line that is not a task row of the form '- [ ] **Task ID: title**'"])
        self.assertEqual(list(ticks.parse_plan_ticks(blank)), ["CO-0.1", "CO-0.2", "CO-0.3", "CO-9.9"])

    def test_a_repeated_task_id_in_one_plan_is_named(self):
        repeated = MODULE_PLAN + "- [ ] **Task CO-0.1: Row 1 again**\n"
        self.assertEqual(ticks.plan_faults(CORE_PLAN, repeated), [f"{CORE_PLAN} line 11: CO-0.1 already has a task row on line 3"])


class NamingTests(unittest.TestCase):
    """Only a global task's Description is its dispatch list."""

    def test_a_link_in_another_field_is_not_a_dispatch(self):
        plan = PLAN.replace("  - **Status:** **Superseded** by Task 0.2.", "  - **Status:** **Superseded** by Task 0.2, see [CO-0.3](../apps/filesquid/crates/core/resources/plan.md).")
        plan += "  - **Dependencies:** [CO-0.1](../apps/filesquid/crates/core/resources/plan.md)\n"
        self.assertEqual(ticks.naming_tasks(plan), {"CO-0.1": ["0.1"], "CO-0.2": ["0.1"], "CO-0.3": ["0.2"]})

    def test_a_description_that_continues_in_nested_bullets_is_read_whole(self):
        plan = PLAN + "- [ ] **Task 0.4: Gamma**\n  - **Description:** Execute:\n    - [CO-0.4](../apps/filesquid/crates/core/resources/plan.md)\n  - **Dependencies:** [CO-0.1](../apps/filesquid/crates/core/resources/plan.md)\n"
        self.assertEqual(ticks.naming_tasks(plan)["CO-0.4"], ["0.4"])
        self.assertEqual(ticks.naming_tasks(plan)["CO-0.1"], ["0.1"])


class ScriptTests(unittest.TestCase):
    """`sync_checklist_ticks.py` writes the ticks, or with `--check` only reports."""

    def run_main(self, checklist: str, *argv: str, plan: str = PLAN, module: str = MODULE_PLAN):
        """Run `sync.main` on synthetic files; return (exit code, printed text, texts written)."""
        files = {sync.CHECKLIST: checklist, GLOBAL_PLAN: plan, CORE_PLAN: module}
        written = []
        printed = io.StringIO()
        with mock.patch.object(sync, "PLANS", (GLOBAL_PLAN, CORE_PLAN)), \
                mock.patch.object(sync, "read_file", files.__getitem__), \
                mock.patch.object(sync, "write_file", lambda path, text: written.append((path, text))), \
                contextlib.redirect_stdout(printed):
            code = sync.main(list(argv))
        return code, printed.getvalue(), written

    def test_write_mode_copies_the_ticks_and_names_each_changed_box(self):
        code, printed, written = self.run_main(CHECKLIST)
        self.assertEqual(code, 0, printed)
        self.assertEqual([path for path, _text in written], [sync.CHECKLIST])
        self.assertEqual(ticks.tick_differences(written[0][1], plans()), [])
        self.assertIn("line 10: CO-0.1 is open in the checklist and ticked in", printed)

    def test_write_mode_writes_nothing_when_in_step(self):
        self.assertEqual(self.run_main(IN_STEP), (0, "The checklist's ticks match the plans.\n", []))

    def test_check_mode_fails_on_a_difference_names_the_fix_and_writes_nothing(self):
        code, printed, written = self.run_main(CHECKLIST, "--check")
        self.assertEqual((code, written), (1, []))
        self.assertIn("line 13: CO-0.3 is ticked in the checklist and open in", printed)
        self.assertIn("python3 scripts/docs/sync_checklist_ticks.py", printed)

    def test_check_mode_passes_when_in_step(self):
        self.assertEqual(self.run_main(IN_STEP, "--check")[0], 0)

    def test_a_row_with_no_line_fails_both_modes_and_is_left_for_a_person_to_place(self):
        module = MODULE_PLAN + "- [ ] **Task CO-0.4: Row 4**\n"
        for argv in ((), ("--check",)):
            code, printed, written = self.run_main(IN_STEP, *argv, module=module)
            self.assertEqual((code, written), (1, []), argv)
            self.assertIn(f"{CORE_PLAN}: CO-0.4 has no checklist line", printed)
            self.assertIn("by hand", printed)

    def test_a_line_with_no_row_fails_both_modes(self):
        extra = IN_STEP + "    - [ ] [CO-0.7](../apps/filesquid/crates/core/resources/plan.md) Gone\n"
        for argv in ((), ("--check",)):
            code, printed, _written = self.run_main(extra, *argv)
            self.assertEqual(code, 1, argv)
            self.assertIn("CO-0.7 has no task row", printed)

    def test_write_mode_still_copies_the_ticks_when_a_row_has_no_line(self):
        module = MODULE_PLAN + "- [ ] **Task CO-0.4: Row 4**\n"
        code, _printed, written = self.run_main(CHECKLIST, module=module)
        self.assertEqual(code, 1)
        self.assertEqual(ticks.tick_differences(written[0][1], plans(module=module)), [])


    def test_an_unknown_argument_is_refused_before_anything_is_read_or_written(self):
        for argv in (("--chek",), ("--check", "extra")):
            code, printed, written = self.run_main(CHECKLIST, *argv)
            self.assertEqual((code, written), (2, []), argv)
            self.assertIn("Usage: python3 scripts/docs/sync_checklist_ticks.py [--check]", printed)

    def test_an_unreadable_checklist_line_fails_both_modes_and_nothing_is_written(self):
        odd = CHECKLIST + "    * [x] [CO-0.2](../apps/filesquid/crates/core/resources/plan.md#phase-f0) Row 2\n"
        for argv in ((), ("--check",)):
            code, printed, written = self.run_main(odd, *argv)
            self.assertEqual((code, written), (1, []), argv)
            self.assertIn("line 14: a checkbox line that is not in the checklist's form", printed)

    def test_a_repeated_plan_row_fails_both_modes_and_nothing_is_written(self):
        repeated = MODULE_PLAN + "- [ ] **Task CO-0.1: Row 1 again**\n"
        for argv in ((), ("--check",)):
            code, printed, written = self.run_main(CHECKLIST, *argv, module=repeated)
            self.assertEqual((code, written), (1, []), argv)
            self.assertIn("CO-0.1 already has a task row on line 3", printed)
            self.assertIn("cannot be read", printed)


if __name__ == "__main__":
    unittest.main()
