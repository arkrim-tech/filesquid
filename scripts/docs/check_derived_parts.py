#!/usr/bin/env python3
"""Check that a branch leaves the derived parts of the plan and checklist alone.

Purpose:
    The MVP progress block, its bar (`resources/assets/mvp-progress.svg`), the
    `(N of M done)` count under `## MVP`, the plan's phase hours table and its
    `Total Estimated Time` bullet are derived from the task rows
    (`derived_parts.py`). A task branch changes rows only. This check compares
    the working tree with the commit the branch shares with `origin/main` and
    fails when a derived part differs, so two open pull requests no longer
    conflict on lines that neither of them owns.

    A regeneration branch, named `docs/progress-<anything>`, is the one place
    that redraws them. On it this check runs
    `update_mvp_progress.py --check` instead: every derived part must match
    the rows.

Usage (from the repository root; `scripts/verify_docs.sh` runs the first form):
    python3 scripts/docs/check_derived_parts.py            # check
    python3 scripts/docs/check_derived_parts.py --restore  # put the base's derived parts back

Returns:
    Exit code 0 when the check passes or the restore was written, 1 when a
    derived part was edited, is stale on a regeneration branch, or git could
    not answer. Each problem is printed with the command that fixes it.
"""
import fnmatch
import pathlib
import subprocess
import sys

import derived_parts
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


def read_base_file(base: str, path: str) -> str:
    """Return a file's text at the base commit, or "" when it did not exist there."""
    out, _cause = run_git("show", f"{base}:{path}")
    return out if out is not None else ""


def read_work_file(path: str) -> str:
    """Return a file's text in the working tree, or "" when it does not exist."""
    target = ROOT / path
    return target.read_bytes().decode("utf-8") if target.exists() else ""


def write_work_file(path: str, text: str):
    """Write a file of the working tree as UTF-8 without newline translation."""
    (ROOT / path).write_bytes(text.encode("utf-8"))


def find_edited_parts(base: str) -> list:
    """Return the name of every derived part the working tree changed since `base`."""
    edited = derived_parts.changed_checklist_parts(read_base_file(base, CHECKLIST), read_work_file(CHECKLIST))
    edited += derived_parts.changed_plan_parts(read_base_file(base, PLAN), read_work_file(PLAN))
    if read_base_file(base, SVG) != read_work_file(SVG):
        edited.append(f"the progress bar {SVG}")
    return edited


def restore_derived_parts(base: str) -> list:
    """Write the base's derived parts back into the working tree, keeping the rows.

    Args:
        base: The commit the branch shares with `origin/main`.

    Returns:
        The paths that were rewritten.
    """
    wanted = {
        CHECKLIST: derived_parts.restore_checklist(read_work_file(CHECKLIST), read_base_file(base, CHECKLIST)),
        PLAN: derived_parts.restore_plan(read_work_file(PLAN), read_base_file(base, PLAN)),
        SVG: read_base_file(base, SVG) or read_work_file(SVG),
    }
    written = [path for path, text in wanted.items() if text != read_work_file(path)]
    for path in written:
        write_work_file(path, wanted[path])
    return written


def report_edited_parts(branch: str, edited: list) -> int:
    """Print the edited derived parts with the fix, and return the exit code."""
    if not edited:
        return 0
    print(f"Branch '{branch}' changes parts that are derived from the task rows:")
    for name in edited:
        print(f"  - {name}")
    print(f"A task branch changes its own rows only. Put them back with: {RESTORE_COMMAND}")
    print(f"They are redrawn on a regeneration branch ({REGENERATION_BRANCHES.replace('?*', '<date>')}) with: {REGENERATE_COMMAND}")
    return 1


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
        return progress.main(["--check"])
    base, cause = read_base_commit()
    if base is None:
        print(cause)
        return 1
    if restoring:
        for path in restore_derived_parts(base):
            print(f"Restored the derived parts of {path}")
        return 0
    return report_edited_parts(branch, find_edited_parts(base))


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
