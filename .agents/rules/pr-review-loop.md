---
trigger: always_on
description: Run every agent pull request through the external review loop until every active reviewer has no further comments, then merge it into main.
copyright: Pieter Van Garderen (2026)
license: CC-BY
---

# Pull Request Review Loop

**Purpose:** This rule enforces the PR Review Mandate in `AGENTS.md`. Pull requests are reviewed by the external reviewers listed in [pr-reviewers.md](./pr-reviewers.md). That file names each active reviewer and gives its account, its signals and its commands. This rule names no reviewer: when the owner changes reviewers, only that file and the reviewer's own configuration change. Reviewers run from no workflow file, so there is still no hosted workflow ([local-verification.md](./local-verification.md)). The owner has granted agents permission (2026-10-17) to merge their own pull requests into `main` once this loop is finished, for tasks inside the current milestone only.

## Owner decision, 2026-11-14

Verbatim: "We're abadoning PR Agent for code reviews and switching to Code Rabbit. Code Rabbit is now configured for all new PRs. I will follow-up manually to ensure the existing PRs also get a CodeRabbit review first. Your own rules and instructions should include waiting for a PR code review comments from the Agent and fixing any issues or comments as many times as necessary until the Agent has no further comments and the PR is read for human review to merge."

- It amends the removal of the AI PR Agent workflow earlier the same day: there is again an external reviewer, and agents wait for it.
- Which reviewers are active has changed since and is recorded in [pr-reviewers.md](./pr-reviewers.md). What this decision asks of the loop applies to every active reviewer.
- A pull request that was already open when a reviewer became active waits for the owner to start that reviewer's first review. Do not request it yourself, and do not merge the pull request, until that reviewer has reviewed it once; then run the loop below. The [2026-12-11 decision](#owner-decision-2026-12-11) below makes one exception.

## Owner decision, 2026-12-11

Verbatim: "for pull requests that were already open before Cubic became the active reviewer (#183, #185, #186, #187, #188, #189), I authorise you to start Cubic's first review yourself, overriding the "waits for the owner to start that reviewer's first review" rule of pr-review-loop.md for these PRs only. Have each PR's worker do it as the first step of its first round: merge origin/main and push; wait up to 15 minutes for Cubic to review the new head on its own; only if it has not, comment `@cubic-dev-ai review this PR` alone on its line, once per PR."

