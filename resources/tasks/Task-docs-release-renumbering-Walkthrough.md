# Walkthrough: archive network releases first, later releases renumbered

Work on branch `docs/filesquid-network`, pull request 201, 2026-12-11. Documents only, and one comment in a desktop end-to-end spec.

## C-025: Release sequence

## What was decided

Two owner decisions of 2026-12-11 gave "Release 0.2.0" and "Release 0.3.0" two meanings. On `main` they named the first encrypted backup and the Ubuntu and Windows desktop releases. On this branch they named the archive node and the archive network ([C-070, C-089, C-095](../product-vision-archivesnetworkxyz.md#owner-decisions)). The owner settled it the same day, verbatim: "Option A for PR201". Option A as put to the owner, verbatim: "A. Archive network first. Node is 0.2.0, network is 0.3.0. Backup, desktop and accounts move to later numbers, for example 0.4.0, 0.5.0 and 0.6.0. Main's documents are renumbered, including your "Current milestone" table. The three pull requests merged today as "Release 0.2.0" work (#186, #187, #189) would be relabelled."

| Release | Scope | Gate | Number on `main` before |
|---|---|---|---|
| 0.1.0 | FileSquid MVP | Task FS-3.9 | 0.1.0 |
| 0.2.0 | One archive node | Task AN-1.9 | none |
| 0.3.0 | The archive network | Task AN-2.9 | none |
| 0.4.0 | Rows deferred from the MVP and the first encrypted backup | Task FS-4.3 | 0.2.0 |
| 0.5.0 | Ubuntu (GNOME) and Windows desktop releases | Task FS-3.11 | 0.3.0 |
| 0.6.0 | Accounts, billing and hosted preservation | Task FS-4.2 | 0.4.0 |
| 1.0.0 | Rest of phase F3R | Task FS-3.5 | 1.0.0 |
| 1.1.0 (planned) | Content Credentials, with ImageSquid | Task FS-C.3 | 1.1.0 |

The numbers 0.4.0, 0.5.0 and 0.6.0 were given to the owner as an example. They are the orchestrator's proposed numbering under the owner's option A, to be confirmed by the owner at merge.

## What changed

- **Merges.** `origin/main` was merged into the branch twice, each time by its own merge commit: `a6de531` merged `main` at `eb851e9`, and `731f528` merged `main` at `d3aa253`, after pull requests 209, 210 and 211 merged. Both sides' rows, ticks and decisions are kept. `resources/filesquid-orchestrator-status.md` stays deleted, as the branch left it. Phase F2 is 878 hours (786, plus 90 on the branch, plus 2 net on `main`), Task FS-2.10 is 93, the MVP about 1,269, phases F0 to F3 about 1,409 and the total about 3,097.
- **Task ID collision.** Both sides added a row named UI-F2.23 on 2026-12-11. The row merged on `main` (preview style assertions, Task FS-2.10) keeps the ID. This branch's row (the deletion warning on the built remove control, Task FS-2.12) is now **UI-F2.24** in the UI plan, the implementation plan and the checklist. [Task-docs-filesquid-network-Walkthrough.md](./Task-docs-filesquid-network-Walkthrough.md) was written before the rename and has a note at its top.
- **Quoted decisions.** Two owner decisions of 2026-12-11 that `main` quotes say "a Release 0.2.0 row" (UI-F2.23 and IS-F0.2). The quotes are unchanged, with a note beside each that this is Release 0.4.0 since the renumbering.
- **Renumbering.** Every "Release 0.2.0", "Release 0.3.0" and "Release 0.4.0" that came from `main` moved two numbers later. Every one that came from this branch names an archive network release and is unchanged.
- **Decision recorded** in the release sequence of the [implementation plan](../implementation-plan.md#release-sequence-assumptions-do-not-reorder), in [C-025](../product-vision.md#release-sequence), in a note on [C-070](../product-vision-archivesnetworkxyz.md#owner-decisions) and in `AGENTS.md` section 12.
- **Order sentences.** The plan's session procedure, phase order, phase F3 and phase F4 introductions, the checklist's section introductions and ADR 029 Decision 7 now put phases AN1 and AN2 between the MVP and phase F4.

## Every mention of Release 0.2.0 to 0.6.0

`git grep -cE 'Release 0\.[2-6]\.0'` on the result, lines per file:

| File | Lines | Treatment |
|---|---|---|
| `resources/implementation-plan.md` | 55 | Renumbered; decision recorded; order sentences amended |
| `resources/prd.md` | 18 | Renumbered; the archive rows of the release table keep 0.2.0 and 0.3.0 |
| `resources/implementation-plan-checklist.md` | 17 | Section headings and task labels renumbered; ArchiveNetwork section unchanged |
| `apps/filesquid/crates/api/resources/plan.md` | 12 | Renumbered |
| `resources/architecture.md` | 10 | Renumbered |
| `resources/product-vision-archivesnetworkxyz.md` | 9 | Unchanged (archive releases); note added to C-070 |
| `apps/filesquid/ui/resources/plan.md` | 8 | Renumbered; two "Release A" mentions written by this branch now say Release 0.4.0 |
| `resources/product-vision.md`, `resources/srs.md` | 4 each | Renumbered; the numbering sentence names the two archive releases |
| ADRs 029 and 035 | 4 each | Renumbered; ADR 029 Decision 7 amended |
| `resources/architecture/README.md` | 3 | Renumbered |
| ADRs 020 and 030, `apps/filesquid/crates/desktop/resources/plan.md`, `AGENTS.md` | 2 each | Renumbered |
| ADRs 032, 040 and 043, the `c2pa` and `ocfl` module plans | 1 each | Renumbered, except ADR 043 and ADR 032, which name Release 0.2.0 as the archive node |
| `apps/filesquid/crates/desktop/tests/e2e/specs/content-handles.e2e.mjs` | 1 | A comment: Release 0.3.0 became Release 0.5.0 |
| `apps/imagesquid/resources/plan.md` | 5 | Renumbered (the IS-F0.2 row that `main` added) |
| `.agents/kb/semantic-versioning.md` | 1 | Unchanged: "Release 0.2.0" is an example of the naming form |
| `.agents/rules/pr-review-loop.md` | 5 | **Not changed.** Only the owner edits its "Current milestone" section, so its second table still shows the earlier numbers until the owner updates it |
| `Task-docs-semantic-versioning-releases-Walkthrough.md`, `Task-docs-plan-rows-2026-12-11-Walkthrough.md`, `Task-API-F2.27-Walkthrough.md`, `Task-FS-2.4-Walkthrough.md`, `Task-FS-2.5-Walkthrough.md` | 5, 6, 1, 1, 1 | Not changed: walkthroughs keep the wording of their day, in which Release 0.2.0 is the backup release |

No script under `scripts/` prints a release number, so no generator or verifier changed.

## Left open

- The owner confirms the numbers 0.4.0, 0.5.0 and 0.6.0 at merge.
- The "Current milestone" section of `.agents/rules/pr-review-loop.md` is the owner's to update.
- Hours for phases AN1 and AN2 are not estimated.

## Verifier output

```
$ bash scripts/verify_docs.sh
✅ ADR structure (ISO 42010) passed.
FileSquid: 263 vision IDs, 263 allocated, 133 allocation rows
ImageSquid: 29 vision IDs, 29 allocated, 19 allocation rows
OK: every vision ID is allocated
✅ PRD allocation passed.
OK: every requirement is accounted for in a plan task
✅ Plan traceability passed.
checked 361 Markdown files: 0 broken link(s)
✅ Relative links and anchors passed.
checked 187 documents: 0 link(s) cross the FileSquid/ImageSquid boundary
✅ FileSquid and ImageSquid document boundary passed.
Ran 54 tests in 3.896s
OK
✅ MVP queue and merge driver tests passed.
✅ MVP progress bar passed.
✅ Task cleanup passed.
✅ Documentation validation passed.

$ bash scripts/verify_srs_traceability.sh
✅ Traceability Validation passed: 102 PRD requirements, 91 resolved SRS references.

$ bash scripts/verify_relative_links.sh
Starting Portable Documentation Validation...
(exit 0)
```

The pre-commit summary line (`Test scope:`) for the head commit is in the pull request description.
