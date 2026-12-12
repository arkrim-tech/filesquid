#!/usr/bin/env python3
"""Copy the ticks of the plans into the checklist, and name what has no counterpart.

Purpose:
    `resources/implementation-plan-checklist.md` is an ordered view of the
    plans. Each of its lines is a box followed by a link to the plan that
    holds the task: a numbered line for a global task links
    `resources/implementation-plan.md`, and a nested line for a module task
    links that module's `resources/plan.md`. A box is ticked exactly when the
    task's row is ticked in that plan.

    A task branch ticks the plans only. The checklist is brought up to date on
    a regeneration branch (`.agents/rules/task-workflow.md`, "Derived progress
    parts"), and this module holds the pure functions for that: it reads and
    writes no file and calls no program. `sync_checklist_ticks.py` does the
    reading and writing.

    Two things are reported and never repaired, because where a line belongs
    in the checklist's dispatch order is a person's decision:

    - a plan row with no checklist line (a superseded row needs none);
    - a checklist line with no plan row.

    Nothing that looks like a task box is skipped in silence. A checkbox line
    that is not in the form this module reads (another bullet style, a
    capital `X`, a missing link, a task row with no ID) and a task ID that has two rows in one plan
    are faults: `unread_checklist_lines` and `plan_faults` name them, and the
    script writes nothing while one exists.

Usage:
    import checklist_ticks
    plans = {path: checklist_ticks.parse_plan_ticks(text) for path, text in texts.items()}
    checklist_ticks.sync_ticks(checklist_text, plans)
"""
import posixpath
import re
from dataclasses import dataclass

import derived_parts

CHECKLIST_DIR = "resources"
GLOBAL_PLAN = "resources/implementation-plan.md"
BOX = re.compile(r"^(\s*(?:\d+\.|-) \[)([ x])(\] \[(Task )?([^\]]+)\]\(([^)#\s]+)(?:#[^)]*)?\).*)$")
PLAN_ROW = re.compile(r"^- \[([ x])\] \*\*Task\s+([^:*\s][^:*]*):")
CHECKBOX = re.compile(r"^\s*(?:\d+[.)]|[-*+])\s+\[[ xX]?\]")
DESCRIPTION = "  - **Description:**"
FIELD = re.compile(r"^  - \*\*")
MODULE_LINK = re.compile(r"\[([^\]]+)\]\([^)\s]*plan\.md(?:#[^)]*)?\)")


@dataclass
class Box:
    """One box line of the checklist.

    Attributes:
        line: One-based line number in the checklist.
        task_id: The task ID without the word Task, for example `0.4` or `IO-0.9`.
        done: Whether the box is ticked.
        plan: Repository-relative path of the plan the line links.
        is_global: True for a line whose link text starts with `Task `.
    """

    line: int
    task_id: str
    done: bool
    plan: str
    is_global: bool

    def label(self) -> str:
        """Return the task as the checklist writes it: `Task 0.4` or `IO-0.9`."""
        return f"Task {self.task_id}" if self.is_global else self.task_id


@dataclass
class PlanTick:
    """One task row of a plan.

    Attributes:
        done: Whether the row's box is ticked.
        superseded: Whether the row's Status begins `**Superseded**`.
    """

    done: bool
    superseded: bool = False


def plan_path(target: str) -> str:
    """Return the repository-relative path a checklist link points at.

    Args:
        target: The link target as written in the checklist, without its anchor.

    Returns:
        The path with `./` and `../` resolved from the checklist's directory.
    """
    return posixpath.normpath(posixpath.join(CHECKLIST_DIR, target))


def parse_boxes(checklist: str) -> list:
    """Return every box line of the checklist that links a plan.

    Args:
        checklist: The full checklist Markdown.

    Returns:
        A list of `Box` in file order. Prose that merely contains `[ ]` is not
        a box line: a box line starts with `N. [` or with an indented `- [`.
    """
    boxes = []
    for number, line in enumerate(checklist.split("\n"), 1):
        found = BOX.match(line)
        if found:
            boxes.append(Box(number, found.group(5).strip(), found.group(2) == "x", plan_path(found.group(6)), bool(found.group(4))))
    return boxes


