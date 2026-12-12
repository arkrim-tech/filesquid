#!/usr/bin/env python3
"""Tests for the derived-parts check, `derived_parts.py` and `check_derived_parts.py`.

Purpose:
    The unit tests exercise the pure functions of `derived_parts.py` on small
    synthetic documents. The integration tests build a throwaway git
    repository under the system temporary directory (`TMPDIR` is honoured),
    with a synthetic plan, checklist and the scripts copied in, and run
    `check_derived_parts.py` on a feature branch and on a regeneration branch.
    Since 2026-12-12 the whole checklist is a derived part: a feature branch
    ticks its box in the plans only, and a regeneration branch copies the ticks
    into the checklist with `sync_checklist_ticks.py`.
    The repository is deleted on every exit path (`addCleanup`), and git runs
    with the global and system configuration ignored.

Run with `python3 -m unittest discover -s scripts/docs -p 'test_*.py'` from the
repository root; `scripts/verify_docs.sh` runs them as part of the docs gate.
"""
import contextlib
import io
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import check_derived_parts as check  # noqa: E402
import derived_parts as parts  # noqa: E402

RUN_TIMEOUT_SECONDS = 60
SCRIPTS = ("update_mvp_progress.py", "mvp_queue.py", "derived_parts.py", "check_derived_parts.py", "checklist_ticks.py", "sync_checklist_ticks.py")
MODULE_PLAN_PATH = "apps/filesquid/crates/core/resources/plan.md"
CHECKLIST = "resources/implementation-plan-checklist.md"
PLAN_PATH = "resources/implementation-plan.md"
SVG = "resources/assets/mvp-progress.svg"

PLAN = """# Implementation Plan

## Phase F0: Foundation

- [ ] **Task 0.1: Alpha** <a name="task-0.1"></a>
  - **Status:** Open.
  - **Estimated Time:** 10 hours
- [ ] **Task 0.2: Beta** <a name="task-0.2"></a>
  - **Status:** Open.
  - **Estimated Time:** 30 hours (20, plus 10 later)
- [ ] **Task 0.3: Old** <a name="task-0.3"></a>
  - **Status:** **Superseded** by Task 0.2.
  - **Estimated Time:** 99 hours

## Phase N1: Network

- [ ] **Task N-1.1: Node** <a name="task-n-1.1"></a>
  - **Status:** Open.
  - **Estimated Time:** not estimated

## Summary Timeline

| Phase | Hours |
|---|---|
| Phase F0: Foundation | 40 |
| Phase N1: Network | not estimated |

- **Total Estimated Time:** about 40 developer hours.
- **Critical Path:** alpha then beta.
"""

MODULE_PLAN = "# Core plan\n\n" + "".join(
    f"- [ ] **Task CO-0.{n}: Row {n}**\n  - **Dependencies:** {'None' if n == 1 else f'CO-0.{n - 1}'}\n" for n in range(1, 4)
)

CHECKLIST_TEXT = """# Checklist

<!-- mvp-progress:start -->
<!-- generated-at: 2026-01-01T00:00:00Z -->
<!-- in-progress-prs: none -->
<!-- mvp-progress:end -->

Tick boxes below.

## MVP

The MVP (0 of 2 done). Hand-written words.

1. [ ] [Task 0.1](./implementation-plan.md#task-0.1) Alpha
    - [ ] [CO-0.1](../apps/filesquid/crates/core/resources/plan.md) Row 1
    - [ ] [CO-0.2](../apps/filesquid/crates/core/resources/plan.md) Row 2
2. [ ] [Task 0.2](./implementation-plan.md#task-0.2) Beta
    - [ ] [CO-0.3](../apps/filesquid/crates/core/resources/plan.md) Row 3

## Later

Later work (0 of 1 done).

3. [ ] [Task N-1.1](./implementation-plan.md#task-n-1.1) Node
"""


