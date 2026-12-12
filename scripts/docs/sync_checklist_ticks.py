#!/usr/bin/env python3
"""Bring the ticks of the implementation plan checklist in line with the plans.

Purpose:
    A task branch ticks its box in its module `plan.md` and, for a global
    task, in `resources/implementation-plan.md`. It does not touch
    `resources/implementation-plan-checklist.md`, so two open pull requests
    never collide on it. This script is run on a regeneration branch
    (`docs/progress-<date>`), once the task pull requests of a batch are
    merged, before `update_mvp_progress.py` redraws the progress parts
    (`.agents/rules/task-workflow.md`, "Derived progress parts").

    It sets every checklist box to the tick of the matching row in the plan
    the line links, and reports what it cannot settle: a plan row with no
    checklist line, and a checklist line with no plan row. It never adds,
    moves or removes a line: where a line belongs in the dispatch order is
    decided by a person, who edits the checklist by hand and runs this again.

    It fails closed. A checkbox line it cannot read, in the checklist or in a
    plan, and a task ID with two rows in one plan are printed as faults, and
    nothing is written while one exists. An argument other than `--check` is
    refused before anything is read.

    The plans read are the implementation plan and the FileSquid module plans
    that `update_mvp_progress.py` reads. ImageSquid and Arkrim rows are not
    listed in the checklist.

Usage (from the repository root):
    python3 scripts/docs/sync_checklist_ticks.py          # copy the ticks into the checklist
    python3 scripts/docs/sync_checklist_ticks.py --check  # fail if they differ; write nothing

Returns:
    Exit code 0 when the ticks are equal (after writing, in write mode) and
    every row and line has its counterpart. Exit code 1 when `--check` finds a
    difference, or when either mode finds a fault or a row or a line with no
    counterpart. Exit code 2 for an unknown argument. Each problem is printed
    on its own line, followed by the fix.
"""
import pathlib
import sys

import checklist_ticks
import update_mvp_progress as progress

ROOT = pathlib.Path(__file__).resolve().parents[2]
CHECKLIST = "resources/implementation-plan-checklist.md"
PLANS = tuple(str(path.relative_to(progress.ROOT).as_posix()) for path in (progress.PLAN, *progress.PLAN_FILES))
SYNC_COMMAND = "python3 scripts/docs/sync_checklist_ticks.py"
USAGE = f"Usage: {SYNC_COMMAND} [--check]"


def read_file(path: str) -> str:
    """Return the UTF-8 text of one repository file."""
    return (ROOT / path).read_bytes().decode("utf-8")


def write_file(path: str, text: str):
    """Write one repository file as UTF-8 without newline translation."""
    (ROOT / path).write_bytes(text.encode("utf-8"))


def read_plan_texts() -> dict:
    """Read every plan the checklist is a view of; return plan path to text, the implementation plan first."""
    return {path: read_file(path) for path in PLANS}


def find_faults(checklist: str, texts: dict) -> list:
    """Return every line whose tick cannot be read for certain, in the checklist and in the plans.

    Args:
        checklist: The full checklist Markdown.
        texts: Plan path to plan Markdown.
    """
    faults = [f"{CHECKLIST} {message}" for message in checklist_ticks.unread_checklist_lines(checklist)]
    for path, text in texts.items():
        faults += checklist_ticks.plan_faults(path, text)
    return faults


def find_unmatched(checklist: str, texts: dict, plans: dict) -> list:
    """Return every plan row with no checklist line and every checklist line with no plan row.

    Args:
        checklist: The full checklist Markdown.
        texts: Plan path to plan Markdown, the implementation plan first.
        plans: Plan path to the rows `checklist_ticks.parse_plan_ticks` read.
    """
    named = checklist_ticks.naming_tasks(texts[PLANS[0]])
    return checklist_ticks.plan_rows_without_line(checklist, plans, named) + checklist_ticks.lines_without_plan_row(checklist, plans)


def print_faults(faults: list):
    """Print the lines that cannot be read, with what to do about them."""
    if not faults:
        return
    print("These lines cannot be read for certain, so nothing is written:")
    for message in faults:
        print(f"  - {message}")
    print(f"Correct them by hand (a task row is '- [ ] **Task ID: title**', once per plan), then run: {SYNC_COMMAND}")


def print_unmatched(unmatched: list):
    """Print the rows and lines that have no counterpart, with what to do about them."""
    if not unmatched:
        return
    print("These have no counterpart, and no position is guessed for them:")
    for message in unmatched:
        print(f"  - {message}")
    print(f"Add, move or remove the checklist line by hand on the regeneration branch, then run: {SYNC_COMMAND}")


def print_differences(differences: list, checking: bool):
    """Print the boxes whose tick differs from the plan, as a failure or as the change made."""
    if not differences:
        return
    print("The checklist's ticks differ from the plans:" if checking else "Copied these ticks from the plans into the checklist:")
    for message in differences:
        print(f"  - {message}")
    if checking:
        print(f"On a regeneration branch (docs/progress-<date>), copy the plans' ticks with: {SYNC_COMMAND}")


def main(argv: list) -> int:
    """Copy the plans' ticks into the checklist, or with `--check` compare only.

    Args:
        argv: Command-line arguments; `--check` writes nothing. Any other
            argument is refused, so a mistyped flag never writes.

    Returns:
        The process exit code.
    """
    if any(argument != "--check" for argument in argv) or len(argv) > 1:
        print(USAGE)
        return 2
    checking = bool(argv)
    checklist, texts = read_file(CHECKLIST), read_plan_texts()
    faults = find_faults(checklist, texts)
    if faults:
        print_faults(faults)
        return 1
    plans = {path: checklist_ticks.parse_plan_ticks(text) for path, text in texts.items()}
    differences = checklist_ticks.tick_differences(checklist, plans)
    unmatched = find_unmatched(checklist, texts, plans)
    print_differences(differences, checking)
    if differences and not checking:
        write_file(CHECKLIST, checklist_ticks.sync_ticks(checklist, plans))
    print_unmatched(unmatched)
    if not differences and not unmatched:
        print("The checklist's ticks match the plans.")
    return 1 if unmatched or (checking and differences) else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
