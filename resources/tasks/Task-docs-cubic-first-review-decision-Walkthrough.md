# Task docs-cubic-first-review-decision: Walkthrough

Branch `docs/record-cubic-first-review-decision`. Two rule files changed; no source, contract or test changed.

## What changed

[pr-review-loop.md](../../.agents/rules/pr-review-loop.md) has a new section, "Owner decision, 2026-12-11", between the 2026-11-14 decision and "Current milestone". It quotes the owner's words of 2026-12-11 and states their effect:

- Pull requests 183, 185, 186, 187, 188 and 189 were open before the reviewer in [pr-reviewers.md](../../.agents/rules/pr-reviewers.md) became active. For these only, the worker starts that reviewer's first review itself. Every other such pull request still waits for the owner.
- The worker merges `origin/main` and pushes, waits up to 15 minutes for a review of the new head, and only then posts the one full-review request, once per pull request. Requests follow the orchestrator's priority order, because each review is metered.
- Pull request 182 was reviewed on 2026-12-10 and needs no first request.
- For these pull requests the Bound's 60 minutes are counted from that first push.
- For the six pull requests the decision takes precedence wherever the 2026-11-14 bullet is restated, the role files included. The orchestrator keeps the priority order: a worker begins this step only when the orchestrator dispatches it for its pull request.

Two existing bullets point to the new section: the third bullet of the 2026-11-14 decision, and the 60-minute bullet of the Bound.

"Current milestone", `AGENTS.md` and the role files are unchanged. No reviewer configuration file was added.

## Clean-head decision

A second owner decision of 2026-12-11 is recorded in [pr-reviewers.md](../../.agents/rules/pr-reviewers.md), at the owner's request. It came from this pull request: the reviewer found nothing in head `4d9e923` and posted no review for it, so the existing entry could not prove the head reviewed.

- The decision, with the orchestrator's question and the owner's answer verbatim, sits with the other dated decisions under "Active reviewers".
- The "Reviewed the head commit" entry of the Cubic section keeps its rule and gains one alternative: the check run on the head SHA completed with success and its summary states 0 issues found. A completed check run still does not count by itself.
- Three observations of 2026-12-11 are added and marked as observed: a third summary form, the rewritten body of an earlier review, and the answer to an incremental request when the head has nothing new.

## Merge-only heads decision

A third owner decision of 2026-12-11 is recorded in the same file, at the owner's request. On pull request 200 the reviewer did not review a head that only merged `main`; its check run said so.

- The decision, with the orchestrator's recommendation and the owner's answer verbatim, sits with the other dated decisions.
- The "Reviewed the head commit" entry gains a third way. A head that only merges the base branch counts as reviewed when all four hold, and no review request is posted for it:
  - the check run whose `head_sha` is that head has `conclusion` `success`, and its summary says the commit only merges another branch and no review ran;
  - the previous head, its first parent, was proven reviewed with no open finding by any form of the entry, this one included;
  - its second parent is a commit of the base branch (`git merge-base --is-ancestor <sha>^2 origin/<base>`);
  - the merge carries nothing beyond conflict resolution (`git show --cc <sha>`).
- "Starts" gains one observation: the reviewer does not review a merge-only commit.

The table, "Limits" and the other reviewers' sections are unchanged. [pr-review-loop.md](../../.agents/rules/pr-review-loop.md) needed no change for this: its sentence that a completed check run never counts by itself still holds.

## Validation

`bash scripts/verify_docs.sh` passed. The scope is `docs`, so the hook skipped every Cargo and npm suite and there is no coverage report ([REVIEW.md](../../REVIEW.md)). The 54 tests in the output are the document checker's own MVP queue and merge-driver tests, which `verify_docs.sh` runs on every commit without coverage instrumentation. `bash scripts/pre-commit.sh` on the staged change, raw output:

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
  duration_ms: 6.864973
  type: 'test'
  ...
# Subtest: ADR markdown hrefs reject absolute destinations
ok 2 - ADR markdown hrefs reject absolute destinations
  ---
  duration_ms: 0.173124
  type: 'test'
  ...
# Subtest: FileSquid ADRs 029-032 are indexed with the FileSquid header and expected status
ok 3 - FileSquid ADRs 029-032 are indexed with the FileSquid header and expected status
  ---
  duration_ms: 0.542706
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
# duration_ms 53.83697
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
checked 337 Markdown files: 0 broken link(s)
✅ Relative links and anchors passed.
🔍 FileSquid and ImageSquid document boundary...
checked 187 documents: 0 link(s) cross the FileSquid/ImageSquid boundary
✅ FileSquid and ImageSquid document boundary passed.
🔍 MVP queue and merge driver tests...
......................................................
----------------------------------------------------------------------
Ran 54 tests in 4.248s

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
✅ All Pre-Commit Hooks Passed! Test scope: docs (18s)
========================================
```