class PhaseHoursTests(unittest.TestCase):
    """The phase hours table is the sum of each phase's task estimates."""

    def test_sums_estimates_per_phase_and_leaves_out_superseded_tasks(self):
        self.assertEqual(parts.phase_hours(PLAN), {"Phase F0": 40, "Phase N1": None})

    def test_table_is_unchanged_when_it_already_matches(self):
        self.assertEqual(parts.render_phase_table(PLAN), PLAN)

    def test_table_cell_follows_a_changed_estimate(self):
        changed = PLAN.replace("**Estimated Time:** 10 hours", "**Estimated Time:** 14 hours")
        self.assertIn("| Phase F0: Foundation | 44 |", parts.render_phase_table(changed))

    def test_a_phase_with_no_numeric_estimate_keeps_its_cell(self):
        changed = PLAN.replace("**Estimated Time:** 10 hours", "**Estimated Time:** 14 hours")
        self.assertIn("| Phase N1: Network | not estimated |", parts.render_phase_table(changed))

    def test_a_superseded_status_after_the_estimate_still_leaves_the_task_out(self):
        reordered = PLAN.replace(
            "  - **Status:** **Superseded** by Task 0.2.\n  - **Estimated Time:** 99 hours",
            "  - **Estimated Time:** 99 hours\n  - **Status:** **Superseded** by Task 0.2.",
        )
        self.assertEqual(parts.phase_hours(reordered), {"Phase F0": 40, "Phase N1": None})

    def test_a_plan_without_the_table_is_returned_unchanged(self):
        self.assertEqual(parts.render_phase_table("# Plan\n\nNo table.\n"), "# Plan\n\nNo table.\n")


class ChangedPartsTests(unittest.TestCase):
    """A branch may change the rows of the plans, and nothing that is derived from them."""

    def test_an_unchanged_checklist_changes_no_derived_part(self):
        self.assertEqual(parts.changed_checklist_parts(CHECKLIST_TEXT, CHECKLIST_TEXT), [])

    def test_ticking_a_checklist_box_is_reported_as_the_whole_file(self):
        ticked = CHECKLIST_TEXT.replace("- [ ] [CO-0.1]", "- [x] [CO-0.1]")
        self.assertEqual(parts.changed_checklist_parts(CHECKLIST_TEXT, ticked), [parts.CHECKLIST_NAME])

    def test_adding_a_checklist_line_is_reported_as_the_whole_file(self):
        added = CHECKLIST_TEXT.replace("Row 3\n", "Row 3\n    - [ ] [CO-0.4](../x.md) Row 4\n")
        self.assertEqual(parts.changed_checklist_parts(CHECKLIST_TEXT, added), [parts.CHECKLIST_NAME])

    def test_editing_the_hand_written_words_of_the_checklist_is_reported(self):
        edited = CHECKLIST_TEXT.replace("Tick boxes below.", "Tick boxes here.")
        self.assertEqual(parts.changed_checklist_parts(CHECKLIST_TEXT, edited), [parts.CHECKLIST_NAME])

    def test_an_edited_progress_block_is_still_named(self):
        edited = CHECKLIST_TEXT.replace("in-progress-prs: none", "in-progress-prs: 0.1=7")
        self.assertEqual(parts.changed_checklist_parts(CHECKLIST_TEXT, edited), [parts.CHECKLIST_NAME, parts.BLOCK_NAME])

    def test_an_edited_mvp_count_is_still_named(self):
        edited = CHECKLIST_TEXT.replace("(0 of 2 done)", "(1 of 2 done)")
        self.assertEqual(parts.changed_checklist_parts(CHECKLIST_TEXT, edited), [parts.CHECKLIST_NAME, parts.COUNT_NAME])

    def test_a_count_outside_the_mvp_section_is_reported_as_the_whole_file(self):
        edited = CHECKLIST_TEXT.replace("(0 of 1 done)", "(0 of 2 done)")
        self.assertEqual(parts.changed_checklist_parts(CHECKLIST_TEXT, edited), [parts.CHECKLIST_NAME])

    def test_a_changed_estimate_changes_no_derived_part_of_the_plan(self):
        changed = PLAN.replace("**Estimated Time:** 10 hours", "**Estimated Time:** 14 hours")
        self.assertEqual(parts.changed_plan_parts(PLAN, changed), [])

    def test_an_edited_phase_table_is_reported(self):
        edited = PLAN.replace("| Phase F0: Foundation | 40 |", "| Phase F0: Foundation | 44 |")
        self.assertEqual(parts.changed_plan_parts(PLAN, edited), [parts.TABLE_NAME])

    def test_an_edited_total_is_reported(self):
        edited = PLAN.replace("about 40 developer hours", "about 44 developer hours")
        self.assertEqual(parts.changed_plan_parts(PLAN, edited), [parts.TOTAL_NAME])


