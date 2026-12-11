# Walkthrough: aggregate objects and parent links, recorded and added to the MVP plan

Branch: `docs/filesquid-network`. Documentation only; no code, contract or test changed. TDD-ENFORCE: Not applicable - documentation update.

## Owner decision (2026-12-11, verbatim)

The owner was shown today's library layout beside the layout that FileSquid's first networked deployment needs:

| Topic | FileSquid today | Network design |
|---|---|---|
| Folder or collection | Exists only in the snapshot | Its own OCFL object holding metadata and provenance |
| A file's place | Recorded in the snapshot | parent_id in the file's own metadata record |
| The snapshot | The authority for the hierarchy | An index rebuilt from parent links, with no information of its own |
| A move | Changes the snapshot only | Writes a new version of the moved object's record |

The owner's answer: "Yes. I accept and want this built into the MVP roadmap".

The owner then answered four questions the table left open:

- Where hide state, deleted state and listing order live: "In its own record" — "Each file or aggregate keeps these in its own metadata record, next to parent_id. Hiding, deleting or reordering writes a new version of that one object. The snapshot stays fully rebuildable."
- Where the library's own facts live: "A library aggregate" — "One aggregate object of a reserved type 'library' holds them. Top-level collections still have an empty parent_id, so the hierarchy matches the network design."
- Where virtual collections live: "Aggregate with a member list" — "A virtual collection is an aggregate object of its own type whose record lists its members in order. It is a reference list, not a parent, so 'one parent per object' still holds."
- What happens to libraries in today's layout: "No migration" — "No library holds real data before the MVP ships. The new layout replaces the old one, and an old-layout library is refused with a clear message. Test libraries are recreated."

## What changed

**Decision record.** A search of `resources/architecture/` for "aggregate", "parent_id" and "isPartOf" found no ADR that governs this; [ADR 041](../architecture/041-owner-folder-libraries-and-home-collections.md) Decision 5 said the opposite ("The snapshot is the source of truth"). The decision is a new ADR, [ADR 042](../architecture/042-aggregate-objects-and-parent-links.md), with the nine ISO 42010 items. ADR 041 and [ADR 010](../architecture/010-ocfl-1-1-dual-profile.md) each carry an amendment note in their Status, and the [ADR index](../architecture/README.md) has the new row and the two amended rows.

**Requirements (RFC 2119, two-way traceability).**

