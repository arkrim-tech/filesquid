#!/usr/bin/env python3
"""Name, compare, restore and compute the derived parts of the plan and checklist.

Purpose:
    `resources/implementation-plan-checklist.md` and some lines of
    `resources/implementation-plan.md` are computed from the task rows of the
    plans:

    - the whole checklist (since the owner's decision of 2026-12-12): its
      ticks are copied from the plans (`checklist_ticks.py`), and its lines
      are added or moved on a regeneration branch only;
    - inside it, the MVP progress block between the `mvp-progress` markers;
    - inside it, the `(N of M done)` count in the paragraph under `## MVP`;
    - the hours column of the plan's `| Phase | Hours |` table;
    - the plan's `- **Total Estimated Time:**` bullet, which is written by hand
      from the same numbers.

    When every pull request rewrites them, every pull request conflicts with
    the next one that merges. So a task branch changes only its own rows in
    the plans, and the derived parts are redrawn on a regeneration branch
    (`check_derived_parts.py`). This module holds the pure functions for that:
    it reads and writes no file and calls no program.

Usage:
    import derived_parts
    derived_parts.changed_checklist_parts(base_text, work_text)
"""
import re

START = "<!-- mvp-progress:start -->"
END = "<!-- mvp-progress:end -->"
MVP_HEADING = "\n## MVP\n"
DONE_COUNT = re.compile(r"\(\d+ of \d+ done\)")
TABLE_HEADER = "| Phase | Hours |"
TABLE_ROW = re.compile(r"^\| (Phase [^:|]+):([^|]*)\| ([^|]*) \|$")
TOTAL_PREFIX = "- **Total Estimated Time:**"
PHASE_HEADING = re.compile(r"^## (Phase [^:]+):")
TASK_ROW = re.compile(r"^- \[[ x]\] \*\*Task ")
STATUS_SUPERSEDED = "  - **Status:** **Superseded**"
ESTIMATE = re.compile(r"^  - \*\*Estimated Time:\*\* (\d+) hours")

CHECKLIST_NAME = "the checklist resources/implementation-plan-checklist.md (the whole file: a task branch ticks the plans only)"
BLOCK_NAME = "the MVP progress block of the checklist (between the mvp-progress markers)"
COUNT_NAME = "the '(N of M done)' count under '## MVP' in the checklist"
TABLE_NAME = "the '| Phase | Hours |' table of the implementation plan"
TOTAL_NAME = "the 'Total Estimated Time' bullet of the implementation plan"


def progress_block(checklist: str) -> str:
    """Return the checklist's marker block, markers included, or "" when it has none."""
    if START not in checklist or END not in checklist.split(START, 1)[1]:
        return ""
    return START + checklist.split(START, 1)[1].split(END, 1)[0] + END


def mvp_count(checklist: str) -> str:
    """Return the first `(N of M done)` after `## MVP`, or "" when there is none."""
    if MVP_HEADING not in checklist:
        return ""
    found = DONE_COUNT.search(checklist.split(MVP_HEADING, 1)[1])
    return found.group(0) if found else ""


def table_span(plan_lines: list):
    """Return the (first row index, end index) of the phase hours table, or None."""
    if TABLE_HEADER not in plan_lines:
        return None
    first = plan_lines.index(TABLE_HEADER) + 2
    end = next((i for i in range(first, len(plan_lines)) if not plan_lines[i].startswith("|")), len(plan_lines))
    return first, end


def phase_table(plan: str) -> str:
    """Return the rows of the phase hours table as one string, or "" when it has none."""
    lines = plan.split("\n")
    span = table_span(lines)
    return "\n".join(lines[span[0]:span[1]]) if span else ""


def total_bullet(plan: str) -> str:
    """Return the plan's `Total Estimated Time` bullet line, or "" when it has none."""
    return next((line for line in plan.split("\n") if line.startswith(TOTAL_PREFIX)), "")


def changed_checklist_parts(base: str, work: str) -> list:
    """Return the names of the checklist's derived parts that differ between two versions.

    The whole checklist is derived, so any difference is reported under
    `CHECKLIST_NAME`. The progress block and the MVP count are still named
    after it when they differ, so the message says what was redrawn.

    Args:
        base: The checklist the branch started from.
        work: The checklist in the working tree.

    Returns:
        A list of part names, empty only when the two versions are identical.
    """
    if base == work:
        return []
    changed = [CHECKLIST_NAME]
    if progress_block(base) != progress_block(work):
        changed.append(BLOCK_NAME)
    if mvp_count(base) != mvp_count(work):
        changed.append(COUNT_NAME)
    return changed


