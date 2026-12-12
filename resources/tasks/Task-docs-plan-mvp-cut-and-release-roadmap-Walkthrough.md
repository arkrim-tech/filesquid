# Task docs/plan-mvp-cut-and-release-roadmap: Walkthrough

Branch `docs/plan-mvp-cut-and-release-roadmap`. Documentation, plus one integration-test adjustment: the wait in `apps/filesquid/crates/desktop/tests/integration/import_review.rs` ([Flaky desktop tests at commit time](#flaky-desktop-tests-at-commit-time)). No source file and no contract changed.

## What changed

The owner cut the MVP to what was built and set the two releases that follow it (owner decision 2026-12-10). This task writes that roadmap into the [implementation plan](../implementation-plan.md), the [checklist](../implementation-plan-checklist.md), the module plans, and the upstream documents that stated the earlier sequence.

### Owner decisions, verbatim

The roadmap (2026-12-10):

> 1. MVP (cut-down): the five steps from my first answer. Unsigned macOS DMG, with the narrowed gate claims.
> Release A,
> The deferred MVP rows (79 hours).
> "Encrypted backup and restore" (about 150–170 hours):
> Tasks 5.1, FS-4.1 and 0.6, the backup half of Task 5.2, and a slim gate.
> Three devices, sync, with three geographical node storage (simulated)
> Release B,
> "Complete desktop" (about 140–165 hours):
> libvips bundled in the installer.
> Ubuntu and Windows builds (Task FS-3.11).
> All builds stay unsigned, with no updater.
>
> After B:
> accounts and billing,
> hosted preservation services with three geographies
> Signing

Two answers of the same day:

- How Release B is sequenced: "B waits for A's gate". This replaces the owner decision of 2026-10-29 that the Ubuntu and Windows desktop releases start when the MVP closes and run beside backup.
- What "simulated" means for the three geographies: "Three stores, one deployment (Recommended)".

Earlier the same day the owner also answered, verbatim: "keep unsigned builds until after backup".

The owner also approved the recommendations of the orchestrator hand-over of 2026-12-10 (sections 4 and 5 of `resources/filesquid-orchestrator-status.md`), verbatim: "assuming I approve all your recommendations". Two of them met the roadmap, and the owner settled both the same day:

- libvips: the hand-over's recommendation 4.3 bundles it in the MVP DMG, and the roadmap listed it under Release B. Verbatim: "Bundle in the MVP DMG".
- Where the hand-over's four new rows go under the cut MVP. Verbatim: "Split by need (Recommended)": the flaky desktop test fix and the `wasm32` build are MVP work; the copy-cancel cleanup and the coverage reports are Release A work.

"The five steps from my first answer" are the agent's five steps, which the owner adopted: the create-collection route; API-F2.21 (PR #183); the test fix of PR #188; the DMG built and tested on macOS (PR #182); and the narrowed gate.

### The resulting roadmap

| Release | Global tasks | Gate |
|---|---|---|
| MVP (cut) | Tasks FS-2.4, FS-2.5 and FS-2.8 as narrowed, Task FS-3.1 (libvips bundled in the DMG), Task FS-3.9 | Task FS-3.9 |
| Release A | Tasks FS-2.10 and FS-2.11 (new), Task FS-3.4, Tasks FS-4.1, 0.6, 5.1 and 5.2 | Task FS-4.3 (new) |
| Release B | Task FS-3.11 | Task FS-3.11 |
| After Release B | Tasks 0.11, 5.3, 5.4 and 5.5; then Task 8.5 and the rest of phase F3R | Task FS-4.2, then Task FS-3.5 |

### Plan changes

- **New global tasks:** Task FS-2.10 (the Drive rows deferred from the MVP, 87 hours), Task FS-2.11 (coverage reports in the hook, 6 hours, a proposed estimate) and Task FS-4.3 (the Release A gate, 12 hours).
- **New module rows:** API-F2.34 (the import reserve and job destination titles, split from API-F2.32); and from the hand-over, with proposed estimates, API-F2.35 (the `wasm32` build of `filesquid-api`, MVP, 4 hours), DE-F3.5 (a flaky desktop import test, MVP, 3 hours) and IO-1.8 (the unfinished upload of a cancelled streamed copy, Release A, 4 hours).
- **Extended:** DE-F3.1 bundles libvips in the MVP DMG (12 more hours, proposed), and stays unticked until the owner's macOS run passes.
- **Hand-over decisions recorded in the module plans:** the API-F2.30 bounds of 5 to 1,440 minutes are confirmed (the API-F2.30 row and API-S-019); API-S-031 stays as written (the API-F2.27 row).
- **Narrowed:** API-F2.32 is the create-collection route alone (2 hours). Tasks FS-2.4 (51 hours), FS-2.5 (216 hours with API-F2.35) and FS-2.8 (79 hours) lost the rows that moved to Task FS-2.10. Task FS-3.9 no longer depends on Task FS-3.4, and its claims are narrowed in its Description.
- **Moved to Release A:** Task FS-3.4 (the performance gate) and the module rows API-F2.22, API-F2.23, API-F2.24, API-F2.25, API-F2.26, API-F2.27, API-F2.31, API-F2.33, UI-F2.17, UI-F2.20 and UI-F2.22. Each row's Status says so. The module plans' phase headings keep the earlier task numbers, because the checklist links to them.
- **Sequenced after Release B:** Tasks 5.3 and 5.4 now depend on Task FS-3.11. Task FS-4.2 depends on Tasks FS-4.3 and FS-3.11.
- **Checklist:** the sections are now MVP, ReleaseA, ReleaseB, Backup and Release1, and the tasks are renumbered. The MVP progress block was regenerated: 93%, about 1096 of 1183 hours.

No box was ticked. Tasks FS-2.4 and FS-2.8 now have every module row ticked and stay open for the orchestrator or the owner to close.

## Sync Execution Report

| Document | Change |
|---|---|
| [AGENTS.md](../../AGENTS.md) | Section 12, release priority |
| [product-vision.md](../product-vision.md) | The distribution table, FE-017, FE-078, C-025 and C-056 |
| [prd.md](../prd.md) | The introduction, F-050's release order, F-057, F-059 and the release table (MVP, backup and first consumer release rows) |
| [srs.md](../srs.md) | SRS-F-050, SRS-F-057 and SRS-F-059 |
| [architecture.md](../architecture.md) | Three statements of the desktop release sequence |
| [ADR 020](../architecture/020-distribution-web-and-tauri.md), [ADR 029](../architecture/029-filesquid-unified-product-and-distributions.md), [ADR 035](../architecture/035-macos-first-desktop-mvp.md), [ADR 040](../architecture/040-prov-o-history.md) | A dated amendment in each, and the [ADR index](../architecture/README.md) |
| [implementation-plan.md](../implementation-plan.md), [implementation-plan-checklist.md](../implementation-plan-checklist.md) | As described above |
| Module plans: [api](../../apps/filesquid/crates/api/resources/plan.md), [ui](../../apps/filesquid/ui/resources/plan.md), [desktop](../../apps/filesquid/crates/desktop/resources/plan.md), [ocfl](../../apps/filesquid/crates/ocfl/resources/plan.md) | Status notes on the moved rows, and the new rows |
| [API module SRS](../../apps/filesquid/crates/api/resources/srs.md) | API-S-019: the expiry interval bounds are confirmed |

The root README needed no change: it names no release sequence. Its libvips prerequisite stays true for development builds. No BDD feature changed, because no acceptance criterion changed; the requirement statements changed only in when a behaviour ships.

## Owner request, 2026-12-10: links, working-tree changes and the milestone table

Verbatim: "fix the eight broken links so the hook passes. Accept my changes and uncommitted edits and deletes. Update the Current Milestones table with the correct MVP and releases scope"

- **Milestone table.** The "Current milestone" section of [pr-review-loop.md](../../.agents/rules/pr-review-loop.md) now scopes the MVP as the 27 tasks of the checklist's "MVP" section, names Tasks FS-2.10, FS-2.11 and FS-3.4 as out of scope, and lists the milestones that follow (Release A, Release B, the full backup release) with their tasks and gates. None of those is open. A pull request that was open on 2026-12-10 for a row that moved to Release A finishes its review loop and is left for the owner to merge.
- **Owner's changes kept as they are.** The edits to [pr-reviewers.md](../../.agents/rules/pr-reviewers.md), the removal of `.coderabbit.yaml` and the hand-over file filesquid-orchestrator-status.md (`resources/filesquid-orchestrator-status.md`, deleted by the owner on 2026-12-11) belong to this branch unchanged.
- **Broken links.** The three removed files were not restored ([no-silent-restore.md](../../.agents/rules/no-silent-restore.md)):
  - `tauri2.md` was renamed `tauri-2.md`. The three links and the front matter of the `init-rust-js` skill point at the new name.
  - `iso-15836-dublin-core.md` was replaced by [dcmi-terms.md](../../.agents/kb/dcmi-terms.md). The two "Related" links in ADR 022 and ADR 024 point there.
  - The new file has no `dcterms:` to Schema.org map. The "1:1 map" rule of ADR 022 now names `DCTERMS_SCHEMA_1TO1` in the `filesquid-metadata` crate source, the only place the 22 pairs are still listed. The requirement itself is unchanged.
  - `resources/references/okf-full-spec-v2.md` was never in the repository. [okf.md](../../.agents/kb/okf.md) no longer links it and says to read the upstream file.

## Not changed, for the owner

- F-031 still requires recovery points in at least three geographies. Release A does not claim it; Task FS-4.3 says so. Since review round 1, F-059 and SRS-F-059 state the first backup release's exception to their geo-distributed-copies rule; F-031 itself is unchanged.
- [pr-reviewers.md](../../.agents/rules/pr-reviewers.md) marks no reviewer "Required before merge", while hand-over decision 4.1 makes Cubic the only required reviewer. The file is the owner's and was left as written.

## Readings the owner has not confirmed

1. Signing (Task 8.5) stays with the rest of phase F3R and still waits on Task FS-4.2. The roadmap lists it after Release B without an order among the three items.
2. Task 5.5 (the readiness close) and Task 0.11 (the browser commit protocol) are placed after Release B. The roadmap names neither.
3. The four rows with open pull requests (API-F2.26, API-F2.27, API-F2.31 and UI-F3.4) are Release A work that MAY merge before the MVP gate.
4. Release A includes all of Task 5.2 (52 hours), because the roadmap says "sync". By the plan's estimates Release A is about 314 hours: 87 for Task FS-2.10, 6 for Task FS-2.11, 41 for Task FS-3.4 (part of it done), 168 for the four backup tasks and 12 for the gate.
5. The estimates of API-F2.35, DE-F3.5, IO-1.8, Task FS-2.11 and the libvips extension of DE-F3.1 are the agent's proposals.
6. API-F2.35 is dispatched by Task FS-2.5 and DE-F3.5 by Task FS-3.1, the open MVP tasks of their modules; the hand-over names no global task for them.

## Validation

`bash scripts/verify_docs.sh` on the working tree:

```text
✅ ADR structure (ISO 42010) passed.
✅ PRD allocation passed.
✅ Plan traceability passed.
✅ Relative links and anchors passed.
✅ FileSquid and ImageSquid document boundary passed.
✅ MVP queue and merge driver tests passed.
✅ MVP progress bar passed.
✅ Task cleanup passed.
✅ Documentation validation passed.
```

`bash scripts/pre-commit.sh` on the working tree. The scope is full because `.coderabbit.yaml` changed:

```text
changed_scope: full (.coderabbit.yaml changed)
ℹ️  Desktop packaged-window e2e skipped (set FILESQUID_DESKTOP_E2E=1 to run).
✅ Lint and test validation passed (test scope: full).
========================================
✅ All Pre-Commit Hooks Passed! Test scope: full (697s)
========================================
```

A first run failed in the feature tests of `filesquid-ocfl`, `filesquid-metadata`, `filesquid-c2pa` and `filesquid-prov`: their test binaries in `apps/filesquid/target` had been built from another checkout and looked for feature files there. `cargo clean -p` for those four crates removed the stale build output, and the rerun above passed. No source or test changed.

### Flaky desktop tests at commit time

Three commit attempts then failed in the hook, each on a timing-dependent desktop test and none on a file of this branch:

- Twice on `a_failed_file_keeps_its_code_and_is_retried_alone_after_a_restart` (plan row DE-F3.5): the job was read as `running` when both files were counted, before the run settled it to `pending`.
- Once on the scenario "A window that fell behind is told to reread" of `desktop_transport_F-057.feature`. No plan row covers it.

Owner decision, 2026-12-10, verbatim: "yes, apply the fix and retry the commit". The wait in `apps/filesquid/crates/desktop/tests/integration/import_review.rs` now also requires that the job has left `running`. Run alone 20 times with `cargo test -q -p filesquid-desktop --test integration_import_review a_failed_file_keeps` from `apps/filesquid/`:

```text
pass=20 fail=0
```

DE-F3.5 carries a Status note and stays open.

### Plan row for the second flaky test

Owner decision, 2026-12-10, verbatim: "add a plan row for the second flaky test". DE-F3.6 "Fix the flaky event resync scenario" is added to the desktop plan under global Task FS-3.1, with a proposed estimate of 3 hours. Task FS-3.1 becomes 34 hours, phase F3 87 hours and the MVP about 1,183 hours. Its place in the MVP and its estimate are the agent's proposals. `bash scripts/verify_docs.sh` passed after the change. The first commit attempt of this row failed in the hook on that same scenario, its second failure in five full runs; the hook runs the full scope for every commit on this branch because the branch removes `.coderabbit.yaml`.

## Review round 1 (Cubic, 2026-12-11)

Cubic reviewed commit `3b2bee8d` and raised 31 findings. 30 are fixed and 1 is answered on its thread without a change.

Fixed:

- **Release order stated once, everywhere.** The statements that still put the Ubuntu and Windows desktop releases beside backup, or the paid service right after the MVP, now give the sequence of the owner's roadmap: [architecture.md](../architecture.md) (the introduction, the host matrix rows of the desktop and of the hosted service, the backup paragraph, the deployment paragraph and the target stages), the [ADR index](../architecture/README.md), [ADR 029](../architecture/029-filesquid-unified-product-and-distributions.md) (Decision 7 and its context; the dated amendments are in date order again), [ADR 035](../architecture/035-macos-first-desktop-mvp.md) (Decision 1 and the consequences), [ADR 040](../architecture/040-prov-o-history.md), and in the [PRD](../prd.md) F-037, F-040, F-050 and F-059.
- **Release table of the PRD.** The first backup release and the Ubuntu and Windows desktop releases each have a row with prerequisites and an exit gate. The "Encrypted backup and sync" row is the full backup release, and the first consumer release depends on it.
- **Geo-distributed copies.** F-059 and SRS-F-059 state the exception of the first backup release (three stores of one deployment, never presented as geo-distributed). No requirement was removed.
- **Module plans.** UI-F2.22 names API-F2.34 for the reserve and the job titles. UI-F3.4 no longer says the MVP gate depends on Task FS-3.4. IO-1.8 requires the failed attempt to abort its upload before the call returns, keeps the sweep as a recovery path only, and proves both on a test backend; IO-5.1 depends on it and runs the same two tests against the S3-compatible backend.
- **[ocfl-principles.md](../ocfl-principles.md).** The stored name without a suffix, the referenced-import exception, the owner rename and the fixity algorithms.
- **[okf.md](../../.agents/kb/okf.md).** The front matter and the footnote no longer name the local snapshot that is not in the repository.
- **filesquid-orchestrator-status.md (`resources/filesquid-orchestrator-status.md`, deleted by the owner on 2026-12-11).** The hand-over is a snapshot written before the roadmap. A dated note at its top says what the roadmap superseded: which new rows are MVP work, which open pull requests the owner merges, and the push rule on an open pull request. The sections below it are unchanged.
- **This walkthrough.** The summary names the integration-test adjustment, and the map has 22 pairs.

- **[pr-reviewers.md](../../.agents/rules/pr-reviewers.md)** (2 findings), edited at the owner's request. Owner decision, 2026-12-11, verbatim: "Fix pr-reviewers.md - Cubic should be only active code reviewer. CodeRabbit and Copilot should be disabled. Fix the Cubic section to comply with the expected format." The paragraph of 2026-11-22 no longer calls two reviewers active, the new decision is recorded, and the Cubic section uses the field layout of the other sections. The table and its "Required before merge" column are unchanged.

Answered without a change:

- **AGENTS.md section 12** (1 finding: the release priority conflicts with decoupled execution). That rule binds the PRD and the SRS. The bullet in section 12 is the owner's gate for agents and names the plan's tasks; it stays.

### Knowledge base changes by the owner

Owner requests, 2026-12-11, verbatim: "fix the broken links then commit and push again" and "also add json-schema.md to the kb index and README". The owner deleted `.agents/kb/beam-elixir-stack.md` and added [json-schema.md](../../.agents/kb/json-schema.md). The deletion stays ([no-silent-restore.md](../../.agents/rules/no-silent-restore.md)): the two links to the deleted file are removed from the knowledge base's [index](../../.agents/kb/index.md) and [README](../../.agents/kb/README.md), and both now list the JSON Schema reference.

## Review round 2 (Cubic, 2026-12-11)

Cubic reviewed commit `4c45adfb` and raised 1 finding, which is fixed: section 3.5 of [architecture.md](../architecture.md) and its diagram said without condition that recovery points are kept in at least three geographies. Both now give the first backup release's three stores of one deployment, which do not meet F-031's three-geography requirement, and the three geographies from the full backup release.
