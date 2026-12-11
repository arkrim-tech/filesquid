# FileSquid MVP: orchestrator hand-over, 2026-12-10

Prepared by the orchestrator chat `session_014S4KqMWUc1jBcBrxm8be5d` (opened 2026-11-11) for the global implementation-plan agent and the next orchestrator chat. State was read live from GitHub at 2026-12-10T23:40Z. Treat it as a snapshot: re-check before acting.

The owner has approved every recommendation in sections 4 and 5 (2026-12-10). Each one that changes a requirement, the plan or a rule must be recorded verbatim in its owning document in a docs PR, as `.agents/agents/filesquid-orchestrator.md` "Owner decisions" requires. Owner approval wording to cite: "assuming I approve all your recommendations" (owner, 2026-12-10).

**Superseded in part, 2026-12-10.** After this hand-over was written the owner cut the MVP and set the release roadmap ([implementation plan, release sequence](./implementation-plan.md#release-sequence-assumptions-do-not-reorder)). Where this file differs from the plan or from [pr-review-loop.md](../.agents/rules/pr-review-loop.md), they win. The sections below are kept as written. Three points no longer hold:

- **New rows (section 4, decision 5, and section 6, step 6):** only the `wasm32` build (API-F2.35) and the flaky desktop test fixes (DE-F3.5, DE-F3.6) are MVP work. The copy-cancel cleanup (IO-1.8) and the coverage row (Task FS-2.11) are Release 0.2.0 work, and so are the queued rows API-F2.22, API-F2.23, API-F2.24, API-F2.25, API-F2.33, UI-F2.17, UI-F2.20 and UI-F2.22 (Task FS-2.10). Do not dispatch them before the MVP gate, Task FS-3.9. API-F2.32, narrowed to the create-collection route, stays MVP work.
- **Merging (section 4, decision 7, and section 6, steps 4 and 5):** #185 (UI-F3.4), #186 (API-F2.27), #187 (API-F2.26) and #189 (API-F2.31) are Release 0.2.0 rows. Each finishes its review loop and is left for the owner to merge. An agent does not merge them ([pr-review-loop.md](../.agents/rules/pr-review-loop.md), "Current milestone", rule 2).
- **Push rule (section 5):** on a branch with an open pull request, push one batch per review round ([pr-review-loop.md](../.agents/rules/pr-review-loop.md), step 4), because every push costs a review. The hourly work-in-progress push is for a branch that has no open pull request yet.

## 1. Milestone and repository state

- Milestone: FileSquid MVP (macOS desktop), gate Task FS-3.9 (`.agents/rules/pr-review-loop.md`, "Current milestone"). Unchanged.
- `main` head: `b3f01c7` (docs: refresh the agent knowledge base). API contract on `main`: **0.37.0**.
- Task PRs merged by the previous orchestrator chat (6 of its budget of 8):

  | PR | Task |
  |---|---|
  | #177 | UI-F2.16 close-out; ticked Task FS-2.9 |
  | #179 | Records the owner's FS-2.9 tick decision |
  | #181 | UI-F2.19 preview top bar and zoom chip |
  | #184 | Records the three UI-F2.19 owner decisions |
  | #178 | UI-F2.21 Monitor link and route by role |
  | #180 | API-F2.30 configurable expiry interval (contract 0.37.0) |

- Owner merges since: #176, #191 (reviewer-neutral review loop), #193 (`.coderabbit.yaml`), plus docs and README commits up to `b3f01c7`.
- Unverified signal: two of the owner's own sessions (2026-11-22), titled "Check desktop import scenarios failing on main", report desktop import scenarios and a docs gate failing on `main`. Whether `main` passes `FULL=1 bash scripts/pre-commit.sh` today is **not known**. Establish it first (section 6, step 2).

## 2. Reviewer change (owner, 2026-12-10)

- **CodeRabbit is removed.** Cubic is the reviewer again. The owner's words: "Code Rabbit has been removed, we're back to using Cubic".
- `.agents/rules/pr-reviewers.md` still lists CodeRabbit and GitHub Copilot as required reviewers. `.coderabbit.yaml` is still on `main`. The CodeRabbit app still posted a check run on #182 today. Only the owner edits `pr-reviewers.md` (that file's own rule). Section 7 has a drafted Cubic section for it.
- Recommendation (approved): Cubic is the only reviewer "Required before merge". GitHub Copilot code review is turned off (the "CoPilot Code Review" ruleset), so each push costs one review and each round has one set of findings. Remove `.coderabbit.yaml`, and uninstall or deselect the CodeRabbit app.

### Why Cubic does not review automatically now

- On #182, Cubic reviewed only after the owner commented `@cubic-dev-ai review` (2026-12-10T23:29Z). It then posted a review of the head `8b4260e` with "17 issues found" (3 P1, 6 P2, 8 P3), and the check run "cubic · AI code reviewer" completed.
- Cubic's last automatic reviews on this repository (#166, #169, 2026-10-31 to 2026-11-01) already carried "Heads up: you've reached your flex budget".
- Cubic's documentation (read 2026-12-10):
  - It "automatically starts reviewing new pull requests in your selected repositories" ([quickstart](https://docs.cubic.dev/ai-review/quickstart.md)).
  - Pushes are reviewed when "Review incremental commits" is on, in YAML `reviews.incremental_commits`, default true ([AI review settings](https://docs.cubic.dev/ai-review/ai-review-settings.md), [cubic.yaml](https://docs.cubic.dev/configure/cubic-yaml.md)).
  - At the plan's limit, "new GitHub PR AI reviews pause until the next reset or until you add more capacity" ([usage](https://docs.cubic.dev/account/ai-review-usage.md)).
  - "The free plan includes 20 AI reviews per month, shared across repositories" ([subscription](https://docs.cubic.dev/account/subscription.md)).
  - Drafts are not reviewed by default, and PRs opened by bots are not reviewed unless an admin enables it.

### Owner steps to make Cubic review every open and every push

1. **Repository selected:** in cubic.dev Settings, AI review section, pick `arkrim-tech/filesquid` (or "All repositories") and make sure AI review is on for it.
2. **Incremental commits:** in the same section, turn "Review incremental commits" on. This is what reviews every push to an open PR.
3. **Capacity:** check Usage. The free plan's 20 reviews a month cannot carry this workflow: seven open PRs, each needing several rounds, plus new PRs. Raise the plan or flex budget, or reviews will pause again.
4. **Optional, versioned:** a repository `cubic.yaml` takes precedence over the dashboard. Only add one after reading the [cubic.yaml reference](https://docs.cubic.dev/configure/cubic-yaml.md); the two documented keys this needs are `reviews.enabled: true` and `reviews.incremental_commits: true`. As a root config file it would go through a PR the owner merges.
5. **Verify:** push one commit to #188 (any pending fix). Within a few minutes, without a comment, a `cubic-dev-ai[bot]` review whose `commit_id` is the new head should appear, with the "cubic · AI code reviewer" check run.

## 3. Open task PRs and what each still needs

Contract order is fixed and still valid: #186 0.38.0, #183 0.39.0, #187 0.40.0, #189 0.41.0. Merge in the order below, so no re-bump is needed while `main` stays at 0.37.0.

All seven were last pushed on 2026-11-22 (merges of `main` after #193), then reviewed by CodeRabbit and Copilot. **None of those findings has been answered.** Unresolved threads at 2026-12-10, with Cubic's 17 new findings on #182 on top:

| Order | PR | Task | Lane (session) | Open threads | Key open findings |
|---|---|---|---|---|---|
| 1 | #188 | Test-harness fix (perf 404s, flaky provenance spec); unblocks #185's perf rerun | local UI worker (gone; re-dispatch as a worktree worker) | 3 | Walkthrough raw output, one comment grammar |
| 2 | #186 | API-F2.27 self-scoped journal; closes Task FS-2.4 | `api-journal` `session_014S4KqPGBBan61EvmEMVPRY` | 4 | Own entries about objects the caller can no longer read (decision 4.4); PR text says 0.37.0 but contract is 0.38.0; walkthrough claims a README change that is not there |
| 3 | #183 | API-F2.21 row facts, Recent view, destinations | `api-views` `session_014S4KqMa9rfqugXSq3nZ4Nx` | 4 | Recent view's readability check for files with no home collection; collection-move attribution |
| 4 | #187 | API-F2.26 streamed copies | `api-copies` `session_014S4KqQFBBn381YaAVbiuEs` | 10 | Staging cleanup not tied to the attempt (races a same-operation retry); FsBackend `head` hashes the whole file; SRS cleanup wording conflict; fixtures treat unreadable dirs as empty |
| 5 | #189 | API-F2.31 folder and volume names | `api-library` `session_014S4KqLvi6AyNZv3zXXtdZS` | 5 | Plan names the wrong host port; fixtures outside the workspace; PR text version mismatch |
| 6 | #185 | UI-F3.4 virtualised navigation tree | local UI worker (gone; re-dispatch) | 6 | A stale read can overwrite newer state; a Major perf-spec finding; then the full perf rerun after #188, including both `70-load` tests |
| 7 | #182 | DE-F3.1 macOS DMG and overlay; stays unticked until the owner's macOS run | `desktop` `session_014S4KqPaocQV7yrdg5DpTtM` | 34 (CodeRabbit 11, Copilot 2, Cubic's new ones) | **The DMG bundles no libvips** (decision 4.3); the inventory script fails on macOS Bash 3.2; Cubic's 3 P1 |

Findings repeated on almost every PR: "include the required coverage report" (decision 4.2), and excerpts where the walkthrough rule asks for raw output.

Under the new reviewer, each PR first needs a Cubic review of its head. Every open finding from earlier reviewers (CodeRabbit, Copilot, the AI PR Agent) is still answered once, then its thread is resolved, because the merge condition is "no reviewer thread is unresolved".

## 4. Decisions approved by the owner (2026-12-10)

1. **Reviewers:** Cubic only, as section 2. The owner updates `pr-reviewers.md` (draft in section 7), turns Copilot code review off, and removes CodeRabbit.
2. **Coverage:**
   - Add a tooling row, "Coverage reports in the hook": Vitest coverage for `@filesquid/ui` and a Cargo coverage report for the Rust crates. The tools must be checked against the ADRs (`adr-verification.md`) and `npm info` / crates.io before they are proposed.
   - Coverage reports go to each workspace's `tests/` directory (`artifact-isolation.md`).
   - The seven in-flight PRs answer the coverage finding by naming that row, with no coverage figure. Later PRs include the report.
3. **#182 libvips:** bundle libvips and its loaders in the DMG, as Task FS-3.1's own description already requires ("The DMG bundles the libvips workers of Task 0.5"). DE-F3.1 is extended to do it. The ADR 011 licence and patent review covers the bundled inventory before distribution.
4. **#186 scope:** keep API-S-031 as written.
   - The self-scoped route answers the caller's own entries with opaque IDs only, and resolves names only for files the caller may still read.
   - The lane checks that the code withholds names for unreadable files: it fixes the code if not, and otherwise answers the finding with that reasoning.
5. **New MVP plan rows**, all inside phase F2 or F3 scope:
   - `IO-`: abort or sweep the unfinished multipart upload of a copy cancelled mid-stream, with a cancellation test. It closes API-S-011's "a failed attempt MUST clear what it staged" for S3-style storage.
   - `API-`: restore the `wasm32-unknown-unknown` build of `filesquid-api` (API-S-010), and add a wasm32 check to the hook. The hook change is under `scripts/`, so the owner merges it.
   - `DE-` (test fix): the flaky desktop test `a_failed_file_keeps_its_code_and_is_retried_alone_after_a_restart` (1 failure in a FULL run; 4 of 5 alone).
6. **API-F2.30 bounds:** 5 to 1,440 minutes is confirmed. Remove the "proposal" marking in the API-F2.30 row and API-S-019.
7. **Merging:** agents merge inside the milestone once every merge condition of `pr-review-loop.md` holds (the 2026-10-17 permission, kept by the rules merged 2026-11-22). The owner still merges anything that changes `.agents/`, `AGENTS.md`, gate scripts or an ADR.
8. **DE-F3.1:** the owner runs the macOS steps listed in the PR's walkthrough. The row stays unticked until that passes.

## 5. Process recommendations (approved)

- **Concurrency:** at most 5 workers at once. On 2026-11-11, nine workers plus the orchestrator used up the account's five-hour usage limit in about 2 h 15 min.
- **Push rule:** every worker pushes work in progress at least hourly. Each review round is one batched push, because every push costs a Cubic review.
- **Check-ins:** the orchestrator's `send_later` check-ins arrive late. Write each as "re-check live state and act". Stop scheduling them while nothing can move without the owner.
- **GitHub access:** GraphQL is refused in these sessions. Resolve threads with `gh api repos/arkrim-tech/filesquid/pulls/<n>/ccr/comments/<id>/resolve`, and read thread state with `.../pulls/<n>/ccr/review_threads`.
- **Lane models:** lanes were opened on fable-5-2. Their later turns ran on Opus 5.5 after the session model changed. Keep each lane on one model.

## 6. Order of work for the next orchestrator chat

1. **Owner:** finish section 2's Cubic steps, update `pr-reviewers.md`, and merge `cubic.yaml` if wanted.
2. **Check `main`:** one lane runs `FULL=1 bash scripts/pre-commit.sh` on a clean `origin/main` and reports the summary line. If it fails, fixing `main` comes before everything else.
3. **Docs PR:** record decisions 4.2 to 4.6 in the plan, the SRS and the checklist. That means the three new rows, the coverage row, the API-F2.30 bounds, the DE-F3.1 scope and the API-S-031 note. This is an owner-merge PR only if it touches `.agents/`.
4. **Fix rounds, in merge order** (#188, #186, #183, #187, #189, #185, #182), at most 5 at once. Each worker:
   - merges `main`;
   - waits for or requests Cubic's review of the head;
   - answers every open finding from every reviewer, once;
   - pushes one batched round, with `FULL=1` on Rust heads.

   #185 reruns the full performance suite after #188 merges.
5. **Merge** each PR as soon as it meets the merge conditions. After each merge, send each other open PR one "merge origin/main" notice.
6. **Then dispatch** the queued rows and the new rows:
   - `api-library`: API-F2.32, then API-F2.22
   - `api-journal`: API-F2.33, with the owner's 2026-11-11 confirmation: "yes confirmed on API-F2.33, dispatch it that way"
   - `api-copies`: API-F2.23, API-F2.25, API-F2.24
   - UI, after #183: UI-F2.20, UI-F2.17, UI-F2.22
   - the coverage row
   - the IO cancel-cleanup row
   - the wasm32 row
   - the flaky-test row
7. **Owner, on a Mac:** DE-F3.1's macOS run, DE-F3.2, then the gate FS-3.9.

## 7. Draft Cubic section for `.agents/rules/pr-reviewers.md` (owner to edit and merge)

Every line marked "observed" was seen on this repository. Check the rest against Cubic's documentation before relying on it.

- **Account:** `cubic-dev-ai[bot]`, a GitHub App.
- **Starts:** each new pull request in a selected repository, and each push when "Review incremental commits" is on. Drafts and bot-authored PRs are not reviewed by default.
- **Reviewed the head commit:** a `cubic-dev-ai[bot]` review whose `commit_id` equals the head SHA, and whose body is a summary. Two forms were observed:
  - "**N issues found** across M files" (2026-12-10, #182);
  - "**All reported issues were addressed** across M files (changes from recent commits)" (2026-10-31, #166).

  The check run "cubic · AI code reviewer" also completes (observed), but it does not count by itself.
- **Request a review:**
  - `@cubic-dev-ai incremental review` (changes since the last review);
  - `@cubic-dev-ai review this PR` (full review), as [interactive comments](https://docs.cubic.dev/ai-review/interactive-comments.md) documents. It answers "I have started the AI code review" (observed).
- **Findings:** inline review threads with priority labels P1 to P3, repeated in a "Prompt for AI agents (unresolved issues)" block in the review body (observed).
- **Never use:** `@cubic-dev-ai fix this issue in this branch` and "open a fix PR". Fixes are the lane's job, under TDD.
- **Limits:**
  - Reviews pause at the plan's monthly or flex budget. A review body can carry "Heads up: you've reached your flex budget" (observed).
  - At most 200 files and 50,000 changed lines per review.

## 8. Live sessions

| Lane | Session | Last task | Queue |
|---|---|---|---|
| `api-library` | `session_014S4KqLvi6AyNZv3zXXtdZS` | #189 API-F2.31 | API-F2.32, API-F2.22 |
| `api-journal` | `session_014S4KqPGBBan61EvmEMVPRY` | #186 API-F2.27 | API-F2.33 |
| `api-copies` | `session_014S4KqQFBBn381YaAVbiuEs` | #187 API-F2.26 | API-F2.23, API-F2.25, API-F2.24 |
| `api-views` | `session_014S4KqMa9rfqugXSq3nZ4Nx` | #183 API-F2.21 | none (retire after #183) |
| `desktop` | `session_014S4KqPaocQV7yrdg5DpTtM` | #182 DE-F3.1 | none until the libvips extension |

- All five lanes have been idle since 2026-11-14. Their containers may have been reclaimed, but every branch is pushed.
- The two local UI worktree workers (#185, #188) belong to the old orchestrator chat. A new chat re-dispatches them as fresh worktree workers on the same branches.