- It is an exception to the third bullet of the 2026-11-14 decision above, for pull requests 183, 185, 186, 187, 188 and 189 only. Any other pull request that was open before a reviewer became active still waits for the owner to start that reviewer's first review. For the six pull requests, this decision takes precedence wherever that bullet is restated, the role files in [`.agents/agents/`](../agents/README.md) included.
- The procedure is the first step of the pull request's first round. Its worker merges `origin/main` into the branch and pushes. It waits up to 15 minutes for the reviewer to review the new head commit on its own. Only if no review has arrived does it post the full-review request quoted above, alone on its line, once per pull request. The requests are made in the orchestrator's priority order, not all at once, because each review is metered ([pr-reviewers.md](./pr-reviewers.md), "Limits"). The orchestrator keeps that order: a worker begins this step only when the orchestrator dispatches it for its pull request. The pull request is not merged until that first review exists; then the loop below runs.
- Pull request 182 already had the reviewer's first review on 2026-12-10 and needs no first request.
- For these pull requests the 60 minutes of the [Bound](#bound) run from that first push.

## Current milestone

Only the owner edits this section. It is updated after the owner's manual testing review of the previous milestone, to open the next development phase.

| Field | Value |
|---|---|
| Milestone | FileSquid MVP, cut down (macOS desktop, unsigned early-access DMG with libvips bundled; [ADR 035](../../resources/architecture/035-macos-first-desktop-mvp.md)) |
| Scope | The 27 tasks in the "MVP" section of [resources/implementation-plan-checklist.md](../../resources/implementation-plan-checklist.md). That section is the list: a task is in scope only if it is there. Open work is Tasks FS-2.4, FS-2.5, FS-2.8, FS-3.1 and FS-3.9 |
| Not in scope | Tasks FS-2.10, FS-2.11 and FS-3.4, which moved to Release 0.2.0, and every module row marked "moved to Task FS-2.10" |
| Gate task | **Task FS-3.9: FileSquid MVP gate (macOS desktop)**. It no longer depends on Task FS-3.4 |
| Opened | 2026-10-17. Scope cut on 2026-12-10 (owner decision, recorded in the release sequence of [resources/implementation-plan.md](../../resources/implementation-plan.md)) |

The milestones below follow in this order. None is open. Each opens only when the owner moves it into the table above.

| Order | Milestone | Scope | Gate task | Starts after |
|---|---|---|---|---|
| 1 | Release 0.2.0: the rows deferred from the MVP and the first encrypted backup (three devices back up, sync and restore; three stores of one deployment stand in for three geographies; no accounts, no billing, unsigned) | Tasks FS-2.10, FS-2.11, FS-3.4, FS-4.1, 0.6, 5.1, 5.2 and FS-4.3 | **Task FS-4.3** | Task FS-3.9 and the owner's manual testing review |
| 2 | Release 0.3.0: Ubuntu (GNOME) and Windows desktop releases, unsigned, with no updater | Task FS-3.11 | **Task FS-3.11** | Task FS-4.3. Release 0.3.0 MUST NOT start while Task FS-4.3 is open |
| 3 | Release 0.4.0: the browser commit protocol, accounts and billing, hosted preservation in at least three geographies | Tasks 0.11, 5.3, 5.4, 5.5 and FS-4.2 | **Task FS-4.2** | Task FS-3.11 |

Signing and the rest of phase F3R (Task FS-3.5) follow Task FS-4.2.

1. **Inside the milestone:** agents MAY pick up, implement and self-merge tasks in the scope above, in the plan's dependency order.
2. **Outside the milestone:** agents MUST NOT start a task outside the scope (for example a Release 0.2.0 task, or phase F3R, F4 or I1) on their own. If the owner explicitly asks for one, run the loop below but do not merge; leave the PR for the owner. A pull request that was open on 2026-12-10 for a row that has since moved to Release 0.2.0 is outside the scope: finish its review loop and leave the merge to the owner.
3. **Stop at the gate:** after the gate task's PR is merged, stop. Do not start another task. Report to the owner that the milestone is complete and ready for manual testing review, with links to the gate evidence and any open gaps.
4. **Next milestone:** work resumes only after the owner replaces the table above with the next milestone's scope and gate task.

## The loop

1. **Open the PR.** When a task is complete and the head-commit hook run required by its scope passes (`FULL=1 bash scripts/pre-commit.sh`, summary line `Test scope: full`, when the PR's change scope is `full` or includes `rust:`; a passing ordinary `bash scripts/pre-commit.sh` when it is `docs` or npm-only; see [local-verification.md](./local-verification.md#change-aware-test-scope)), push the task branch and open a pull request against `main`. Follow [pr-documentation-update.md](./pr-documentation-update.md) first.
2. **Wait for every required reviewer's review of the head commit.** A reviewer is required when [pr-reviewers.md](./pr-reviewers.md) marks it "Required before merge"; findings from any other active reviewer are answered in step 3, but nothing waits for them. Each reviewer starts its reviews as the "Starts" entry of its section in [pr-reviewers.md](./pr-reviewers.md) says. After each push, poll the PR over REST:
   - `gh api --paginate repos/<owner>/<repo>/pulls/<n>/reviews`: reviews by each reviewer's account. Each names the commit it reviewed in `commit_id`, and its body can carry findings that have no thread.
   - `gh api --paginate repos/<owner>/<repo>/pulls/<n>/comments`: the reviewers' inline comments and their replies on threads.
   - `gh api --paginate repos/<owner>/<repo>/issues/<n>/comments`: the reviewers' summary comments and status notes.

   These list endpoints return 30 items per page by default, so always pass `--paginate`. They do not show whether a review thread is resolved: read each thread's `isResolved` from the paginated GraphQL `reviewThreads` of the pull request when GraphQL is available, or from the thread listing the agent's environment provides where GraphQL is refused. A reply on a thread is not proof that it is resolved.
   - `gh api repos/<owner>/<repo>/pulls/<n>`: `mergeable_state`. When it is `dirty`, merge `main` into the branch straight away; that is a push, so the round starts again.

   Poll at most once every 5 minutes and at most 24 polls per round, from a background loop or a monitor tool, never a foreground `sleep`. Agents MUST NOT subscribe to PR activity or create scheduled triggers, wake-ups or check-ins for the loop (owner decision, 2026-10-18).
   - A reviewer has reviewed the head commit when the "Reviewed the head commit" entry of its section holds. A completed check run or commit status never counts by itself.
   - If a required reviewer has not done so 15 minutes after the push, use the "Request a review" entry of its section, once per head commit and per reviewer. A request that the reviewer answers with a stated limit, for example a rate limit, does not use up that one request: wait as its "Limits" entry says, then request again. These retries stay inside the 24-poll cap of the round.
3. **Fix every reviewer comment.** Every finding from every active reviewer counts: inline comments, findings that sit in a review body with no thread, and any reviewer reply on a thread that asks for more. For each:
   - Fix it in code or documentation, following every other rule in `.agents/rules/` (TDD, lint, docs, links).
   - If the finding is wrong, answer it with the reasoning and evidence. Never dismiss a finding silently.
   - Each thread gets exactly one reply. For a finding you fix, that reply names the fix commit and is posted after the push in step 4. For a finding you answer without a fix, it is the reasoning, posted now. Resolve the thread with the host's review API, only after its reply. When GraphQL is available, use the `resolveReviewThread` mutation. GitHub documents no REST route for this, so where GraphQL is refused use the thread-resolution route or tool the agent's environment provides; if it provides none, ask the owner to resolve the thread in the GitHub UI. If the reviewer answers that reply with a new request or question, that is a new finding and gets one reply of its own.
   - Findings with no thread get one PR comment per review that answers each of them by name, with the fix commit or the reasoning. Post it once that round's fixes are pushed, or immediately when the round has no fixes to push.
   - When two reviewers raise the same finding, fix it once and reply on each thread. When two reviewers ask for opposite changes, do not pick one silently: answer both with the reasoning, and ask the owner when the choice changes behaviour.
   - If you disagree with a security finding, leave its thread open (or, for one with no thread, say so in the PR comment) and ask the owner.

   Human review comments are handled the same way.
4. **Push the fixes.** Merge the base branch first and put fix commits last, so the pushed head is a non-merge commit that the reviewer reviews. (Owner decision, 2026-12-11, verbatim: "Add to step 4 of pr-review-loop.md: "Merge the base branch first and put fix commits last, so the pushed head is a non-merge commit that the reviewer reviews."") Then rerun `bash scripts/pre-commit.sh` (its change-aware scope is enough for a fix commit; the merge conditions below still require the scope's head-commit run, `FULL=1` for a `full` or `rust:` scope, before merge), commit with Conventional Commits, and push to the same branch. Push a round's fixes for all reviewers together: every active reviewer reviews each push, and reviews are metered ([pr-reviewers.md](./pr-reviewers.md), "Limits"). Then reply on each thread you fixed, naming the commit, and resolve it.
5. **Repeat** steps 2 to 4, for at most 10 review rounds ([Bound](#bound)), until every required reviewer has reviewed the head commit, as step 2 defines it, no reviewer has further comments, and no reviewer thread is unresolved. The PR is then ready for human review to merge.

A reviewer **has no further comments** when no finding from any of its reviews of the pull request, or from its replies, is still open. That includes a finding with no thread from a review of an earlier head commit: it stays open until it is answered in the PR comment of step 3. A finding is closed when its one reply names the fix commit or gives the reasoning (for a finding with no thread, when the PR comment of step 3 does) and its thread, if any, is resolved. A disputed security finding stays open until the owner settles it, with or without a thread. A finding fixed in code needs a new commit, so a new head and a new review by every required reviewer; a reviewer that is not required may review it too, and its findings are answered. A finding answered without a code change needs no further commit or review.

A reviewer is **required** when [pr-reviewers.md](./pr-reviewers.md) marks it "Required before merge". Findings from a reviewer that is not required are still answered, but the loop does not wait for that reviewer.

## Merge conditions

Merge the PR into `main` only when all of these are true:

- Every required reviewer has reviewed the head commit, as step 2 defines it, no active reviewer has further comments, and no reviewer thread is unresolved. A disputed security finding left open for the owner, with or without a thread, blocks the merge until the owner settles it.
- The hook passed on the current head commit with the run its scope requires: `FULL=1 bash scripts/pre-commit.sh`, summary line `Test scope: full`, when the PR's change scope (`scripts/changed_scope.sh` against `origin/main`) is `full` or includes `rust:`; otherwise a passing ordinary `bash scripts/pre-commit.sh`, summary line `Test scope: <scope>`.
- The PR has no merge conflict with `main`. Resolve a conflict by merging `main` into the branch, then return to step 2.
- No human reviewer has requested changes that are still open.

These conditions hold whoever merges. Whether an agent may merge, or leaves the PR for the owner, follows the permission in the Purpose and the "Current milestone" section above.

Use a merge commit (the repository's existing convention), then delete the task branch on the remote if it is not the agent's assigned session branch. If the host refuses the deletion, leave the branch and do not retry.

## Bound

The loop is capped at **10 review rounds** per PR (`AGENTS.md` §22). Owner decision, 2026-11-14, verbatim: "add back your 10 review loop maximum rather than my "as many times as necessary"". It amends "as many times as necessary" in the decision quoted above. A round is one batch of findings from the active reviewers and the agent's fixes or answers to it. A batch that arrives as follow-up requests or questions on answered threads counts as a round even when the head commit does not change. The loop stops in these cases. Do not merge; report to the owner what is still open and why.

- A reviewer still has an open finding after the tenth round.
- The same finding returns three times after being fixed.
- A required reviewer has not reviewed the head commit 60 minutes after a push, review requests included. Time spent waiting out a limit that the reviewer itself stated does not count toward the 60 minutes; the 24-poll cap below still applies. The 60 minutes run from the push, or, for a PR that waited for the owner to start a reviewer's first review, from the moment the owner started that review if that is later. While a PR is still waiting for the owner to start it, report the PR as waiting. For the pull requests of the [2026-12-11 decision](#owner-decision-2026-12-11), the 60 minutes run from the first push that decision describes.
- The 24-poll cap of a round is reached without a review of the head commit by every required reviewer.

## MUST NOT

- Merge with an unanswered reviewer comment, an unresolved reviewer or human thread, a failing pre-commit hook, or before every required reviewer has reviewed the head commit.
- End the loop with an action a reviewer's "Never use" entry lists. Each finding gets its own answer.
- Add a hosted workflow, or add or change a reviewer's configuration, a repository ruleset or [pr-reviewers.md](./pr-reviewers.md), unless the owner asks.
- Commit or push directly to `main` unless the user prompt explicitly says to. The PR merge is the only way agent work reaches `main` ([task-workflow.md](./task-workflow.md)).
- Weaken a verifier, skip a test, or bypass the hook with `--no-verify` to end the loop ([local-verification.md](./local-verification.md)).
