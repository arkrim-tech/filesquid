# Task docs/cubic-required-before-merge: Walkthrough

Branch `docs/cubic-required-before-merge`. One rule file changed; no source, contract or test changed.

## What changed

Owner decision, 2026-12-11, verbatim: "change Cubic to Required before merge Yes in a small PR".

In the "Active reviewers" table of [pr-reviewers.md](../../.agents/rules/pr-reviewers.md), Cubic's "Required before merge" cell is now "Yes. Since 2026-12-11.", and the decision is recorded below the table. Until now no reviewer was required, so the loop in [pr-review-loop.md](../../.agents/rules/pr-review-loop.md) waited for no review before a merge. It now waits for Cubic's review of the head commit, and an open Cubic finding blocks the merge.

Nothing else in the file changed. CodeRabbit and GitHub Copilot code review stay not active.

## Validation

`bash scripts/pre-commit.sh` on the staged change. The scope is full because two untracked files of the owner's sit in the checkout root; they are not part of this change:

```text
✅ Lint and test validation passed (test scope: full).
========================================
✅ All Pre-Commit Hooks Passed! Test scope: full (425s)
========================================
```