- New [API-S-039](../../apps/filesquid/crates/api/resources/srs.md): aggregate objects, types, parent links and their refusals, derived home collection and logical path, one version per changed object, item state in the item's record, the library aggregate, virtual collections, the derived snapshot and its rebuild, per-object concurrency, and the refusal of the earlier layout.
- [API-S-026](../../apps/filesquid/crates/api/resources/srs.md) opens with an amendment clause that says which of its statements API-S-039 now governs and which stand.
- New [MD-S-015](../../apps/filesquid/crates/metadata/resources/srs.md): `parent_id`, hidden, deleted and order fields in the file record (`filesquid.original.v2`) and the aggregate record (`filesquid.aggregate.v1`).
- [DE-S-009](../../apps/filesquid/crates/desktop/resources/srs.md) and [DE-S-010](../../apps/filesquid/crates/desktop/resources/srs.md) each open with an amendment clause: the index is rebuilt from the objects, the intent names objects and expected versions, and an earlier-layout folder is refused.
- Product SRS: a bullet in [SRS-F-004](../srs.md#srs-f-004-collections-folders-and-navigation) and in [SRS-F-042](../srs.md#srs-f-042-ocfl-preservation-and-portable-recovery), and the retention bullet of SRS-F-008 now places a library's period in its library aggregate.
- PRD [F-042](../prd.md#f-042-ocfl-preservation-and-portable-recovery): the collection-snapshot criterion now states aggregate objects, parent links and the derived snapshot. No requirement was added or removed, so the README "About this project" section needs no update.
- [Product vision](../product-vision.md) terminology: the definition of an OCFL snapshot is corrected and "aggregate object" is defined.
- [Architecture](../architecture.md) section 4, "OCFL roots and objects": one sentence.
- [OCFL principles page](../ocfl-principles.md): layout, object granularity and deletion revised, with a note that the code on `main` still writes the earlier layout.

**Plan.**

- New global [Task FS-2.12](../implementation-plan.md#task-fs-2.12) in phase F2, in the MVP. Task FS-3.9 depends on it, and the gate's evidence list names it.
- New module rows: [MD-0.11](../../apps/filesquid/crates/metadata/resources/plan.md) (10 hours), [API-F2.36](../../apps/filesquid/crates/api/resources/plan.md) (28), [API-F2.37](../../apps/filesquid/crates/api/resources/plan.md) (24), [DE-1.10](../../apps/filesquid/crates/desktop/resources/plan.md) (16) and [UI-F2.23](../../apps/filesquid/ui/resources/plan.md) (4). All 82 hours are proposed and not yet confirmed by the owner.
- Layout notes on the open rows that write hierarchy to the snapshot: API-F2.21, API-F2.32, API-F2.25 and API-F2.22.
- Phase F2 goes from 786 to 868 hours, the MVP from about 1,183 to about 1,265, phases F0 to F3 from about 1,317 to about 1,399, the total from about 3,000 to about 3,080 and the desktop plan from 631 to 647.
- The [checklist](../implementation-plan-checklist.md) has Task FS-2.12 as item 26, before the installer and the gate, and the progress bar was redrawn (93% before). These first figures were revised the same day by the owner's answers below.

## Owner answers to the open questions (2026-12-11, verbatim)

- Question 1, deleting a collection or folder that still holds items: "Yes, deleting an aggregate deletes the files that list it as a parent_id, a warning should be displayed first, including a list of all other aggregates that the file is a member of"
- Question 2, the depth limit: "make it 16"
- Question 3, no history on the snapshot: "agreed"
- Question 4, expiry of an aggregate: "Dont expire an aggregate, even if it has 0 children. Only a user can make that decision."
- Question 5, the refusal code `library_layout_unsupported`: "sure"
- Question 6, at most 100,000 members in a virtual collection: "sure"

They are written into [ADR 042](../architecture/042-aggregate-objects-and-parent-links.md) (Decisions 4, 8, 10, 11 and 13), API-S-039, MD-S-015, SRS-F-004, the OCFL principles page and the plan rows. The deletion warning needs a read-only deletion preview in the API and a confirmation dialog in the default UI, and an aggregate that never expires needs a permanent-deletion command for a user, so API-F2.37 goes from 24 to 28 hours and UI-F2.23 from 4 to 8. Task FS-2.12 is 90 proposed hours (82 before), phase F2 876, the MVP about 1,273, phases F0 to F3 about 1,407 and the total about 3,090. The progress bar reads 86%.

Two points remain the orchestrator's proposal, owner to confirm:

1. The deletion warning lists at most 1,000 aggregates and states the total when there are more.
2. An aggregate cannot be permanently deleted while an object that has not been expired or permanently deleted still names it as parent (`aggregate_not_empty`).

The 90 hours are also proposed.

## Conflicts found and how they were handled

- **ADR 041 Decision 8** marks every file of a deleted collection deleted "in the same command and version". With state on each object there is no single version. Raised as open question 1 of ADR 042 and answered by the owner: the state is written on the aggregate, and everything beneath it counts as deleted.
- **Rows in flight.** API-F2.21 is open in a pull request and writes row facts on today's layout. It is left as it is, and API-F2.37 depends on it.
- **Code on `main`** implements the earlier layout. The upstream documents were changed on the owner's explicit instruction, and the OCFL principles page says the code has not caught up.

## Sync Execution Report

ADR 042 (new) → ADR 041 and ADR 010 (amended) → module SRS (API-S-039 new, API-S-026 amended, MD-S-015 new, DE-S-009 and DE-S-010 amended) → product SRS (SRS-F-004, SRS-F-008, SRS-F-042) → PRD (F-042) → product vision (terminology) → architecture section 4 → OCFL principles page → implementation plan, checklist and the five module plans. No BDD feature file was changed: the new requirements have no code yet, and each new module row's Agent Prompt invokes `@feature-writer` for its scenarios.

## Reference files the owner removed

The owner deleted seven files from `resources/references/` and asked that the deletions stick (verbatim: "I want my deletions to stick so please fix all the broken links before we attempt a commit"): `EU-AI-act-analysis.md`, `FileSquid backup design report.html`, `FileSquid backup design report.pdf`, `FileSquid backup product vision.md`, `FileSquid field media pipeline.html`, `filesquid-migration-playbook.md` and `rust-language-dev-briefing.md`. Nine links pointed at them, in the PRD (2), the architecture document (1), the product vision (1), ADR 012 (3) and two earlier walkthroughs (1 each). Each link is now plain text followed by "(removed from the repository on 2026-12-11)". No requirement text changed.

## Verification

```text
$ bash scripts/verify_docs.sh
✅ PRD allocation passed.
🔍 Plan traceability...
OK: every requirement is accounted for in a plan task
✅ Plan traceability passed.
🔍 Relative links and anchors...
checked 336 Markdown files: 0 broken link(s)
✅ Relative links and anchors passed.
🔍 FileSquid and ImageSquid document boundary...
checked 190 documents: 0 link(s) cross the FileSquid/ImageSquid boundary
✅ FileSquid and ImageSquid document boundary passed.
🔍 MVP queue and merge driver tests...
Ran 54 tests in 6.276s
OK
✅ MVP queue and merge driver tests passed.
🔍 MVP progress bar...
✅ MVP progress bar passed.
🔍 Task cleanup...
✅ Task cleanup passed.

$ bash scripts/verify_srs_traceability.sh
✅ Traceability Validation passed: 96 PRD requirements, 85 resolved SRS references.
```

The pre-commit hook's summary line is recorded in the pull request.