class RestoreTests(unittest.TestCase):
    """Restoring puts the base's derived parts back and keeps the rows of the plans."""

    def test_restore_checklist_takes_the_whole_base_file(self):
        work = CHECKLIST_TEXT.replace("- [ ] [CO-0.1]", "- [x] [CO-0.1]").replace("Tick boxes below.", "Tick boxes here.")
        work = work.replace("in-progress-prs: none", "in-progress-prs: 0.1=7").replace("(0 of 2 done)", "(1 of 2 done)")
        self.assertEqual(parts.restore_checklist(work, CHECKLIST_TEXT), CHECKLIST_TEXT)

    def test_restore_plan_keeps_estimates_and_takes_the_base_table_and_total(self):
        work = PLAN.replace("**Estimated Time:** 10 hours", "**Estimated Time:** 14 hours")
        work = work.replace("| Phase F0: Foundation | 40 |", "| Phase F0: Foundation | 44 |")
        work = work.replace("about 40 developer hours", "about 44 developer hours")
        restored = parts.restore_plan(work, PLAN)
        self.assertEqual(parts.changed_plan_parts(PLAN, restored), [])
        self.assertIn("**Estimated Time:** 14 hours", restored)


class BranchModeTests(unittest.TestCase):
    """Only a regeneration branch may redraw the derived parts."""

    def test_regeneration_branch_names(self):
        self.assertTrue(check.is_regeneration_branch("docs/progress-2026-12-12"))
        self.assertTrue(check.is_regeneration_branch("docs/progress-after-201"))

    def test_other_branch_names(self):
        for name in ("feat/api-f2.36-aggregates", "docs/progress", "docs/release-notes", "main", "HEAD", "fix/progress-bar"):
            self.assertFalse(check.is_regeneration_branch(name), name)


class GitFailureTests(unittest.TestCase):
    """When git cannot read the base commit, the check and the restore stop and write nothing."""

    def fake_git(self, failing: str):
        """Return a `run_git` stand-in whose `failing` subcommand fails and whose others answer."""
        answers = {"rev-parse": "feat/co-0.1-row\n", "merge-base": "abc123\n", "ls-tree": "listed\n", "show": "text\n"}

        def run_git(*args: str):
            if args[0] == failing:
                return None, f"git {args[0]} exited 128: simulated failure"
            return answers[args[0]], None

        return run_git

    def run_main(self, failing: str, *argv: str):
        """Run `check.main` with git faked; return (exit code, printed text, paths written)."""
        written = []
        printed = io.StringIO()
        with mock.patch.object(check, "run_git", self.fake_git(failing)), \
                mock.patch.object(check, "write_work_file", lambda path, text: written.append(path)), \
                contextlib.redirect_stdout(printed):
            code = check.main(list(argv))
        return code, printed.getvalue(), written

    def test_check_fails_when_the_base_tree_cannot_be_listed(self):
        code, printed, _written = self.run_main("ls-tree")
        self.assertEqual(code, 1)
        self.assertIn("cannot read the base commit abc123", printed)

    def test_check_fails_when_a_base_file_cannot_be_shown(self):
        code, printed, _written = self.run_main("show")
        self.assertEqual(code, 1)
        self.assertIn("simulated failure", printed)

    def test_restore_fails_and_writes_nothing_when_the_base_tree_cannot_be_listed(self):
        code, _printed, written = self.run_main("ls-tree", "--restore")
        self.assertEqual((code, written), (1, []))

    def test_restore_fails_and_writes_nothing_when_a_base_file_cannot_be_shown(self):
        code, _printed, written = self.run_main("show", "--restore")
        self.assertEqual((code, written), (1, []))

    def test_check_fails_when_the_branch_cannot_be_named(self):
        code, printed, _written = self.run_main("rev-parse")
        self.assertEqual(code, 1)
        self.assertIn("simulated failure", printed)