def parse_plan_ticks(plan: str) -> dict:
    """Return each task row of a plan with its tick and whether it is superseded.

    Args:
        plan: The Markdown of the implementation plan or of a module plan.

    Returns:
        A dict from task ID to `PlanTick`, in file order. When an ID has two
        rows the first is kept and the later one, with its fields, is left
        out; `plan_faults` reports it.
    """
    rows = {}
    current = None
    for line in plan.split("\n"):
        row = PLAN_ROW.match(line)
        if row:
            current = None if row.group(2).strip() in rows else row.group(2).strip()
            if current:
                rows[current] = PlanTick(row.group(1) == "x")
        elif current and line.startswith(derived_parts.STATUS_SUPERSEDED):
            rows[current].superseded = True
    return rows


def unread_checklist_lines(checklist: str) -> list:
    """Return one message for each checkbox line of the checklist that `parse_boxes` cannot read.

    Args:
        checklist: The full checklist Markdown.

    Returns:
        Messages in file order. A checkbox line is any line that starts, after
        its indentation, with a list marker and a box. Its tick could neither
        be copied nor checked, so it is a fault and not a line to skip.
    """
    form = "'N. [ ] [Task ID](plan)' or '    - [ ] [ID](plan)'"
    return [
        f"line {number}: a checkbox line that is not in the checklist's form {form}"
        for number, line in enumerate(checklist.split("\n"), 1)
        if CHECKBOX.match(line) and not BOX.match(line)
    ]


def plan_faults(path: str, plan: str) -> list:
    """Return one message for each line of a plan whose tick cannot be read for certain.

    Args:
        path: Repository-relative path of the plan, for the message.
        plan: The plan Markdown.

    Returns:
        Messages in file order: a checkbox line that is not a task row, and a
        task row whose ID already has a row earlier in the same plan.
    """
    first_seen = {}
    found = []
    for number, line in enumerate(plan.split("\n"), 1):
        row = PLAN_ROW.match(line)
        if row and row.group(2).strip() in first_seen:
            found.append(f"{path} line {number}: {row.group(2).strip()} already has a task row on line {first_seen[row.group(2).strip()]}")
        elif row:
            first_seen[row.group(2).strip()] = number
        elif CHECKBOX.match(line):
            found.append(f"{path} line {number}: a checkbox line that is not a task row of the form '- [ ] **Task ID: title**'")
    return found


def plan_row(box: Box, plans: dict):
    """Return the plan row a checklist box stands for, or None when there is none.

    Args:
        box: One checklist box.
        plans: Plan path to the dict that `parse_plan_ticks` returned for it.
    """
    return plans.get(box.plan, {}).get(box.task_id)


def sync_ticks(checklist: str, plans: dict) -> str:
    """Return the checklist with every box set to the tick of its plan row.

    Only the mark between the brackets changes. A line whose task has no row
    in the plan it links keeps its mark; `lines_without_plan_row` reports it.

    Args:
        checklist: The full checklist Markdown.
        plans: Plan path to the dict that `parse_plan_ticks` returned for it.

    Returns:
        The checklist Markdown, unchanged when every box already matches.
    """
    lines = checklist.split("\n")
    for box in parse_boxes(checklist):
        row = plan_row(box, plans)
        if row is not None and row.done != box.done:
            lines[box.line - 1] = BOX.sub(lambda found: found.group(1) + ("x" if row.done else " ") + found.group(3), lines[box.line - 1])
    return "\n".join(lines)


def tick_differences(checklist: str, plans: dict) -> list:
    """Return one message for each box whose tick differs from its plan row's.

    Args:
        checklist: The full checklist Markdown.
        plans: Plan path to the dict that `parse_plan_ticks` returned for it.

    Returns:
        Messages in checklist order, each naming the line, the task, both
        states and the plan. Empty when the ticks are equal.
    """
    words = {True: "ticked", False: "open"}
    found = []
    for box in parse_boxes(checklist):
        row = plan_row(box, plans)
        if row is not None and row.done != box.done:
            found.append(f"line {box.line}: {box.label()} is {words[box.done]} in the checklist and {words[row.done]} in {box.plan}")
    return found


