#!/usr/bin/env python3
"""Check that a branch leaves the derived parts of the plan and checklist alone.

Purpose:
    The whole checklist `resources/implementation-plan-checklist.md` (its
    ticks, its lines, its MVP progress block and its counts), the bar
    (`resources/assets/mvp-progress.svg`), the plan's phase hours table and
    its `Total Estimated Time` bullet are derived from the task rows of the
    plans (`derived_parts.py`). A task branch changes rows in the plans only.
    This check compares the working tree with the commit the branch shares
    with `origin/main` and fails when a derived part differs, so two open
    pull requests no longer conflict on lines that neither of them owns. For
    the checklist that is any difference at all (owner decision of
    2026-12-12, `.agents/rules/task-workflow.md`).

    A regeneration branch, named `docs/progress-` plus any non-empty suffix
    (by convention the date, `docs/progress-2026-12-12`), is the one place
    that brings them up to date. On it this check runs
    `sync_checklist_ticks.py --check` and `update_mvp_progress.py --check`
    instead: the checklist's ticks must equal the plans' ticks, every row and
    line must have its counterpart, and every other derived part must match
    the rows.

Usage (from the repository root; `scripts/verify_docs.sh` runs the first form):
    python3 scripts/docs/check_derived_parts.py            # check
    python3 scripts/docs/check_derived_parts.py --restore  # put the base's checklist and derived parts back

Returns:
    Exit code 0 when the check passes or the restore was written, 1 when a
    derived part was edited, is behind the plans on a regeneration branch, or git could
    not answer. Each problem is printed with the command that fixes it.
"""
import fnmatch
import pathlib
import subprocess
import sys

import derived_parts
import sync_checklist_ticks
import update_mvp_progress as progress

ROOT = pathlib.Path(__file__).resolve().parents[2]
PLAN = "resources/implementation-plan.md"
CHECKLIST = "resources/implementation-plan-checklist.md"
SVG = "resources/assets/mvp-progress.svg"
BASE_BRANCH = "origin/main"
REGENERATION_BRANCHES = "docs/progress-?*"
GIT_TIMEOUT_SECONDS = 30
RESTORE_COMMAND = "python3 scripts/docs/check_derived_parts.py --restore"
REGENERATE_COMMAND = "python3 scripts/docs/update_mvp_progress.py"
SYNC_COMMAND = sync_checklist_ticks.SYNC_COMMAND


def is_regeneration_branch(branch: str) -> bool:
    """Return whether `branch` is one that may redraw the derived parts."""
    return fnmatch.fnmatchcase(branch, REGENERATION_BRANCHES)


def run_git(*args: str):
    """Run one bounded git command in the repository.

    Args:
        args: The git arguments.

    Returns:
        A tuple of (stdout, None) on success, or (None, cause string) when git
        is missing, times out or exits non-zero. Never raises.
    """
    try:
        done = subprocess.run(["git", *args], cwd=ROOT, capture_output=True, text=True, encoding="utf-8", timeout=GIT_TIMEOUT_SECONDS, check=False)
    except subprocess.TimeoutExpired:
        return None, f"git {args[0]} timed out after {GIT_TIMEOUT_SECONDS} seconds"
    except OSError as error:
        return None, f"could not run git: {error}"
    if done.returncode != 0:
        return None, f"git {' '.join(args)} exited {done.returncode}: {done.stderr.strip()[:200]}"
    return done.stdout, None


def read_current_branch():
    """Return (branch name, None), with `HEAD` for a detached head, or (None, cause)."""
    out, cause = run_git("rev-parse", "--abbrev-ref", "HEAD")
    return (out.strip(), None) if out is not None else (None, cause)


def read_base_commit():
    """Return (commit shared with `origin/main`, None), or (None, cause with the fix)."""
    out, cause = run_git("merge-base", "HEAD", BASE_BRANCH)
    if out is None:
        return None, f"cannot find the commit this branch shares with {BASE_BRANCH} ({cause}). Run: git fetch origin main"
    return out.strip(), None


class GitFailure(Exception):
    """A git command that the check needs did not answer."""


