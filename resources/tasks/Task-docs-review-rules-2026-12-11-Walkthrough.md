# Task docs-review-rules-2026-12-11: Walkthrough

Branch `docs/review-rules-2026-12-11`. Two rule files and four role files changed; no source, contract or test changed. The owner asked for the edits to [pr-reviewers.md](../../.agents/rules/pr-reviewers.md) and [pr-review-loop.md](../../.agents/rules/pr-review-loop.md), which only the owner changes. The owner merges this pull request, because it changes `.agents/`.

## What changed

Four owner decisions of 2026-12-11 are recorded, each quoted verbatim in its owning document. Decision 4 is quoted in [filesquid-orchestrator.md](../../.agents/agents/filesquid-orchestrator.md), below the instructions block.

### Decision 2: fix commits go last

Owner, verbatim: "Add to step 4 of pr-review-loop.md: "Merge the base branch first and put fix commits last, so the pushed head is a non-merge commit that the reviewer reviews.""

- Step 4 of "The loop" in [pr-review-loop.md](../../.agents/rules/pr-review-loop.md) opens with the sentence, followed by the decision, before the hook run, the commit and the push.
- The same sentence precedes "push one round's fixes" in the instructions block of [filesquid-orchestrator.md](../../.agents/agents/filesquid-orchestrator.md), and the merge bullet under "Process rules" in the three engineer role files.

### Decision 3: one full-review request for a fix under a merge

Owner, verbatim: "When a fix commit does end up under a merge, allow one "@cubic-dev-ai review this PR" per pull request for that case only. Record it in pr-reviewers.md."

- The decision sits with the other dated decisions under "Active reviewers" in [pr-reviewers.md](../../.agents/rules/pr-reviewers.md), with the case as it was put to the owner.
- The "Request a review" entry of the Cubic section describes the case and allows the one request. It says why such a head does not count as reviewed: the second of the four merge-only conditions fails.

### Decision 19: corrections against the reviewer's documentation

Owner, verbatim: "Correct pr-reviewers.md where it differs from Cubic's documentation: the bot-opened-PR claim is undocumented; above 200 files Cubic reviews a 200-file subset; resolve_threads_when_addressed defaults to true; an incremental request does not fall back to a full review. Same pull request as 3."

Each point was read on docs.cubic.dev on 2026-12-11.