def lines_without_plan_row(checklist: str, plans: dict) -> list:
    """Return one message for each checklist line that no plan row stands behind.

    Args:
        checklist: The full checklist Markdown.
        plans: Plan path to the dict that `parse_plan_ticks` returned for it.

    Returns:
        Messages in checklist order. A line that links a plan outside `plans`
        is named as such, because its tick cannot be checked at all.
    """
    found = []
    for box in parse_boxes(checklist):
        if box.plan not in plans:
            found.append(f"line {box.line}: {box.label()} links {box.plan}, which is not one of the plans read")
        elif box.task_id not in plans[box.plan]:
            found.append(f"line {box.line}: {box.label()} has no task row in {box.plan}")
    return found


def description_lines(block: list) -> list:
    """Return the lines of a task block's Description field.

    Args:
        block: The lines of one task block, its row first.

    Returns:
        The `**Description:**` line and the more deeply indented lines that
        continue it, up to the task's next field. Empty when it has none.
    """
    start = next((index for index, line in enumerate(block) if line.startswith(DESCRIPTION)), None)
    if start is None:
        return []
    end = next((index for index in range(start + 1, len(block)) if FIELD.match(block[index])), len(block))
    return block[start:end]


def naming_tasks(global_plan: str) -> dict:
    """Return, for each module task, the global tasks whose Description links it.

    A global task's Description is its dispatch list: it links each module
    task into that module's `plan.md`. A link in another field (Status,
    Dependencies) is a mention, not a dispatch, and is not read. The result is a hint for the person who
    places a missing checklist line. A task named only inside a range
    (`CO-0.1 through CO-0.4`) is not found, and gets no hint.

    Args:
        global_plan: The Markdown of `resources/implementation-plan.md`.

    Returns:
        A dict from module task ID to global task IDs, both in plan order.
    """
    named = {}
    for block in derived_parts.task_blocks(global_plan):
        row = PLAN_ROW.match(block[0])
        if not row:
            continue
        for module_id in MODULE_LINK.findall("\n".join(description_lines(block))):
            tasks = named.setdefault(module_id, [])
            if row.group(2).strip() not in tasks:
                tasks.append(row.group(2).strip())
    return named


def placement_hint(task_id: str, named: dict, listed: set) -> str:
    """Return the note that names the listed global tasks a module row belongs to.

    Args:
        task_id: The module task ID that has no checklist line.
        named: The dict `naming_tasks` returned.
        listed: Global task IDs that have a checklist line.

    Returns:
        ` (named by Task X, which is listed)`, or "" when no listed global
        task links the row.
    """
    owners = [owner for owner in named.get(task_id, []) if owner in listed]
    if not owners:
        return ""
    verb = "is" if len(owners) == 1 else "are"
    return f" (named by {', '.join(f'Task {owner}' for owner in owners)}, which {verb} listed)"


def plan_rows_without_line(checklist: str, plans: dict, named: dict) -> list:
    """Return one message for each plan row that has no checklist line.

    A superseded row needs no line. A line counts for a row only when it links
    the plan that holds the row.

    Args:
        checklist: The full checklist Markdown.
        plans: Plan path to the dict that `parse_plan_ticks` returned for it.
        named: The dict `naming_tasks` returned, for the placement hint.

    Returns:
        Messages in the order of `plans`, then plan order. No position in the
        checklist is proposed: the hint names the global task only.
    """
    boxes = parse_boxes(checklist)
    present = {(box.plan, box.task_id) for box in boxes}
    listed = {box.task_id for box in boxes if box.plan == GLOBAL_PLAN}
    found = []
    for path, rows in plans.items():
        for task_id, row in rows.items():
            if row.superseded or (path, task_id) in present:
                continue
            label = f"Task {task_id}" if path == GLOBAL_PLAN else task_id
            hint = "" if path == GLOBAL_PLAN else placement_hint(task_id, named, listed)
            found.append(f"{path}: {label} has no checklist line{hint}")
    return found