def changed_plan_parts(base: str, work: str) -> list:
    """Return the names of the plan's derived parts that differ between two versions.

    Args:
        base: The implementation plan the branch started from.
        work: The implementation plan in the working tree.

    Returns:
        A list of part names, empty when only task rows and other text differ.
    """
    changed = []
    if phase_table(base) != phase_table(work):
        changed.append(TABLE_NAME)
    if total_bullet(base) != total_bullet(work):
        changed.append(TOTAL_NAME)
    return changed


def restore_checklist(work: str, base: str) -> str:
    """Return the checklist as the branch must carry it: the base's, whole.

    Until 2026-12-12 this kept the branch's rows and ticks and put back only
    the progress block and the MVP count. The whole file is derived now, so
    nothing of the working copy is kept; the ticks live in the plans.

    Args:
        work: The checklist in the working tree. Not used; kept so the two
            restore functions take the same arguments.
        base: The checklist the branch started from.

    Returns:
        The base checklist.
    """
    del work
    return base


def restore_plan(work: str, base: str) -> str:
    """Return `work` with the base's phase hours table and total bullet put back.

    Args:
        work: The implementation plan in the working tree; its task rows are kept.
        base: The implementation plan the branch started from.

    Returns:
        The restored plan. A part that either version lacks is left as it is.
    """
    lines, base_lines = work.split("\n"), base.split("\n")
    span, base_span = table_span(lines), table_span(base_lines)
    if span and base_span:
        lines[span[0]:span[1]] = base_lines[base_span[0]:base_span[1]]
    total = total_bullet(base)
    if total:
        lines = [total if line.startswith(TOTAL_PREFIX) else line for line in lines]
    return "\n".join(lines)


def task_blocks(plan: str) -> list:
    """Split the plan into `## ` heading lines and task blocks.

    Args:
        plan: The full implementation plan Markdown.

    Returns:
        A list of line lists in plan order. A heading is a block of one line. A
        task block starts at its `- [ ] **Task` row and holds every line up to
        the next task row or heading, so a task's Status and Estimated Time
        are read together whatever their order.
    """
    blocks = []
    for line in plan.split("\n"):
        if line.startswith("## "):
            blocks.append([line])
        elif TASK_ROW.match(line):
            blocks.append([line])
        elif blocks and not blocks[-1][0].startswith("## "):
            blocks[-1].append(line)
    return blocks


def phase_hours(plan: str) -> dict:
    """Sum the estimated hours of each phase's global tasks.

    A task counts when its row has `**Estimated Time:** N hours`. A task whose
    Status begins `**Superseded**` is left out, because its replacement
    carries the hours.

    Args:
        plan: The full implementation plan Markdown.

    Returns:
        Phase name (`Phase F0`) to hours, in plan order. The value is None for
        a phase none of whose counted tasks has a numeric estimate.
    """
    hours = {}
    phase = None
    for block in task_blocks(plan):
        heading = PHASE_HEADING.match(block[0])
        if block[0].startswith("## "):
            phase = heading.group(1) if heading else None
            if phase:
                hours.setdefault(phase, None)
            continue
        estimate = next((ESTIMATE.match(line) for line in block if ESTIMATE.match(line)), None)
        superseded = any(line.startswith(STATUS_SUPERSEDED) for line in block)
        if estimate and phase and not superseded:
            hours[phase] = (hours[phase] or 0) + int(estimate.group(1))
    return hours


def render_phase_table(plan: str) -> str:
    """Return the plan with the hours column of its phase table recomputed.

    Args:
        plan: The full implementation plan Markdown.

    Returns:
        The plan with each `| Phase X: label | hours |` row carrying the sum
        from `phase_hours`. A row whose phase has no numeric estimate, or that
        names no phase heading of the plan, keeps its cell. A plan without the
        table is returned unchanged.
    """
    lines = plan.split("\n")
    span = table_span(lines)
    if not span:
        return plan
    hours = phase_hours(plan)
    for index in range(span[0], span[1]):
        row = TABLE_ROW.match(lines[index])
        if row and hours.get(row.group(1)) is not None:
            lines[index] = f"| {row.group(1)}:{row.group(2)}| {hours[row.group(1)]} |"
    return "\n".join(lines)
