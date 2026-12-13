#!/usr/bin/env python3
"""Tests of the archive layer's SRS prefix in the plan traceability check.

Purpose:
    `check_plan_traceability.py` reads module SRS rows by prefix. The archive
    layer crate (`filesquid-archive`) uses `AR-S-`. These tests fail when that
    prefix is not registered: an `AR-S-` ID must be read from plan text, a
    range of them must expand, and a module SRS row that no plan task cites,
    or that names no parent requirement, must be reported.

Usage:
    python3 -m unittest discover -s scripts/docs -p 'test_*.py'
"""
import pathlib
import sys
import tempfile
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import check_plan_traceability as traceability  # noqa: E402

PLAN = """# Plan

- [ ] **Task AR-1.1: Example**
  - **Related Requirements:** [AR-S-001](./srs.md), AR-S-003–AR-S-005, [F-068](../prd.md)
"""
SRS = """| Local requirement | Parent |
|---|---|
| AR-S-001 Cited and with a parent. | [PRD F-068](../prd.md) |
| AR-S-002 Not cited by any task. | [PRD F-068](../prd.md) |
| AR-S-004 Cited through a range, with no parent. | none |
"""


class ArchivePrefix(unittest.TestCase):
    """The `AR-S-` prefix is read like every other module prefix."""

    def test_ids_are_read_from_text(self):
        self.assertEqual(traceability.ids_in("see AR-S-012 and [AR-S-013](./srs.md)"),
                         {"AR-S-012", "AR-S-013"})

    def test_a_range_expands(self):
        self.assertEqual(traceability.ids_in("AR-S-003–AR-S-005"),
                         {"AR-S-003", "AR-S-004", "AR-S-005"})

    def test_module_rows_are_checked(self):
        with tempfile.TemporaryDirectory(prefix="an-1.0-traceability-") as tmp:
            base = pathlib.Path(tmp) / "apps" / "filesquid" / "crates" / "archive" / "resources"
            base.mkdir(parents=True)
            (base / "plan.md").write_text(PLAN)
            (base / "srs.md").write_text(SRS)
            cited = traceability.active_task_citations([base / "plan.md"])
            found = traceability.module_row_problems(base / "srs.md", pathlib.Path(tmp), cited)
        self.assertEqual(len(found), 2, found)
        self.assertTrue(any("AR-S-002" in line and "no active plan task" in line for line in found), found)
        self.assertTrue(any("AR-S-004" in line and "parent" in line for line in found), found)


if __name__ == "__main__":
    unittest.main()
