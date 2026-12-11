# Task docs-close-fs-2.4-fs-2.8 Walkthrough: close global Task FS-2.8, and why Task FS-2.4 stays open

Branch: `docs/close-fs-2.4-and-fs-2.8`. Scope: documentation only (one global box and its Status line in the implementation plan, the matching checklist box, the redrawn MVP progress block and bar, and this file). No code, SRS, PRD, ADR, rule or script changed.

TDD-ENFORCE: Not applicable - documentation update.

## Result

| Global task | Result | Reason |
|---|---|---|
| [Task FS-2.8](../implementation-plan.md#task-fs-2.8) PROV-O history | Ticked | All nine module rows it closes on are ticked, each has its walkthrough, and the global walkthrough its Agent Prompt names is on `main`. |
| [Task FS-2.4](../implementation-plan.md#task-fs-2.4) Activity journal, process registry and Monitor dashboard | Left open | Its three module rows are ticked, but the global walkthrough its Agent Prompt names does not exist, and two of the three rows have no walkthrough and no pull request in this repository. The precedent below needed an owner decision for that. |

## What closing a global task requires

- [task-workflow.md](../../.agents/rules/task-workflow.md#global-versus-module-prompts): complete the module slices the Description lists, write `Task-<global-ID>-Walkthrough.md` in the owning module's `resources/tasks/`, tick the module boxes and the global box in the plan and the checklist, then run `python3 scripts/docs/update_mvp_progress.py`.
- The task's own Agent Prompt repeats this and names the walkthrough path.
- No script checks the global box against its rows. `scripts/docs/update_mvp_progress.py --check` (run by `scripts/verify_docs.sh`) only checks that the checklist's progress block and bar match the ticked boxes. While a global box is open with every row ticked, the checklist lists the task under "In progress".
- The owner's MVP cut of 2026-12-10 states what each task closes on: Task FS-2.4 "closes on API-F2.1, UI-F2.7 and UI-F2.21", and Task FS-2.8 "closes on its first nine rows" (their Description and Status in the plan).

## The Task FS-2.9 precedent

- [Pull request #177](https://github.com/arkrim-tech/filesquid/pull/177) (merged 2026-11-11) ticked the last module row, UI-F2.16, and the global box of Task FS-2.9 in the same change. It did not write the global `Task-FS-2.9-Walkthrough.md` and named that as an open point for the owner.
- [Pull request #179](https://github.com/arkrim-tech/filesquid/pull/179) recorded the owner's answer in the task's Status line, verbatim: "accept the FS-2.9 tick without the walkthrough". The module walkthroughs are the evidence.
- The decision names Task FS-2.9 only. It is not a standing rule, so a global task without its global walkthrough still needs the walkthrough or the owner's acceptance.
- Other global boxes were ticked the same way, by the pull request that ticked the last module row: Task FS-2.2 in #144, Task 1.2 in #167, and Task FS-2.8 itself in #163, which also wrote its global walkthrough.

## Task FS-2.8: evidence

Task FS-2.8 was ticked once already, by [pull request #163](https://github.com/arkrim-tech/filesquid/pull/163) on 2026-10-31. [Pull request #165](https://github.com/arkrim-tech/filesquid/pull/165) reopened it the same day for the added row API-F2.23, and API-F2.33 was added on 2026-11-02. Both rows moved to Task FS-2.10 on 2026-12-10, so the task is back on the nine rows it was closed on.

Global walkthrough: [Task-FS-2.8-Walkthrough.md](../../apps/filesquid/crates/api/resources/tasks/Task-FS-2.8-Walkthrough.md), added by #163.

| Row | Ticked in its module plan by | Walkthrough | Walkthrough added by |
|---|---|---|---|
| CO-0.11 | [#136](https://github.com/arkrim-tech/filesquid/pull/136) | [Task-CO-0.11-Walkthrough.md](../../apps/filesquid/crates/core/resources/tasks/Task-CO-0.11-Walkthrough.md) | [#86](https://github.com/arkrim-tech/filesquid/pull/86) |
| IO-1.5 | [#134](https://github.com/arkrim-tech/filesquid/pull/134) | [Task-IO-1.5-Walkthrough.md](../../apps/filesquid/crates/ocfl/resources/tasks/Task-IO-1.5-Walkthrough.md) | #86 |
| PV-0.1 | [#116](https://github.com/arkrim-tech/filesquid/pull/116) | [Task-PV-0.1-Walkthrough.md](../../apps/filesquid/crates/prov/resources/tasks/Task-PV-0.1-Walkthrough.md) | #86 |
| MD-0.9 | #134 | [Task-MD-0.9-Walkthrough.md](../../apps/filesquid/crates/metadata/resources/tasks/Task-MD-0.9-Walkthrough.md) | #86 |
| PV-0.2 | #134 | [Task-PV-0.2-Walkthrough.md](../../apps/filesquid/crates/prov/resources/tasks/Task-PV-0.2-Walkthrough.md) | #86 |
| API-F2.8 | [#153](https://github.com/arkrim-tech/filesquid/pull/153) | [Task-API-F2.8-Walkthrough.md](../../apps/filesquid/crates/api/resources/tasks/Task-API-F2.8-Walkthrough.md) | #86 |
| DE-0.10 | #163 | [Task-DE-0.10-Walkthrough.md](../../apps/filesquid/crates/desktop/resources/tasks/Task-DE-0.10-Walkthrough.md), host wiring [Task-FS-2.8-host-wiring-Walkthrough.md](../../apps/filesquid/crates/desktop/resources/tasks/Task-FS-2.8-host-wiring-Walkthrough.md) | #86, host wiring [#91](https://github.com/arkrim-tech/filesquid/pull/91) |
| API-F2.9 | [#157](https://github.com/arkrim-tech/filesquid/pull/157) | [Task-API-F2.9-Walkthrough.md](../../apps/filesquid/crates/api/resources/tasks/Task-API-F2.9-Walkthrough.md) | #86 |
| API-F2.20 | [#143](https://github.com/arkrim-tech/filesquid/pull/143) | [Task-API-F2.20-Walkthrough.md](../../apps/filesquid/crates/api/resources/tasks/Task-API-F2.20-Walkthrough.md) | #143 |

Every pull request in the table is merged. The pull request numbers come from the commit that ticked each row in its module plan and the commit that added each walkthrough (`git log -S` on the plan, `git log --diff-filter=A` on the walkthrough, then the pull request GitHub lists for that commit).

### Related Tests

The task names [`prov_o_history_F-067.feature`](../../apps/filesquid/crates/api/tests/features/prov_o_history_F-067.feature). It exists and has 16 scenario declarations: 14 scenarios and two outlines with 15 and 3 examples, 32 cases when expanded. No Rust test ran for this documentation change, so the state below is read from the repository, not from a new run.

- Bound in the `filesquid-api` harness (`tests/support/prov_steps.rs`, API-F2.9): the operations the router drives through the file and metadata routes.
- Left unbound there and reported as skipped, as the feature's header and the "Not delivered, and why" section of the [API-F2.9 walkthrough](../../apps/filesquid/crates/api/resources/tasks/Task-API-F2.9-Walkthrough.md) record:
  - the operations only the desktop catalog commits (import through the catalog, hide, unhide, purge, restore from the recently deleted, catalog organisation) and the restart;
  - the history object of exports, scrubbed exports and publications, which has no route yet; its row is API-F2.22, now in Task FS-2.10;
  - the repair follow-up, the rebase and the backfill, which [`prov_o_history_records_routes_and_backfill_API-S-029.feature`](../../apps/filesquid/crates/api/tests/features/prov_o_history_records_routes_and_backfill_API-S-029.feature) binds;
  - the crash reconciliation at library open (DE-S-011);
  - sharing with a preview, which has no route.
- The last harness run recorded in that walkthrough: `424 scenarios (338 passed, 86 skipped)`, for the whole `filesquid-api` harness.

These scenarios were unbound when #163 closed the task on 2026-10-31. None of them belongs to one of the nine rows as an open item.

## Task FS-2.4: what is missing

| Row | State | Pull request | Walkthrough |
|---|---|---|---|
| API-F2.1 | Ticked since the repository's initial commit (2026-10-16) | none in this repository | none |
| UI-F2.7 | Ticked since the repository's initial commit (2026-10-16) | none in this repository | none |
| UI-F2.21 | Ticked by [#178](https://github.com/arkrim-tech/filesquid/pull/178) (merged 2026-11-14) | #178 | [Task-UI-F2.21-Walkthrough.md](../../apps/filesquid/ui/resources/tasks/Task-UI-F2.21-Walkthrough.md) |

Missing before the box can be ticked:

1. **The global walkthrough.** The Agent Prompt names `apps/filesquid/crates/api/resources/tasks/Task-FS-2.4-Walkthrough.md`. It does not exist and never did in this repository's history. Writing it puts a file in the `api` crate, which makes the hook's scope `rust:`, so it needs a worker that builds Rust and a `FULL=1` run. This worker builds no Rust.
2. **Evidence for API-F2.1 and UI-F2.7.** Both arrived ticked in the initial commit. Neither has a walkthrough or a pull request here, so this change can list no recorded test run for them. The code and tests exist (for example the bound scenarios of the feature below), but confirming them means running the `filesquid-api` and UI suites.
3. **Or an owner decision** to accept the tick without the global walkthrough, as for Task FS-2.9.

Related Tests: [`activity_journal_and_live_health_monitoring_F-061.feature`](../../apps/filesquid/crates/api/tests/features/activity_journal_and_live_health_monitoring_F-061.feature) exists and has 10 scenarios. The `filesquid-api` harness header says scenarios that need domain operations not built yet (C2PA scans, sync) and the optional OTLP export of Task FS-3.6 have no step definitions and are skipped; that covers "The Monitor dashboard shows processing in the FileSquid domain" and "Optional OTLP export loses nothing while the sink is down".

One more point for the owner: the open [pull request #186](https://github.com/arkrim-tech/filesquid/pull/186) (API-F2.27, now a Task FS-2.10 row) also edits the plan and the checklist. It was written when API-F2.27 was the last open row of Task FS-2.4.

Task FS-2.4 was ticked from the initial commit until #165 reopened it on 2026-10-31 for the two added rows. The task was first closed outside this repository's history, so no closing record is available here.

## Observations left unchanged

- The "Current milestone" table in [pr-review-loop.md](../../.agents/rules/pr-review-loop.md) lists Task FS-2.8 as open work. Only the owner edits that section.
- [srs.md](../srs.md) still says of `prov_o_history_F-067.feature` "scenarios only; step definitions arrive with Task FS-2.8". The step definitions arrived with API-F2.9. This change does not edit the SRS.

## Files changed

- `resources/implementation-plan.md`: Task FS-2.8 box ticked, closing sentence added to its Status line.
- `resources/implementation-plan-checklist.md`: Task FS-2.8 box ticked; the generated progress block redrawn (23 of 27 tasks done, 3 under way; the block also picked up open pull request #202 for API-F2.32).
- `resources/assets/mvp-progress.svg`: redrawn.
- This walkthrough.

## Verification

Raw CLI output (the status lines of each run; the first two commands ran before the hook).

```text
$ python3 scripts/docs/update_mvp_progress.py
Wrote resources/implementation-plan-checklist.md
Wrote resources/assets/mvp-progress.svg
$ bash scripts/verify_docs.sh
✅ ADR structure (ISO 42010) passed.
✅ PRD allocation passed.
✅ Plan traceability passed.
✅ Relative links and anchors passed.
✅ FileSquid and ImageSquid document boundary passed.
✅ MVP queue and merge driver tests passed.
✅ MVP progress bar passed.
✅ Task cleanup passed.
✅ Documentation validation passed.
$ bash scripts/pre-commit.sh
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
ℹ️  Test scope: docs
✅ Lint and test validation passed (test scope: docs).
✅ All Pre-Commit Hooks Passed! Test scope: docs (18s)
```

The scope is `docs`, so the hook ran no Cargo and no npm test step. The time in the last line is from the run before this section was pasted in; the hook passed again afterwards with the same scope.

## Mocked Environment Variables

None.