class CheckScriptTests(unittest.TestCase):
    """`check_derived_parts.py` against a real git repository."""

    def setUp(self):
        self.repo = pathlib.Path(tempfile.mkdtemp(prefix="derived-parts-"))
        self.addCleanup(shutil.rmtree, self.repo, True)
        self.env = {key: value for key, value in os.environ.items() if not key.startswith("GIT_")}
        self.env.update(GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1")
        self.write(PLAN_PATH, PLAN)
        self.write(CHECKLIST, CHECKLIST_TEXT)
        self.write("apps/filesquid/crates/core/resources/plan.md", MODULE_PLAN)
        self.write("apps/filesquid/ui/resources/plan.md", "# UI plan\n")
        for name in SCRIPTS:
            self.write(f"scripts/docs/{name}", (HERE / name).read_text(encoding="utf-8"))
        self.git("init", "-q", "-b", "main")
        self.git("config", "user.email", "test@example.invalid")
        self.git("config", "user.name", "Test")
        (self.repo / "resources" / "assets").mkdir(parents=True, exist_ok=True)
        self.regenerate()
        self.git("add", "-A")
        self.git("commit", "-q", "-m", "base")
        self.git("update-ref", "refs/remotes/origin/main", "HEAD")

    def write(self, relative: str, text: str):
        """Write one file of the throwaway repository."""
        path = self.repo / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def read(self, relative: str) -> str:
        """Read one file of the throwaway repository."""
        return (self.repo / relative).read_text(encoding="utf-8")

    def run_bounded(self, command: list):
        """Run one command in the repository with a timeout."""
        return subprocess.run(command, cwd=self.repo, env=self.env, capture_output=True, text=True, timeout=RUN_TIMEOUT_SECONDS, check=False)

    def git(self, *args: str) -> str:
        """Run git in the repository and return its output; fail the test on an error."""
        done = self.run_bounded(["git", *args])
        self.assertEqual(done.returncode, 0, done.stderr)
        return done.stdout

    def script(self, name: str, *args: str, expect=0):
        """Run one copied script; `expect` is the required exit code, or None for any."""
        done = self.run_bounded([sys.executable, f"scripts/docs/{name}", *args])
        if expect is not None:
            self.assertEqual(done.returncode, expect, done.stdout + done.stderr)
        return done

    def regenerate(self):
        """Redraw every derived part offline, as a regeneration branch does."""
        self.script("update_mvp_progress.py", "--offline")

    def tick_checklist(self, row: str):
        """Tick one module row in the checklist, which only a regeneration branch may do."""
        self.write(CHECKLIST, self.read(CHECKLIST).replace(f"- [ ] [{row}]", f"- [x] [{row}]"))

    def tick_plan(self, row: str):
        """Tick one module row in its module plan, as a task branch does."""
        self.write(MODULE_PLAN_PATH, self.read(MODULE_PLAN_PATH).replace(f"- [ ] **Task {row}:", f"- [x] **Task {row}:"))

    def sync(self, expect=0):
        """Copy the plans' ticks into the checklist, as a regeneration branch does."""
        return self.script("sync_checklist_ticks.py", expect=expect)

    def test_feature_branch_that_ticks_its_plan_row_passes(self):
        self.git("checkout", "-q", "-b", "feat/co-0.1-row")
        self.tick_plan("CO-0.1")
        self.script("check_derived_parts.py", expect=0)

    def test_feature_branch_that_ticks_the_checklist_fails_and_names_the_fix(self):
        self.git("checkout", "-q", "-b", "feat/co-0.1-row")
        self.tick_plan("CO-0.1")
        self.tick_checklist("CO-0.1")
        done = self.script("check_derived_parts.py", expect=1)
        self.assertIn(parts.CHECKLIST_NAME, done.stdout)
        self.assertIn("python3 scripts/docs/check_derived_parts.py --restore", done.stdout)
        self.assertIn("python3 scripts/docs/sync_checklist_ticks.py", done.stdout)

    def test_feature_branch_that_adds_a_checklist_line_fails(self):
        self.git("checkout", "-q", "-b", "feat/co-0.4-row")
        self.write(CHECKLIST, self.read(CHECKLIST).replace("Row 3\n", "Row 3\n    - [ ] [CO-0.4](../apps/filesquid/crates/core/resources/plan.md) Row 4\n"))
        done = self.script("check_derived_parts.py", expect=1)
        self.assertIn(parts.CHECKLIST_NAME, done.stdout)

    def test_feature_branch_that_commits_a_checklist_tick_still_fails(self):
        self.git("checkout", "-q", "-b", "feat/co-0.1-row")
        self.tick_checklist("CO-0.1")
        self.git("commit", "-q", "-am", "tick the checklist")
        self.script("check_derived_parts.py", expect=1)

    def test_feature_branch_that_regenerates_fails_and_names_the_parts(self):
        self.git("checkout", "-q", "-b", "feat/co-0.1-row")
        self.tick_plan("CO-0.1")
        self.sync()
        self.regenerate()
        done = self.script("check_derived_parts.py", expect=1)
        self.assertIn(parts.CHECKLIST_NAME, done.stdout)
        self.assertIn(parts.BLOCK_NAME, done.stdout)
        self.assertIn(SVG, done.stdout)
        self.assertIn("--restore", done.stdout)

    def test_restore_puts_the_checklist_back_and_keeps_the_plan_tick(self):
        self.git("checkout", "-q", "-b", "feat/co-0.1-row")
        base = self.read(CHECKLIST)
        self.tick_plan("CO-0.1")
        self.sync()
        self.regenerate()
        self.git("add", "-A")
        self.git("commit", "-q", "-m", "tick and regenerate")
        done = self.script("check_derived_parts.py", "--restore", expect=0)
        self.assertIn(CHECKLIST, done.stdout)
        self.script("check_derived_parts.py", expect=0)
        self.assertEqual(self.read(CHECKLIST), base)
        self.assertIn("- [x] **Task CO-0.1:", self.read(MODULE_PLAN_PATH))

    def test_feature_branch_passes_after_merging_a_regenerated_main(self):
        self.git("checkout", "-q", "-b", "feat/co-0.3-row")
        self.tick_plan("CO-0.3")
        self.git("commit", "-q", "-am", "tick CO-0.3")
        self.git("checkout", "-q", "main")
        self.tick_plan("CO-0.1")
        self.sync()
        self.regenerate()
        self.git("commit", "-q", "-am", "tick CO-0.1 and regenerate")
        self.git("update-ref", "refs/remotes/origin/main", "HEAD")
        self.git("checkout", "-q", "feat/co-0.3-row")
        self.git("merge", "-q", "--no-edit", "main")
        self.script("check_derived_parts.py", expect=0)
        self.assertIn("- [x] [CO-0.1]", self.read(CHECKLIST))
        self.assertIn("- [ ] [CO-0.3]", self.read(CHECKLIST))
        self.assertIn("- [x] **Task CO-0.3:", self.read(MODULE_PLAN_PATH))

    def test_regeneration_branch_fails_while_the_checklist_is_behind_the_plans(self):
        self.git("checkout", "-q", "-b", "docs/progress-2026-12-12")
        self.tick_plan("CO-0.1")
        done = self.script("check_derived_parts.py", expect=1)
        self.assertIn("CO-0.1 is open in the checklist and ticked in", done.stdout)
        self.assertIn("python3 scripts/docs/sync_checklist_ticks.py", done.stdout)

    def test_regeneration_branch_fails_when_a_box_is_ticked_by_hand_without_its_plan_row(self):
        self.git("checkout", "-q", "-b", "docs/progress-2026-12-12")
        self.tick_checklist("CO-0.1")
        self.regenerate()
        done = self.script("check_derived_parts.py", expect=1)
        self.assertIn("CO-0.1 is ticked in the checklist and open in", done.stdout)

    def test_regeneration_branch_fails_while_the_parts_are_stale(self):
        self.git("checkout", "-q", "-b", "docs/progress-2026-12-12")
        self.tick_plan("CO-0.1")
        self.sync()
        done = self.script("check_derived_parts.py", expect=1)
        self.assertIn("is stale", done.stdout)

    def test_regeneration_branch_passes_once_synced_and_regenerated(self):
        self.git("checkout", "-q", "-b", "docs/progress-2026-12-12")
        self.tick_plan("CO-0.1")
        self.write(PLAN_PATH, self.read(PLAN_PATH).replace("**Estimated Time:** 10 hours", "**Estimated Time:** 14 hours"))
        self.sync()
        self.regenerate()
        self.script("check_derived_parts.py", expect=0)
        self.assertIn("- [x] [CO-0.1]", self.read(CHECKLIST))
        self.assertIn("| Phase F0: Foundation | 44 |", self.read(PLAN_PATH))

    def test_regeneration_branch_fails_while_a_plan_row_has_no_checklist_line(self):
        self.git("checkout", "-q", "-b", "docs/progress-2026-12-12")
        self.write(MODULE_PLAN_PATH, self.read(MODULE_PLAN_PATH) + "- [ ] **Task CO-0.4: Row 4**\n")
        self.assertIn("CO-0.4 has no checklist line", self.sync(expect=1).stdout)
        done = self.script("check_derived_parts.py", expect=1)
        self.assertIn("CO-0.4 has no checklist line", done.stdout)
        self.write(CHECKLIST, self.read(CHECKLIST).replace("Row 3\n", "Row 3\n    - [ ] [CO-0.4](../apps/filesquid/crates/core/resources/plan.md) Row 4\n"))
        self.sync()
        self.regenerate()
        self.script("check_derived_parts.py", expect=0)

    def test_a_bar_the_base_does_not_have_is_not_reported(self):
        self.git("rm", "-q", SVG)
        self.git("commit", "-q", "-m", "base without the bar")
        self.git("update-ref", "refs/remotes/origin/main", "HEAD")
        self.git("checkout", "-q", "-b", "feat/co-0.1-row")
        self.write(SVG, "<svg/>\n")
        self.script("check_derived_parts.py", expect=0)
        self.script("check_derived_parts.py", "--restore", expect=0)
        self.assertEqual(self.read(SVG), "<svg/>\n")

    def test_offline_write_is_refused_without_a_recorded_timestamp(self):
        self.write(CHECKLIST, self.read(CHECKLIST).replace("<!-- generated-at: 2026-01-01T00:00:00Z -->\n", ""))
        before = self.read(CHECKLIST)
        done = self.script("update_mvp_progress.py", "--offline", expect=1)
        self.assertIn("without --offline", done.stdout)
        self.assertEqual(self.read(CHECKLIST), before)

    def test_missing_origin_main_fails_with_the_fix(self):
        self.git("checkout", "-q", "-b", "feat/co-0.1-row")
        self.git("update-ref", "-d", "refs/remotes/origin/main")
        done = self.script("check_derived_parts.py", expect=1)
        self.assertIn("git fetch origin main", done.stdout)


if __name__ == "__main__":
    unittest.main()
