# Task docs/plan-rows-2026-12-11: Walkthrough

Branch: `docs/plan-rows-2026-12-11`. Date: 2026-12-11 (UTC).

## What the owner asked

Three decisions of 2026-12-11, each recorded as one plan row. Verbatim:

| Row | Owner's words |
|---|---|
| A | "Preview style assertions: add a Release 0.2.0 row in the UI plan to poll, or use toHaveCSS for, one-shot reads of a transitioning property. Done when the suite passes 10 runs in a row on the pinned browser build." |
| B | "ImageSquid theme.test.ts failure: a Release 0.2.0 row in the ImageSquid plan." |
| C | "About text saying macOS on every operating system: a UI row with Task FS-3.11." |

## What changed

| Row | ID | Plan | Global task | Hours (proposed) |
|---|---|---|---|---|
| A | UI-F2.23 | [UI plan](../../apps/filesquid/ui/resources/plan.md), end of phase F2 | [Task FS-2.10](../implementation-plan.md#task-fs-2.10), Release 0.2.0 | 4 |
| B | IS-F0.2 | [ImageSquid plan](../../apps/imagesquid/resources/plan.md), new section after phase F0 | none: the FileSquid plan does not dispatch `IS-` rows | 1 |
| C | UI-F3.5 | [UI plan](../../apps/filesquid/ui/resources/plan.md), new section "Phase F3R: Operating-system wording" | [Task FS-3.11](../implementation-plan.md#task-fs-3.11), Release 0.3.0 | 3 |

- **Row A sits under Task FS-2.10.** The UI plan's other Release 0.2.0 rows on the Drive surfaces (UI-F2.17, UI-F2.20, UI-F2.22) are dispatched by Task FS-2.10, and the preview suite is the functional suite of those surfaces. Task FS-3.4 holds the rows whose budget belongs to the performance suite, and Task FS-2.11 is tooling work with no module row.
- **Mirrors.** [implementation-plan.md](../implementation-plan.md): the Descriptions, estimates and dispatch-register rows of Tasks FS-2.10 and FS-3.11, the order in Task FS-2.10's Agent Prompt, the phase table and the Summary Timeline. [implementation-plan-checklist.md](../implementation-plan-checklist.md): UI-F2.23 under Task FS-2.10 (Release 0.2.0) and UI-F3.5 under Task FS-3.11 (Release 0.3.0). IS-F0.2 is not listed there ([task-workflow.md](../../.agents/rules/task-workflow.md)); the ImageSquid plan's sequence table and Summary Timeline name it.
- **Hour totals.** Task FS-2.10 from 87 to 91 hours; phase F2 from 784 to 788; phases F0 to F3 from about 1,315 to about 1,319. Task FS-3.11 from 28 to 31 hours; phase F3R from 378 to 381. The MVP (about 1,181 hours) and the total of about 3,000 hours are unchanged. Only the totals these rows force were changed; the phase table was not recounted.

## What did not change

No requirement (PRD or SRS), no code and no test. The MVP scope and the MVP progress bar are unchanged (`python3 scripts/docs/update_mvp_progress.py --check` exits 0).

## Readings the owner has not confirmed

- The three estimates (4, 1 and 3 hours) are proposals.
- Row A's placement under Task FS-2.10; the owner named the release, not the task.
- Row B's ID and place: IS-F0.2 in a new phase F0 section of the ImageSquid plan, started after FileSquid Task FS-3.9, ahead of that plan's other open rows.
- Row C covers three labels, not only the About note: `settingsBuildNote` (About), `appFooter` (the footer line) and `themeHelp` (Appearance) all name macOS. [UI-S-033](../../apps/filesquid/ui/resources/srs.md) and [UI-S-027](../../apps/filesquid/ui/resources/srs.md) quote those texts, so UI-F3.5 starts by proposing the amended requirement text to the owner.
- Row A's figures (293 to 295 of 295 passing, a colour read during a 150 ms transition) come from the orchestrator's report; this branch did not run the preview suite.

## Sync Execution Report

Plans only: the UI plan, the ImageSquid plan, the global plan and its checklist. No ADR, SRS or PRD was changed, so nothing cascades.

## Verification

Row B's failure, from `npm ci && npm test` in `apps/imagesquid/` on `main` at `eb851e9` (run once, nothing fixed):

```text
 ❯ tests/unit/theme.test.ts (6 tests | 1 failed) 17ms
     × uses repo, album, gallery and exhibit for the internal nouns 8ms
     ✓ carries the screenshot wording (IS-S-004) 1ms
     ✓ words navigation and view states without the internal nouns (UI-F2.1a) 0ms
     ✓ words the theme control 1ms
     ✓ use the Arkrim primary role values (IS-S-008) 2ms
     ✓ use the 8 px spacing scale of UI-S-024 1ms
 ✓ tests/unit/test-scripts.test.ts (10 tests | 1 skipped) 737ms
...
⎯⎯⎯⎯⎯⎯⎯ Failed Tests 1 ⎯⎯⎯⎯⎯⎯⎯

 FAIL  tests/unit/theme.test.ts > ImageSquid label table > uses repo, album, gallery and exhibit for the internal nouns
AssertionError: expected 'repo library libraries album albums g…' not to contain 'collection'

...
 Test Files  1 failed | 3 passed (4)
      Tests  1 failed | 31 passed | 1 skipped (33)
```

`bash scripts/pre-commit.sh` on the staged change (summary lines):

```text
========================================
========================================
✅ Branch Validation passed.
✅ ./apps/filesquid/ui uniquely bound to 5173
✅ ./apps/filesquid/ui uniquely bound to 4173
✅ ./apps/imagesquid uniquely bound to 5174
✅ ./apps/imagesquid uniquely bound to 4174
✅ filesquid-server uniquely bound to 8083
✅ Document Sync Validation passed.
✅ Traceability Validation passed: 96 PRD requirements, 85 resolved SRS references.
✅ Portable Documentation validation passed.
✅ Workspace Boundary validation passed.
✅ Logging rule validation passed (no relevant staged files).
✅ ./apps/filesquid/ui is properly formatted.
✅ ./apps/imagesquid is properly formatted.
✅ Format validation passed.
✅ ADR structure (ISO 42010) passed.
✅ PRD allocation passed.
✅ Plan traceability passed.
✅ Relative links and anchors passed.
✅ FileSquid and ImageSquid document boundary passed.
✅ MVP queue and merge driver tests passed.
✅ MVP progress bar passed.
✅ Task cleanup passed.
✅ Documentation validation passed.
✅ Change scope validation passed (188 assertions).
ℹ️  Test scope: npm:apps/filesquid/ui
✅ ESLint passed (8s).
✅ TypeScript passed (8s).
✅ Vitest passed (51s).
ℹ️  Playwright e2e skipped for apps/filesquid/ui (set FILESQUID_E2E=1 to run).
ℹ️  Desktop packaged-window e2e skipped (set FILESQUID_DESKTOP_E2E=1 to run).
✅ Lint and test validation passed (test scope: npm:apps/filesquid/ui).
========================================
✅ All Pre-Commit Hooks Passed! Test scope: npm:apps/filesquid/ui (91s)
========================================
```