| Point | What the documentation says | Page | Edit |
|---|---|---|---|
| Bot-opened pull requests | No rule that they are never reviewed. "cubic creates a separate bot row when a recognized bot, such as `devin-ai-integration[bot]`, first opens a PR. Bot reviews are disabled by default; an admin can turn on **Review PRs** for a bot" | [Subscription](https://docs.cubic.dev/account/subscription.md), "Bot seat management" | "Starts" no longer states the rule, marks it not found, and quotes the page |
| Above 200 files | "If a pull request contains more than 200 eligible files, cubic selects up to 200 of the highest-priority eligible files for this review" | [Introduction](https://docs.cubic.dev/ai-review/introduction.md), "Will cubic also check large PRs?" | "Limits" says a subset is reviewed |
| `resolve_threads_when_addressed` | "`true` automatically resolves GitHub threads when cubic detects an issue has been addressed; `false` only updates the comment. Default: `true`" | [cubic.yaml](https://docs.cubic.dev/configure/cubic-yaml.md), "Core options" | "Findings" states it |
| Incremental request | "If cubic cannot establish a safe range from a completed review, it explains why and does not fall back to a full review" | [Interactive comments](https://docs.cubic.dev/ai-review/interactive-comments.md), "Trigger reviews" | "Request a review" quotes it |

The first point differs from the owner's wording in one respect, reported to the owner: the unconditional rule is not documented, but the Subscription page does document reviews of pull requests opened by recognized bots.

Three further statements were checked on the same pages and now cite them:

- Draft pull requests are not reviewed: `reviews.check_drafts` defaults to `false` (cubic.yaml page).
- The 50,000-line limit is an "effective 50,000-line ceiling" on "reviewable added plus deleted lines" (cubic.yaml page, `reviews.ignore.max_changed_lines`).
- "What reviewers are asked to look for": [REVIEW.md](../../REVIEW.md) is not among the context files the [custom context](https://docs.cubic.dev/ai-review/custom-context.md) page lists. The [custom agents](https://docs.cubic.dev/ai-review/custom-agents.md) page documents a `reviews.custom_rules` entry with `file_paths`. A root `cubic.yaml` with such an entry is being added in a separate pull request (owner decision 18); this pull request adds no `cubic.yaml`.

### Decision 4: how a review starts, in the instructions block

Owner, verbatim: "Reword the two passages in filesquid-orchestrator.md (near lines 138 and 162) that say a pull request waits for me to start the first review, to match pr-reviewers.md."

- The first passage now says that each reviewer starts as its "Starts" entry says, that a pull request does not wait for the owner, and that a missing automatic review is reported where that entry calls it a fault. It keeps one pointer to the 2026-11-14 decision of [pr-review-loop.md](../../.agents/rules/pr-review-loop.md) and its 2026-12-11 exception.
- The second passage now says the 60 minutes run from the push, and keeps the later start only for a pull request that the 2026-11-14 decision makes wait.
- The decisions already recorded in [pr-review-loop.md](../../.agents/rules/pr-review-loop.md) are unchanged. The only addition to that file is decision 2 in step 4.

`AGENTS.md` needed no change. No reviewer configuration file was added.

## Review round 1

The reviewer raised five findings on head `7841820`. Four were fixed:

- Step 4 and the instructions block put the merge sentence after the push. It now comes first in both.
- "Starts" called every missing automatic review a fault. It now excepts a draft pull request and a pull request opened by a bot whose **Review PRs** setting is off.
- Decision 4 was not quoted in its owning document. It is now quoted below the instructions block.
- This walkthrough said the recorded decisions of the loop rule were unchanged without naming the addition of decision 2.

One was answered without a change and left for the owner: the reviewer asked that the full-review command be required whenever no completed review exists. The owner allowed that command "for that case only", so widening it is the owner's choice.

## Validation

The scope is `docs`, so the hook skipped every Cargo and npm suite and there is no coverage report. `bash scripts/pre-commit.sh` on the staged change, raw output:

```text
changed_scope: docs (only documentation or always-run checker scripts outside the crates and npm packages changed)
========================================
Running Pre-Commit Hooks... (test scope: docs)
========================================
✅ Branch Validation passed.
Starting Port Isolation Validation...
🔍 Validating ./apps/filesquid/ui (Vite)...
✅ ./apps/filesquid/ui uniquely bound to 5173
✅ ./apps/filesquid/ui uniquely bound to 4173
🔍 Validating ./apps/imagesquid (Vite)...
✅ ./apps/imagesquid uniquely bound to 5174
✅ ./apps/imagesquid uniquely bound to 4174
🔍 Validating filesquid-server (default bind)...
✅ filesquid-server uniquely bound to 8083

🚀 VALIDATION PASSED: All modules maintain strict port isolation.
Starting Document Sync Validation...
✅ Document Sync Validation passed.
Starting PRD/SRS Traceability Validation...
✅ Traceability Validation passed: 96 PRD requirements, 85 resolved SRS references.
Starting Portable Documentation Validation...
✅ Portable Documentation validation passed.
Starting Workspace Boundary Validation...
✅ Workspace Boundary validation passed.
Starting logging rule validation...
✅ Logging rule validation passed (no relevant staged files).
Starting Format Validation...
⏭️  Skipped: Rust formatting in ./apps/filesquid (no Rust file changed; test scope: docs)
🔍 Validating Prettier formatting in ./apps/filesquid/ui...
✅ ./apps/filesquid/ui is properly formatted.
🔍 Validating Prettier formatting in ./apps/imagesquid...
✅ ./apps/imagesquid is properly formatted.
✅ Format validation passed.
Starting Documentation Validation...
🔍 ADR structure (ISO 42010)...
TAP version 13
# Subtest: stack ADRs exist with ISO 42010 sections and accepted vocabulary
ok 1 - stack ADRs exist with ISO 42010 sections and accepted vocabulary
  ---
  duration_ms: 7.799467
  type: 'test'
  ...
# Subtest: ADR markdown hrefs reject absolute destinations
ok 2 - ADR markdown hrefs reject absolute destinations
  ---
  duration_ms: 0.229961
  type: 'test'
  ...
# Subtest: FileSquid ADRs 029-032 are indexed with the FileSquid header and expected status
ok 3 - FileSquid ADRs 029-032 are indexed with the FileSquid header and expected status
  ---
  duration_ms: 0.652276
  type: 'test'
  ...
1..3
# tests 3
# suites 0
# pass 3
# fail 0
# cancelled 0
# skipped 0
# todo 0
# duration_ms 62.595934
✅ ADR structure (ISO 42010) passed.
🔍 PRD allocation...
FileSquid: 263 vision IDs, 263 allocated, 133 allocation rows
ImageSquid: 29 vision IDs, 29 allocated, 19 allocation rows
OK: every vision ID is allocated
✅ PRD allocation passed.
🔍 Plan traceability...
OK: every requirement is accounted for in a plan task
✅ Plan traceability passed.
🔍 Relative links and anchors...
checked 356 Markdown files: 0 broken link(s)
✅ Relative links and anchors passed.
🔍 FileSquid and ImageSquid document boundary...
checked 188 documents: 0 link(s) cross the FileSquid/ImageSquid boundary
✅ FileSquid and ImageSquid document boundary passed.
🔍 MVP queue and merge driver tests...
......................................................
----------------------------------------------------------------------
Ran 54 tests in 4.965s

OK
✅ MVP queue and merge driver tests passed.
🔍 MVP progress bar...
✅ MVP progress bar passed.
🔍 Task cleanup...
✅ Task cleanup passed.
✅ Documentation validation passed.
Starting Change Scope Validation...
✅ Change scope validation passed (188 assertions).
Starting Lint and Test Validation...
ℹ️  Test scope: docs
⏭️  Skipped: ESLint, TypeScript, Vitest and Playwright e2e in apps/imagesquid (not run by the hook during the MVP (owner decision 2026-10-23); @filesquid/ui's distribution-table test checks its label table and token file)
⏭️  Skipped: Clippy (docs-only change: only documentation or always-run checker scripts outside the crates and npm packages changed; set FULL=1 to run)
⏭️  Skipped: Workspace tests (docs-only change: only documentation or always-run checker scripts outside the crates and npm packages changed; set FULL=1 to run)
⏭️  Skipped: Module crate alone: filesquid-core (docs-only change: only documentation or always-run checker scripts outside the crates and npm packages changed; set FULL=1 to run)
⏭️  Skipped: Module crate alone: filesquid-ocfl (docs-only change: only documentation or always-run checker scripts outside the crates and npm packages changed; set FULL=1 to run)
⏭️  Skipped: Module crate alone: filesquid-metadata (docs-only change: only documentation or always-run checker scripts outside the crates and npm packages changed; set FULL=1 to run)
⏭️  Skipped: Module crate alone: filesquid-c2pa (docs-only change: only documentation or always-run checker scripts outside the crates and npm packages changed; set FULL=1 to run)
⏭️  Skipped: Module crate alone: filesquid-prov (docs-only change: only documentation or always-run checker scripts outside the crates and npm packages changed; set FULL=1 to run)
⏭️  Skipped: Module crate alone: filesquid-api (docs-only change: only documentation or always-run checker scripts outside the crates and npm packages changed; set FULL=1 to run)
⏭️  Skipped: Module crate alone: filesquid-native (docs-only change: only documentation or always-run checker scripts outside the crates and npm packages changed; set FULL=1 to run)
⏭️  Skipped: filesquid-metadata all-features tests and wasm32 builds (docs-only change: only documentation or always-run checker scripts outside the crates and npm packages changed; set FULL=1 to run)
⏭️  Skipped: filesquid-prov all-features tests and wasm32 builds (docs-only change: only documentation or always-run checker scripts outside the crates and npm packages changed; set FULL=1 to run)
⏭️  Skipped: Rustdoc (docs-only change: only documentation or always-run checker scripts outside the crates and npm packages changed; set FULL=1 to run)
⏭️  Skipped: Clippy (desktop, test-instrumented) (docs-only change: only documentation or always-run checker scripts outside the crates and npm packages changed; set FULL=1 to run)
⏭️  Skipped: Desktop tests (test-instrumented) (docs-only change: only documentation or always-run checker scripts outside the crates and npm packages changed; set FULL=1 to run)
⏭️  Skipped: ESLint, TypeScript, Vitest and Playwright e2e in apps/filesquid/ui (docs-only change: only documentation or always-run checker scripts outside the crates and npm packages changed; set FULL=1 to run)
⏭️  Skipped: Desktop packaged-window e2e (docs-only change: only documentation or always-run checker scripts outside the crates and npm packages changed; set FULL=1 to run)
✅ Lint and test validation passed (test scope: docs).
========================================
✅ All Pre-Commit Hooks Passed! Test scope: docs (22s)
========================================
```