def read_base_file(base: str, path: str):
    """Return a file's text at the base commit, or None when it did not exist there.

    Args:
        base: The base commit.
        path: Repository-relative path.

    Returns:
        The text, or None when the base commit's tree has no such file.

    Raises:
        GitFailure: git could not list the base tree or show the file.
    """
    listed, cause = run_git("ls-tree", "--name-only", base, "--", path)
    if listed is None:
        raise GitFailure(cause)
    if not listed.strip():
        return None
    out, cause = run_git("show", f"{base}:{path}")
    if out is None:
        raise GitFailure(cause)
    return out


def read_work_file(path: str) -> str:
    """Return a file's text in the working tree, or "" when it does not exist."""
    target = ROOT / path
    return target.read_bytes().decode("utf-8") if target.exists() else ""


def write_work_file(path: str, text: str):
    """Write a file of the working tree as UTF-8 without newline translation."""
    (ROOT / path).write_bytes(text.encode("utf-8"))


def find_edited_parts(base: str) -> list:
    """Return the name of every derived part the working tree changed since `base`.

    A file the base commit does not have has no derived part to protect and is
    skipped, so the check never reports something `--restore` cannot put back.

    Raises:
        GitFailure: git could not read the base commit.
    """
    edited = []
    base_checklist, base_plan, base_svg = (read_base_file(base, path) for path in (CHECKLIST, PLAN, SVG))
    if base_checklist is not None:
        edited += derived_parts.changed_checklist_parts(base_checklist, read_work_file(CHECKLIST))
    if base_plan is not None:
        edited += derived_parts.changed_plan_parts(base_plan, read_work_file(PLAN))
    if base_svg is not None and base_svg != read_work_file(SVG):
        edited.append(f"the progress bar {SVG}")
    return edited


def restore_derived_parts(base: str) -> list:
    """Write the base's checklist and derived parts back into the working tree, keeping the plans' rows.

    Args:
        base: The commit the branch shares with `origin/main`.

    Returns:
        The paths that were rewritten. A file the base commit does not have is
        left as it is.

    Raises:
        GitFailure: git could not read the base commit; nothing is written.
    """
    base_checklist, base_plan, base_svg = (read_base_file(base, path) for path in (CHECKLIST, PLAN, SVG))
    wanted = {}
    if base_checklist is not None:
        wanted[CHECKLIST] = derived_parts.restore_checklist(read_work_file(CHECKLIST), base_checklist)
    if base_plan is not None:
        wanted[PLAN] = derived_parts.restore_plan(read_work_file(PLAN), base_plan)
    if base_svg is not None:
        wanted[SVG] = base_svg
    written = [path for path, text in wanted.items() if text != read_work_file(path)]
    for path in written:
        write_work_file(path, wanted[path])
    return written


def report_edited_parts(branch: str, edited: list) -> int:
    """Print the edited derived parts with the fix, and return the exit code."""
    if not edited:
        return 0
    print(f"Branch '{branch}' changes parts that are derived from the task rows of the plans:")
    for name in edited:
        print(f"  - {name}")
    print(f"A task branch ticks and edits its own rows in the plans only. Put the derived parts back with: {RESTORE_COMMAND}")
    print(f"They are brought up to date on a regeneration branch ({REGENERATION_BRANCHES.replace('?*', '<date>')}) with: {SYNC_COMMAND}")
    print(f"and then: {REGENERATE_COMMAND}")
    return 1


def check_regeneration_branch() -> int:
    """Check that a regeneration branch left every derived part in step with the plans.

    Both checks always run, so one pass prints everything that is behind:
    the checklist's ticks and lines first, then the progress parts.

    Returns:
        0 when both checks pass, else 1.
    """
    ticks = sync_checklist_ticks.main(["--check"])
    drawn = progress.main(["--check"])
    return 1 if ticks or drawn else 0


def main(argv: list) -> int:
    """Run the check, or the restore with `--restore`.

    Args:
        argv: Command-line arguments.

    Returns:
        The process exit code.
    """
    branch, cause = read_current_branch()
    if branch is None:
        print(cause)
        return 1
    restoring = "--restore" in argv
    if is_regeneration_branch(branch) and not restoring:
        return check_regeneration_branch()
    base, cause = read_base_commit()
    if base is None:
        print(cause)
        return 1
    try:
        if restoring:
            for path in restore_derived_parts(base):
                print(f"Restored the derived parts of {path}")
            return 0
        return report_edited_parts(branch, find_edited_parts(base))
    except GitFailure as failure:
        print(f"cannot read the base commit {base}: {failure}")
        return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
