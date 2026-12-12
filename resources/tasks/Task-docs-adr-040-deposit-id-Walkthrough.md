# Task docs/adr-040-deposit-id: Walkthrough

Branch `docs/adr-040-deposit-id`. Documentation only: no source, contract or test changed. TDD-ENFORCE: Not applicable - documentation updates.

## SRS-F-069: Deposit by raw folder with a verified receipt (the **Deposit link** rule), and PROV-S-008: Deposit link `deposit_id`

[SRS-F-069](../srs.md#srs-f-069-deposit-by-raw-folder-with-a-verified-receipt) required `deposit_id` in the provenance record of every version a deposit commits, and left two points open: how the field is written in the profile `filesquid-prov/1`, and how a version that no deposit delivered is represented. Task AN-1.4 of the [implementation plan](../implementation-plan.md#task-an-1.4) could not start until [ADR 040](../architecture/040-prov-o-history.md) and the [`prov` module SRS](../../apps/filesquid/crates/prov/resources/srs.md) defined both. This branch defines them.

## What changed

The owner decided the field on 2026-12-11 (verbatim: "yes, add it with the field name upload_id", then "yes, rename both to deposit and deposit_id"). Everything else below was written by the orchestrator's worker on 2026-12-12 under the owner's authority for this run, and the owner has not confirmed it. ADR 040 says so in its Status and lists each choice in its Related Decisions / Notes.

ADR 040 gains Decision 11:

- **Field.** `deposit_id` is an optional member of the record's one `prov:Activity`, written `fsq:depositId`, directly after `fsq:objectVersion`. Its value is the string `urn:uuid:<aggregate-id>`, the identifier of the `deposit` aggregate.
- **Kept only in the provenance record.** It is not in a metadata record, the version message or the version `user`. It is separate from `parent_id` and never places an object in the hierarchy.
- **Which versions carry it.** Every version a deposit commits: file objects, and aggregate objects the deposit creates or changes. The `deposit` aggregate's own versions do not.
- **No deposit.** The member is absent. No empty string, `null` or placeholder. In a record written at commit by the desktop application or `filesquid-server`, a reader treats absence as "not delivered by a deposit". A reconstructed record never carries the member, and there absence means "no deposit recorded". A reader infers nothing from other fields.
- **Validation.** `filesquid-prov` checks the form only. A reader that holds the library resolves the value, reports a link that names no object, a non-aggregate or an aggregate of another type as unresolved, and still reads the record.
- **Write order.** The deposit's aggregate is committed before any version that names it.
- **Module boundary.** `filesquid-prov` handles the field as optional data and depends on neither `filesquid-archive` nor `filesquid-metadata`.
- **Profile version.** It stays `filesquid-prov/1`.

## Sync Execution Report

| Document | Change |
|---|---|
| [ADR 040](../architecture/040-prov-o-history.md) | Status records the amendment and who wrote it; Decision 11 added; Rationale, Assumptions, Alternatives Considered, Consequences and Related Decisions / Notes each gain the entries of Decision 11 |
| [`prov` module SRS](../../apps/filesquid/crates/prov/resources/srs.md) | PROV-S-002 names the optional `deposit_id` of an activity; new row PROV-S-008 |
| [`prov` module plan](../../apps/filesquid/crates/prov/resources/plan.md) | New unticked row PV-0.3 (4 hours) in a new phase AN1 section; the module's total and critical path follow |
| [SRS](../srs.md) | SRS-F-067 gains a **Deposit link** rule that points at PROV-S-008; the **Deposit link** rule of SRS-F-069 replaces its two open points with the definitions |
| [PRD](../prd.md) | F-069 replaces "not yet defined" with the two outcomes a depositor can observe |
| [Implementation plan](../implementation-plan.md) | Task AN-1.4 lists PV-0.3 as its first module row, and its Dependencies no longer wait for this amendment |

Not changed, and why:

- The [ArchivesNetworkXYZ vision](../product-vision-archivesnetworkxyz.md): its Terminology row for "deposit" is the source and already agrees.
- `resources/implementation-plan-checklist.md` and the other derived progress parts: a task branch does not change them. The line for PV-0.3 is added on the next regeneration branch.
- Feature files: PROV-S-008 has no scenario yet. The crate's feature file is executable, so a scenario without step definitions would fail the suite; PV-0.3 writes scenarios and steps together.
- The root README's "About this project" section was reviewed and needs no change.

## Open after this change

- The owner has not confirmed the eleven choices that ADR 040 lists under Related Decisions / Notes.
- Nothing of Decision 11 is built or tested. PV-0.3 builds the `filesquid-prov` part, and Task AN-1.4 the archive layer's part (supplying the value, the write order and the resolution).
- How an audit acts on an unresolved link beyond reporting it belongs to the archive crate's SRS, which Task AN-1.0 creates.

## Validation

The branch changes Markdown only, but two of the files are inside the `prov` crate's directory, so the change scope is `rust:filesquid-api,filesquid-cli,filesquid-desktop,filesquid-native,filesquid-prov,filesquid-server` and the full suite is required. The two runs reported below are `FULL=1 bash scripts/pre-commit.sh` on commit `6db9049`, the first commit of this branch. They are not runs on the head commit: every later commit changes this file, so a run on the head cannot be quoted in the commit it checks. The pull request description therefore holds the hook's `Test scope:` line for the head commit, with that commit's SHA, under its heading "Tests".

Not run in either run: the Playwright suites and the desktop packaged-window suite, which the hook skips unless `FILESQUID_E2E=1` or `FILESQUID_DESKTOP_E2E=1` is set. No coverage report was produced: the project has no approved coverage tool, and this branch adds no code to cover.

### First run: failed

One step of the `filesquid-api` feature suite failed, in two scenarios, in the "module crate alone" step. The same suite had passed in the workspace step of the same run (589 scenarios, 447 passed, 142 skipped). Both failing scenarios and the end of that step, as the hook printed them, with the passing steps between them left out:

```text
  Scenario Outline: Unusable handles get one identical denial that reveals nothing about the file
   ✘  And no log line or journal entry should contain the presented handle
      Step failed:
      Defined: tests/features/content_handles_F-056.feature:101:5
      Matched: crates/api/tests/support/content_steps.rs:485:1
      Step panicked. Captured output: the refusal was logged
  Scenario Outline: Unusable handles get one identical denial that reveals nothing about the file
   ✘  And no log line or journal entry should contain the presented handle
      Step failed:
      Defined: tests/features/content_handles_F-056.feature:101:5
      Matched: crates/api/tests/support/content_steps.rs:485:1
      Step panicked. Captured output: the refusal was logged
589 scenarios (445 passed, 142 skipped, 2 failed)
2211 steps (2067 passed, 142 skipped, 2 failed)
error: test failed, to rerun pass `-p filesquid-api --test features`
❌ Module crate alone: filesquid-api failed (137s).
🚨 VALIDATION FAILED (test scope: full): fix the lint or test failures listed above before committing.
❌ pre-commit failed: Lint and Test Validation (test scope: full)
```

The step asserts that a refused request left at least one captured log line. This branch changes no source file and no file that test reads, so the branch did not cause the failure. Its cause was not investigated here. It is reported to the orchestrator as a test that can fail without a code change.

### Why the whole output is not in this file

Each run printed about 19,000 lines (1.2 MB), and more than 500 of them name absolute paths of the machine that ran it, which a walkthrough must not hold. This file therefore quotes the failing scenarios in full and the hook's own result line for every step, and says how each excerpt was selected.

### Second run: passed

Same commit, nothing changed in between. The hook printed about 19,000 lines. Below are its own result lines, selected with `grep -E "^(✅|❌|🚨|ℹ️|changed_scope:|Running Pre-Commit|=====)|scenarios \("` and otherwise unedited:

```text
changed_scope: full (FULL=1 is set)
========================================
Running Pre-Commit Hooks... (test scope: full)
========================================
✅ Branch Validation passed.
✅ ./apps/filesquid/ui uniquely bound to 5173
✅ ./apps/filesquid/ui uniquely bound to 4173
✅ ./apps/imagesquid uniquely bound to 5174
✅ ./apps/imagesquid uniquely bound to 4174
✅ filesquid-server uniquely bound to 8083
✅ Traceability Validation passed: 102 PRD requirements, 91 resolved SRS references.
✅ Workspace Boundary validation passed.
✅ Logging rule validation passed (no relevant staged files).
✅ ./apps/filesquid is properly formatted.
✅ ./apps/filesquid/ui is properly formatted.
✅ ./apps/imagesquid is properly formatted.
✅ Format validation passed.
✅ ADR structure (ISO 42010) passed.
✅ PRD allocation passed.
✅ Plan traceability passed.
✅ Relative links and anchors passed.
✅ FileSquid and ImageSquid document boundary passed.
✅ MVP queue, derived parts, checklist ticks and merge driver tests passed.
✅ Derived progress parts passed.
✅ Task cleanup passed.
✅ Documentation validation passed.
✅ Change scope validation passed (188 assertions).
ℹ️  Test scope: full
✅ Clippy passed (0s).
589 scenarios (447 passed, 142 skipped)
38 scenarios (30 passed, 8 skipped)
13 scenarios (13 passed)
72 scenarios (68 passed, 4 skipped)
98 scenarios (97 passed, 1 skipped)
16 scenarios (16 passed)
14 scenarios (14 passed)
166 scenarios (163 passed, 3 skipped)
18 scenarios (18 passed)
5 scenarios (5 passed)
✅ Workspace tests passed (175s).
72 scenarios (68 passed, 4 skipped)
✅ Module crate alone: filesquid-core passed (0s).
166 scenarios (163 passed, 3 skipped)
✅ Module crate alone: filesquid-ocfl passed (12s).
✅ Module crate alone: filesquid-metadata passed (1s).
38 scenarios (30 passed, 8 skipped)
✅ Module crate alone: filesquid-c2pa passed (2s).
18 scenarios (18 passed)
✅ Module crate alone: filesquid-prov passed (1s).
589 scenarios (447 passed, 142 skipped)
✅ Module crate alone: filesquid-api passed (77s).
14 scenarios (14 passed)
✅ Module crate alone: filesquid-native passed (0s).
✅ Clippy (filesquid-metadata, all features) passed (1s).
98 scenarios (97 passed, 1 skipped)
✅ Tests (filesquid-metadata, all features) passed (2s).
✅ wasm32 build (filesquid-metadata, default features off) passed (0s).
✅ wasm32 build (filesquid-metadata, ocfl feature) passed (0s).
✅ Clippy (filesquid-prov, all features) passed (0s).
18 scenarios (18 passed)
✅ Tests (filesquid-prov, all features) passed (1s).
✅ wasm32 build (filesquid-prov) passed (0s).
✅ wasm32 build (filesquid-prov, ocfl feature) passed (0s).
✅ Rustdoc passed (2s).
✅ Clippy (desktop, test-instrumented) passed (3s).
79 scenarios (79 passed)
✅ Desktop tests (test-instrumented) passed (45s).
✅ ESLint passed (4s).
✅ TypeScript passed (6s).
✅ Vitest passed (56s).
ℹ️  Playwright e2e skipped for apps/filesquid/ui (set FILESQUID_E2E=1 to run).
ℹ️  Desktop packaged-window e2e skipped (set FILESQUID_DESKTOP_E2E=1 to run).
✅ Lint and test validation passed (test scope: full).
========================================
✅ All Pre-Commit Hooks Passed! Test scope: full (411s)
========================================
```

## Review round 1

The reviewer raised eleven findings on commit `0c36b89`. Changed in answer to them:

- A reconstructed record never carries `deposit_id`, so its absent member now reads as "no deposit recorded" and no longer as "not delivered by a deposit" (ADR 040 Decision 11, PROV-S-008, SRS-F-067, SRS-F-069, PRD F-069, PV-0.3).
- PROV-S-002 and PROV-S-008 say that the crate writes the member exactly when the caller supplies it, and that the caller's rule excludes the versions of the `deposit` aggregate itself.
- SRS-F-067 limits "omits it" to records that the desktop application or `filesquid-server` writes.
- SRS-F-069 marks its rules as proposed and no longer describes who wrote them.
- PROV-S-008 says "a UUID that is not a UUID version 4".
- PV-0.3 also names PROV-S-003 and PROV-S-006, and Task AN-1.4 says that PV-0.3 is merged before the archive crate's rows that use the field.
- This file names the commit each quoted run belongs to, shows both failing scenarios, and says why no coverage report exists.

Answered without a change: the Status of ADR 040 keeps its sentence on who wrote the amendment, because the task that ordered the amendment requires that record, and the complete hook output is not committed, for the reason given under Validation.

## Review round 2

The reviewer raised one finding on commit `50bfca3`:

- Limited the commit-time deposit-omission clause under "What changed" to records written by the desktop application or `filesquid-server`, matching SRS-F-067 (archive copies retain their committed record).
