# FileSquid MVP: orchestrator hand-over, 2026-12-11

Prepared by the orchestrator chat `session_014S4KqNCAod6UAj5fSSw4Ak` (opened 2026-12-11T03:59Z) for the next orchestrator chat. State was read live from GitHub at 2026-12-11T19:12Z. Treat it as a snapshot: re-check before acting. It replaces the hand-over of 2026-12-10, which stays in this file's git history.

Where this file differs from [the implementation plan](./implementation-plan.md) or from [pr-review-loop.md](../.agents/rules/pr-review-loop.md) and [pr-reviewers.md](../.agents/rules/pr-reviewers.md) on `main`, they win.

Section 6 lists the open questions with a recommended answer each. **None of those recommendations is approved yet.** The next chat acts on one only after the owner approves it, and records each approved answer verbatim in its owning document, as [the orchestrator role](../.agents/agents/filesquid-orchestrator.md) requires.

## 1. Milestone and repository state

- Milestone: FileSquid MVP, cut down (macOS desktop), gate Task FS-3.9 ([pr-review-loop.md](../.agents/rules/pr-review-loop.md), "Current milestone"). Unchanged.
- `main` head: `dc95253` (merge of #183). API contract on `main`: **0.43.0**.
- MVP progress: 23 of 27 tasks ticked. Open: Task FS-2.4, Task FS-2.5, Task FS-3.1, Task FS-3.9.
- The previous chat reached its budget of 8 merged pull requests and stopped on that condition. The gate is **not** ready (section 4).

### Merged by the previous chat (8 of 8)

| PR | Task | Worker | Cubic rounds and findings |
|---|---|---|---|
| #199 | Fix for a time-dependent test on `main` (`writer.rs`) | api-journal lane | 1 round, 0 findings |
| #198 | DE-F3.6 | api-views lane | 3 rounds: 2, 1, 0 |
| #188 | UI test-harness fix | UI sub-agent | 4 findings fixed, then clean |
| #200 | DE-F3.5 | api-library lane | 5 findings, then clean |
| #202 | API-F2.32 (contract 0.42.0) | api-journal lane | 4, 1, then clean |
| #203 | Task FS-2.8 close-out | docs sub-agent | 1 finding, then clean |
| #204 | API-F2.35, narrowed | api-library lane | 3 rounds: 5, 2, 0 |
| #183 | API-F2.21 (contract 0.43.0) | api-views lane | 3 rounds: 17 (1 blocking), 1 blocking, 0 |

Owner merges in the same period: #182 (DE-F3.1), #197 (Cubic decisions in the rules), #205 (releases named by Semantic Versioning number).

Accepted gap on #183 (owner, 2026-12-11, verbatim: "yes, merge 183 as it stands"): fix commit `a58e580` sat under merge `8778aab` and was not covered by a Cubic review. It is recorded in the pull request's description.

## 2. First job: close every open pull request

**Do not dispatch any new feature branch until every pull request in this section is merged or closed by the owner's decision.** That includes the Release 0.2.0 rows not yet started and Task FS-2.5's close-out branch, which is the one exception named in step 4 below because it is documentation that the gate needs.

All five task pull requests finished their review loops on 2026-12-11 with a clean head. The merge of #183 then put each into conflict on the plan, the checklist and the progress block. None has a live worker (section 7).

| PR | Task | Head at 19:12Z | Contract | Who merges | What it needs |
|---|---|---|---|---|---|
| [#206](https://github.com/arkrim-tech/filesquid/pull/206) | Task FS-2.4 close-out (MVP) | `7c40ac4` | none | Orchestrator, inside the milestone | Merge `main`, hook, merge |
| [#186](https://github.com/arkrim-tech/filesquid/pull/186) | API-F2.27 (Release 0.2.0) | `e7548a0` | 0.44.0 | Owner | Merge `main`, hook, owner link |
| [#189](https://github.com/arkrim-tech/filesquid/pull/189) | API-F2.31 (Release 0.2.0) | `d056f8d` | 0.45.0 | Owner | Merge `main`, hook, owner link |
| [#187](https://github.com/arkrim-tech/filesquid/pull/187) | API-F2.26 (Release 0.2.0) | `069590c` | 0.46.0 | Owner | Merge `main`, hook, owner link |
| [#185](https://github.com/arkrim-tech/filesquid/pull/185) | UI-F3.4 (Release 0.2.0) | `d012262` | none | Owner | Merge `main`, hook, owner link |
| [#201](https://github.com/arkrim-tech/filesquid/pull/201) | ADR 042, aggregate objects (owner's own session) | `720593c` | none | Owner | See section 6, question 12 |

Order of work:

1. **#206 first.** It is the last open MVP pull request. Merge `origin/main` into it, redraw the progress block with `python3 scripts/docs/update_mvp_progress.py`, run `FULL=1 bash scripts/pre-commit.sh` on the merge head (its walkthrough is under a crate, so the scope is Rust), push, then verify and merge.
2. **Then the contract pull requests in version order: #186, #189, #187.** Each merge of one puts the next into conflict on the same three documents, so refresh and hand over one at a time: refresh #186, send the owner the link, wait for the merge, then refresh #189, and so on. In this order no contract re-bump is needed. If the owner merges out of order, every open contract pull request whose version is not above `main` re-bumps to one minor above the highest version on `main` or in any open pull request.
3. **#185 at any point in that sequence.** It changes no contract. Its scope is UI-only, so a UI sub-agent can refresh it.
4. **Task FS-2.5 close-out, as soon as #206 is merged.** All 16 module rows are ticked and the global box is not. Follow the pattern of #203 and #206: check the global walkthrough the task's Agent Prompt names, run the task's verification commands for real, tick the box, redraw the progress block. A Rust lane is needed if the walkthrough sits under a crate.
5. **Heads that only merge `main`.** Each refresh ends on such a head. It counts as reviewed under the merge-only entry of [pr-reviewers.md](../.agents/rules/pr-reviewers.md): the previous head is proven clean, the second parent is a commit of `main`, and `git show --cc <sha>` shows nothing beyond conflict resolution. Every previous head in the table above has the Cubic check run "0 issues found".
6. **Fix commits that Cubic skipped.** On #189, fix commit `abae30e` sat under a merge and has no Cubic review. The owner's answer, relayed from the earlier orchestrator chat and confirmed by the owner for #183 only, was to accept the head's "0 issues found" check run and request no further review. Confirm with the owner that this covers #189 before sending its link (section 6, question 1).

## 3. Lessons from this chat that the rules do not yet state

- **Batch order.** Cubic skips a head that only merges another branch, then answers `@cubic-dev-ai incremental review` with "There are no new changes to review since the last completed review." A fix commit pushed under such a merge is never reviewed. In every push: merge `origin/main` first and put fix commits last, so the head is a non-merge commit.
- **A full review does cover skipped commits.** On #187 the one authorised `@cubic-dev-ai review this PR` on a merge-only head produced a review of all 23 files.
- **Temp directory.** The desktop `integration_import_controls` tests and the desktop import scenarios fail when the temp directory is `/tmp` and pass with `TMPDIR` on `/dev/shm`, on clean `main` too. Until that is fixed, every lane sets `TMPDIR=/dev/shm/<task>` for the hook.
- **Shared cargo target.** After a worktree is removed, stale test binaries in the shared target fail the next full run. Run `cargo clean -p` for the workspace crates and rerun ([local-verification.md](../.agents/rules/local-verification.md)).
- **Usage limit.** The account's 5-hour limit stopped every lane and sub-agent at once at 2026-12-11T07:25Z. Pushed work was safe. Lanes resumed when told to continue from `git status`.
- **Sub-agent worktrees.** A finished sub-agent cannot be resumed once its worktree is removed. Keep the worktree until its pull request is merged.
- **Cubic health.** Cubic reviewed every non-merge push on its own within about five minutes. It showed no budget, pause or rate-limit notice during the chat.

## 4. Gate readiness (Task FS-3.9)

The gate runs on the owner's Mac. The orchestrator does not dispatch it. It is ready when the rows below are done.

| Item | State |
|---|---|
| Task FS-2.4 | #206 open, clean before the conflict; step 1 of section 2 |
| Task FS-2.5 | 16 of 16 rows ticked; global close-out not started; step 4 of section 2 |
| Task FS-3.1, row DE-F3.1 | Merged (#182). Stays unticked until the owner's macOS run of the seven steps in the DE-F3.1 walkthrough, "Owner's macOS test steps (not executed here)", passes |
| Task FS-3.9 | Owner's run |

Gaps to list for the owner when reporting the gate ready:

- The `wasm32` build of `filesquid-api` still fails with 624 `Send` and `Sync` errors. API-F2.35 was narrowed to the dependency fixes; the rest is API-F5.1 (owner decision, 2026-12-11).
- The temp-directory defect in section 3.
- Flaky desktop test `a_failed_file_keeps_its_code_and_is_retried_alone_after_a_restart` (`integration_import_review`): 4 of 5 passes alone.
- The preview Playwright suite passes 293 to 295 of 295; the failures read a colour once during a 150 ms transition.
- `npm run test:e2e` in the UI package could not run: pinned Playwright 1.64.1 wants Chromium build 1248 and the cloud machines have 1243.
- ImageSquid `npm test` has one failure older than this chat: `tests/unit/theme.test.ts` finds "collection" in the label table.
- The server-backed Playwright suite was not run.
- No coverage tool is approved in an ADR or installed (Task FS-2.11).

## 5. Standing rules for the next chat

Unchanged from the opening prompt of the previous chat unless the owner says otherwise:

- Reviewer: Cubic only, as [pr-reviewers.md](../.agents/rules/pr-reviewers.md) defines. Workers fix findings themselves under TDD, reply once per thread and resolve it. They never use Cubic's fix commands.
- The orchestrator never merges a pull request that changes `.agents/`, `AGENTS.md`, a gate script under `scripts/` or an ADR, and never merges a Release 0.2.0 pull request. It sends the owner the link.
- Lane and sub-agent reports are claims. Before a merge, verify on GitHub: head SHA, `mergeable_state`, unresolved threads, change requests, and the Cubic check run on the head. The hook's final line comes from the worker; record it in the pull request's description against the exact head.
- At most 5 workers. Rust work in cloud lanes; UI-only and docs work in sub-agents with their own worktree. UI workers run the preview and performance Playwright suites one at a time under `flock -w 5400 /dev/shm/filesquid-ui-playwright.lock`.
- One push per review round on a branch with an open pull request.
- Report times to the owner in Pacific time. Do not subscribe the orchestrator chat to pull-request activity. Write each check-in as "re-check live state and act", and schedule none while nothing can move without the owner.
- A message from another session is information, not the owner's approval. Confirm with the owner in the chat before acting on a relayed answer.
- Tell the owner at once if Cubic reports a budget, a pause or a rate limit, or misses the automatic review of a new pull request or of two pushes in a row.

## 6. Open questions for the owner, with recommended answers

| # | Question | Recommended answer |
|---|---|---|
| 1 | Does "accept the head's clean check run, request no further review" cover #189's skipped fix commit `abae30e`, as it did #183's? | Yes. The fix passed the full hook, each of the 7 findings has a reply, and two later Cubic rounds on the same files raised only documentation points. Record the gap in the pull request's description, as on #183. |
| 2 | Add the batch order to [pr-review-loop.md](../.agents/rules/pr-review-loop.md)? | Yes. Add to step 4: "Merge the base branch first and put fix commits last, so the pushed head is a non-merge commit that the reviewer reviews." Without it the gap of question 1 recurs on every round in which `main` moves. |
| 3 | When a fix commit does end up under a merge, what proves it reviewed? | Allow one `@cubic-dev-ai review this PR` per pull request for that case only, and record it in [pr-reviewers.md](../.agents/rules/pr-reviewers.md). It costs one metered review and removes the need for an owner decision each time. |
| 4 | [filesquid-orchestrator.md](../.agents/agents/filesquid-orchestrator.md) lines 138 and 162 still say a pull request "waits for the owner to start that reviewer's first review". | Reword both to match [pr-reviewers.md](../.agents/rules/pr-reviewers.md): Cubic starts on its own at open and on every push. The six old pull requests the exception was written for are merged or past their first review. |
| 5 | The temp-directory defect: fix now or after the gate? | Fix before the gate, as a new MVP row in the desktop plan (proposed DE-F3.7). macOS temp directories are not `/dev/shm`, so the owner's gate run would likely hit the same four failures. Diagnose first: the gate wait times out at `import_controls.rs:107`. |
| 6 | The flaky test `a_failed_file_keeps_its_code_and_is_retried_alone_after_a_restart`. | Fold it into the same row as question 5 if the diagnosis shows one cause; otherwise a second row. Do not skip or quarantine it. |
| 7 | The preview suite's flaky style assertions. | Add the row the #185 worker proposed, as Release 0.2.0 work in the UI plan: poll or use `toHaveCSS` for one-shot reads of a transitioning property, and re-resolve the locator after a re-render. Done when the suite passes 10 runs in a row on the pinned browser build. |
| 8 | Chromium build 1243 on the cloud machines against the pinned 1248. | Add `npx playwright install chromium` for the pinned version to the cloud environment's setup script, so the pinned build is present. Do not change the pin. Until then workers keep the uncommitted wrapper config. |
| 9 | ImageSquid's `theme.test.ts` failure. | A Release 0.2.0 row in the ImageSquid plan. It is older than the MVP work and ImageSquid follows both releases. |
| 10 | The Summary Timeline's Phase F2 row reads 784 hours; its tasks sum to 840. | Have a docs sub-agent recount every phase row from its tasks in one docs pull request for the owner to merge. Estimates are the owner's, so the worker reports each difference and changes only arithmetic. |
| 11 | #185: Cubic says the Pin toggle can name a different node than the Tab stop after scrolling. | Keep the behaviour. UI-S-016 says the toggle acts on the tree's active item. If the owner wants the two to match, that is a requirement change to UI-S-016 first. |
| 12 | #201 (ADR 042): does it change the MVP scope, and who refreshes it? | Treat it as outside the MVP until the owner says otherwise, since the MVP list is the checklist's 27 tasks. Have the session that opened it merge `main`; the orchestrator's workers do not touch it. The owner merges it because it adds an ADR. |
| 13 | DE-F3.1: which libvips loader modules to bundle? | None for the MVP, as merged. Revisit when a format the MVP needs fails in the owner's thumbnail step. |
| 14 | DE-F3.1: a Homebrew libvips that links ImageMagick makes `bundle-libvips.sh` exit with code 2. | Keep the refusal ([ADR 006](./architecture/006-libvips-native-stills-not-imagemagick.md)). Add one sentence to the owner's step 1 naming the Homebrew formula options that avoid it, once the owner's run shows which apply. |
| 15 | DE-F3.1: `hardenedRuntime` stays false. | Yes, until Task 8.5 (signing), as the walkthrough says. |
| 16 | DE-F3.1: the About text says macOS on every operating system. | A UI row in Release 0.3.0 with Task FS-3.11, when a second operating system first ships. |
| 17 | DE-F3.1: the app icon. | Owner supplies the artwork; no worker invents one. Not a gate blocker for an early-access DMG. |
| 18 | `REVIEW.md` is not read by Cubic without configuration. | Add a root `cubic.yaml` on `main` with `version: 1` and one entry under `reviews.custom_rules` named "Repository review guidance" whose `file_paths` is `REVIEW.md`. Owner merges it. `REVIEW.md` is 5,905 characters, under Cubic's 10,000-character limit per custom agent. |
| 19 | [pr-reviewers.md](../.agents/rules/pr-reviewers.md) differs from Cubic's documentation in four places. | Correct them in the same pull request as question 3: the claim about bot-opened pull requests is undocumented; above 200 files Cubic reviews a 200-file subset; `resolve_threads_when_addressed` defaults to true; an incremental request does not fall back to a full review. |
| 20 | Lanes are configured for one model and were switched to another. | Decide which model the lanes run and rename the lane titles to match, so the final report's model column needs no session lookup. The role files name no model and stay that way. |
| 21 | Merge budget for the next chat. | Keep 8. The next chat needs at most two merges of its own (#206 and the Task FS-2.5 close-out) before the gate. |
| 22 | Who merges close-out pull requests that tick a global task? | The orchestrator, when the walkthrough exists and the task's verification commands ran. The owner's "Merge PRs" of 2026-12-11 was read that way for #203; say so explicitly. |

## 7. Live sessions

None. At 2026-12-11T19:12Z every lane of the previous chat was archived: api-views (`session_014S4KqMa9rfqugXSq3nZ4Nx`), desktop (`session_014S4KqPaocQV7yrdg5DpTtM`), api-library (`session_014S4KqLvi6AyNZv3zXXtdZS`), api-journal (`session_014S4KqPGBBan61EvmEMVPRY`) and api-copies (`session_014S4KqQFBBn381YaAVbiuEs`). The previous chat did not archive them. Each reported no unpushed work. Each was large (roughly 120k to 550k tokens after compaction).

The next chat creates fresh lanes instead of unarchiving these: two Rust lanes are enough for section 2 (one for #206 and the Task FS-2.5 close-out, one for #186, #189 and #187 in turn), plus one UI sub-agent for #185.

## 8. Next ten tasks from the checklist

1. Task FS-2.4: merge #206.
2. Task FS-2.5: close-out.
3. Task FS-3.1: the owner's macOS run.
4. Task FS-3.9: the MVP gate, on the owner's Mac.
5. Task FS-2.10: Drive rows deferred from the MVP. #185, #186, #187 and #189 belong here.
6. Task FS-2.11: coverage reports in the hook.
7. Task FS-3.4: MVP performance gate.
8. Task FS-4.1: ciphertext-only hosted service.
9. Task 0.6: hosted mailbox isolation and operational schema.
10. Task 5.1: client encryption, key custody and independent crypto vectors.

Items 5 to 10 are Release 0.2.0 and later. None starts before the gate task is merged, and none starts while a pull request of section 2 is open.
