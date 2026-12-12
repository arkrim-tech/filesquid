# Task docs-adr-042-snapshot-current-state: Walkthrough

Documentation only. No code, test, script, contract or dependency changed. Branch `docs/adr-042-snapshot-current-state`, written on 2026-12-12.

## API-S-039: Aggregate objects, parent links and the derived snapshot

[Task API-F2.36](../../apps/filesquid/crates/api/resources/plan.md) measured that a derived snapshot kept as an OCFL object stops accepting versions once its inventory passes the engine's bound of 8 MiB for one stored file, and that the engine's root listing refuses a rebuild of a library of 100,000 files ([conflict artifact](../../apps/filesquid/crates/api/resources/tasks/Task-API-F2.36-Conflict.md), [measurements](../../apps/filesquid/crates/api/resources/tasks/Task-API-F2.36-Walkthrough.md#measurements)).

The orchestrator decided on 2026-12-12, under the owner's authority for that run, to take option 2 of the conflict artifact: the derived snapshot is kept outside OCFL versioning, as one current state that is replaced, with no versions. Option 1 (pack and recreate) and option 3 (raise the bound) were not taken. The owner did not take the decision in person. This task writes it into its owning documents.

## What changed

| Document | Change |
|---|---|
| [ADR 042](../architecture/042-aggregate-objects-and-parent-links.md) | Status: the amendment, who took it and what was not taken. Decision 11 rewritten for the current-state snapshot. Decisions 1, 9, 12, 13 and 15 amended. Assumptions, Alternatives Considered, Consequences and Related Decisions / Notes extended. The nine ISO 42010 items are kept |
| [ADR index](../architecture/README.md) | The row of ADR 042 names the amendment |
| [API SRS](../../apps/filesquid/crates/api/resources/srs.md) | API-S-039 **Derived snapshot** rewritten, with the snapshot identifier, the namespace registry, the refusal of a `snapshot/` object and the engine sentence amended. API-S-026 gets an amendment note. API-S-035 names the registry's new home |
| [Metadata SRS](../../apps/filesquid/crates/metadata/resources/srs.md) | MD-S-012: the registry is kept in an OCFL object and never in a derived index; a FileSquid library keeps it in its library aggregate |
| [OCFL SRS](../../apps/filesquid/crates/ocfl/resources/srs.md) | OCFL-S-004: bounded discovery of object roots that does not read inside an object, with its safe path, and the storage root's `extensions/` directory |
| [Desktop SRS](../../apps/filesquid/crates/desktop/resources/srs.md) | DE-S-009 and DE-S-010: amendment notes where they speak of a snapshot head or version |
| [Product SRS](../srs.md), [PRD](../prd.md), [vision](../product-vision.md) | SRS-F-042 "Derived snapshot", the F-042 sentence on the snapshot, FE-033 and the glossary entry no longer call the snapshot a versioned OCFL object |
| [OCFL principles page](../ocfl-principles.md) | Layout, writing and independence bullets brought in line |
| [API plan](../../apps/filesquid/crates/api/resources/plan.md) | New row Task API-F2.39. Task API-F2.37 depends on it and takes the registry's routes (2 proposed hours). The status of Task API-F2.36 names the decision |
| [OCFL plan](../../apps/filesquid/crates/ocfl/resources/plan.md) | New row Task IO-1.9 |
| [Desktop plan](../../apps/filesquid/crates/desktop/resources/plan.md) | Task DE-1.10 no longer relies on a snapshot object or version, and depends on Task API-F2.39 |
| [Implementation plan](../implementation-plan.md) | Task FS-2.12: status, description, order, estimate and the module dispatch register name IO-1.9 and API-F2.39 |
| [Conflict artifact](../../apps/filesquid/crates/api/resources/tasks/Task-API-F2.36-Conflict.md) | A note that it is resolved, and where |

Task UI-F2.24 was read and is not changed: it relies on the deletion preview, the layout refusal and the contract, not on a snapshot object.

Not changed, and why:

- ADR 010, ADR 021, ADR 040 and ADR 041 still speak of the snapshot object, its identifier or its versions in places. This task was to amend ADR 042 only. ADR 042 now says that its Decisions 9 and 11 govern those passages.
- `resources/implementation-plan-checklist.md`, the progress block, its bar, the phase hours table and the Total Estimated Time bullet are derived parts and are brought up to date on a regeneration branch.
- No feature file was added. The scenarios for the new rows are written with their code, tests first, in Tasks API-F2.39 and IO-1.9.

## Decisions taken without the owner

The orchestrator's decision is option 2. The details below were open and were settled in this task. Each is recorded in ADR 042 under Related Decisions / Notes as the owner's to confirm or change.

1. **Place: `extensions/filesquid-snapshot/` of the storage root**, with the description `filesquid-snapshot.md` directly in the storage root. OCFL 1.1 sections 4.1, 4.4 and 4.5 were read on 2026-12-12 at `https://ocfl.io/1.1/spec/`: a storage root may hold an `extensions` directory of extension sub-directories and other files as direct children, and a validator must ignore storage-root files it does not understand. Not taken: beside the storage root (the library folder would hold more than the storage root, and object storage has no "beside"), and the host's data directory only (the profile is shared by three hosts and has none).
2. **Form:** a manifest `snapshot.json` (schema `filesquid.snapshot.v3`, state `complete`, `updating`, `rebuilding` or `stale`) and at most 4,096 shard files of JSON lines, chosen by the first three hexadecimal digits of the entity's UUID. An update of more than one shard sets the manifest to `updating` first and to `complete` last (added in review round 1). Not taken: 65,536 shards (more files to list and write for no gain at 1,000,000 entities), one shard per parent, one file for the whole state.
3. **Bounds:** an entity line of at most 16 KiB and a shard of at most 4 MiB, half the engine's bound of 8 MiB. A virtual collection's entity holds its member count and not its list of up to 100,000 members, which alone could pass a shard's bound.
4. **A full shard never refuses a command.** The manifest becomes `stale`, and a host reads the objects while the snapshot is not `complete`. Not taken: refusing the snapshot update and leaving the operation pending, which is what stopped libraries in the measurements.
5. **Concurrent writers:** conditional writes through the storage backend, at most 8 attempts, then the conflict is reported and the operation stays pending.
6. **`urn:filesquid:snapshot:<library-id>` names nothing** and is not given to another object. The owner had confirmed it for the snapshot object on 2026-12-11.
7. **The namespace registry moves to the library aggregate object**, at `metadata/namespaces.md`. It is information of its own and describes the library as a whole. Not taken: an object of its own for the registry.
8. **A storage root with an OCFL object at `snapshot/` is refused as `library_layout_unsupported`**, also beside a library aggregate. Not taken: reading past such an object. No command or route wrote that form.
9. **`filesquid-ocfl` gains a generic bounded discovery of object roots** (Task IO-1.9, OCFL-S-004). API-S-039 had said the engine stays unchanged.
10. **Hours, all proposed and not confirmed by the owner:** Task API-F2.39 20 hours, Task IO-1.9 10 hours, and 2 more hours for Task API-F2.37. Task FS-2.12 goes from 88 to 120 proposed hours.
11. **Wording in the vision and the PRD.** FE-033, the glossary entry and one sentence of F-042 called the snapshot a versioned OCFL object. They were reworded so that they do not contradict the decision. Not taken: leaving them for a later docs task.

## Sync Execution Report

ADR 042 → API-S-026, API-S-035, API-S-039, MD-S-012, OCFL-S-004, DE-S-009, DE-S-010 → SRS-F-042 → PRD F-042 → vision FE-033 and glossary → the plans named above. The root README's "About this project" was read and needs no change: it does not describe the snapshot.

## Checks

Run from the repository root on 2026-12-12, with `TMPDIR` set to a directory of this task on a memory-backed filesystem. The change scope is `rust:` and not `docs`, because the SRS and plan files of four crates changed and every file inside a crate belongs to it.

```text
$ bash scripts/changed_scope.sh
changed_scope: rust:filesquid-api,filesquid-cli,filesquid-desktop,filesquid-metadata,filesquid-native,filesquid-ocfl,filesquid-prov,filesquid-server (changed crates and npm suites: crates/api crates/desktop crates/metadata crates/ocfl)
rust:filesquid-api,filesquid-cli,filesquid-desktop,filesquid-metadata,filesquid-native,filesquid-ocfl,filesquid-prov,filesquid-server
```

Historical first-commit full-suite run (`5fdf61c`, the first commit of this branch, with a clean tree): its complete output is in [Task-docs-adr-042-snapshot-current-state-hook.txt](./Task-docs-adr-042-snapshot-current-state-hook.txt), added in review round 1. Later review-round commits are summarised below, and the head-commit `Test scope:` line lives in the pull request description, as [REVIEW.md](../../REVIEW.md) allows. It is the output as printed, except that three path prefixes of the machine it ran on are replaced by `<CARGO_TARGET_DIR>`, `<repo>` and `<TMPDIR>` and terminal colour codes are removed, because a walkthrough may hold no absolute machine path. The excerpt below is from the run before that commit, on the same tree: its output is 21,391 lines, so it is not copied whole here. The first 93 lines (steps 0 to 9, with the documentation verifiers) and the last lines are copied as printed. Between them the Cargo steps printed 446 `test result:` lines, 446 of them `ok`, with 6250 tests passed and 0 failed in all (counted from the output with `grep`), and the `@filesquid/ui` suite printed the Vitest totals shown below. Playwright and the packaged desktop window suite were not run: the hook skips them unless `FILESQUID_E2E=1` or `FILESQUID_DESKTOP_E2E=1` is set, as its output says. No coverage report was made: no coverage tool is approved for this repository.

```text
$ FULL=1 bash scripts/pre-commit.sh
changed_scope: full (FULL=1 is set)
========================================
Running Pre-Commit Hooks... (test scope: full)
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
✅ Traceability Validation passed: 102 PRD requirements, 91 resolved SRS references.
Starting Portable Documentation Validation...
✅ Portable Documentation validation passed.
Starting Workspace Boundary Validation...
✅ Workspace Boundary validation passed.
Starting logging rule validation...
✅ Logging rule validation passed (no relevant staged files).
Starting Format Validation...
🔍 Validating Rust formatting in ./apps/filesquid...
✅ ./apps/filesquid is properly formatted.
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
  duration_ms: 6.038672
  type: 'test'
  ...
# Subtest: ADR markdown hrefs reject absolute destinations
ok 2 - ADR markdown hrefs reject absolute destinations
  ---
  duration_ms: 0.16634
  type: 'test'
  ...
# Subtest: FileSquid ADRs 029-032 are indexed with the FileSquid header and expected status
ok 3 - FileSquid ADRs 029-032 are indexed with the FileSquid header and expected status
  ---
  duration_ms: 0.465545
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
# duration_ms 46.902369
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
checked 373 Markdown files: 0 broken link(s)
✅ Relative links and anchors passed.
🔍 FileSquid and ImageSquid document boundary...
checked 186 documents: 0 link(s) cross the FileSquid/ImageSquid boundary
✅ FileSquid and ImageSquid document boundary passed.
🔍 MVP queue, derived parts, checklist ticks and merge driver tests...
...................................................................................................................................
----------------------------------------------------------------------
Ran 131 tests in 7.349s

OK
✅ MVP queue, derived parts, checklist ticks and merge driver tests passed.
🔍 Derived progress parts...
✅ Derived progress parts passed.
🔍 Task cleanup...
✅ Task cleanup passed.
✅ Documentation validation passed.
Starting Change Scope Validation...
✅ Change scope validation passed (188 assertions).
[...]
Test Files  130 passed (130)
      Tests  2976 passed | 1 skipped (2977)
   Start at  17:17:01
   Duration  37.63s (transform 3.66s, setup 2.39s, import 14.77s, tests 41.81s, environment 40.26s)

✅ Vitest passed (41s).
ℹ️  Playwright e2e skipped for apps/filesquid/ui (set FILESQUID_E2E=1 to run).
ℹ️  Desktop packaged-window e2e skipped (set FILESQUID_DESKTOP_E2E=1 to run).
✅ Lint and test validation passed (test scope: full).
========================================
✅ All Pre-Commit Hooks Passed! Test scope: full (749s)
========================================
exit=0
```

## Review round 2

Addressed all four findings from the round-2 review on `cb3759f`:

1. **Metadata record read bound (`API-S-026`):** replaced the sentence that carried the retired 1 MiB snapshot-entity-file cap over to file and aggregate objects with the `metadata` store's 64 MiB record-size bound (`MAX_RECORD_BYTES`, which accommodates a virtual-collection aggregate record of up to 100,000 member identifiers) while keeping inventory digest verification for object files.
2. **Manifest entity count (`ADR 042`, `API-S-039`, `Task API-F2.39`):** added the required entity count to `snapshot.json` and specified that readers refuse a manifest declaring more than 1,000,000 entities before reading any shard (treating the snapshot as absent).
3. **Walkthrough run wording:** clarified that the `5fdf61c` output is the historical first-commit run and that the head-commit `Test scope:` line lives in the pull request description.
4. **Vision wording (`FE-033`):** reworded `FE-033` so it reflects that the derived snapshot is consistent when complete, or else absent or marked not current and rebuilt from the authoritative objects.

## Mocked Environment Variables

None.
