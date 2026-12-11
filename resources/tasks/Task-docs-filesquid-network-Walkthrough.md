# Walkthrough: aggregate objects and parent links, recorded and added to the MVP plan

Note 2026-12-11: after this walkthrough was written, `main` gained its own row named UI-F2.23 and renumbered the releases. The row called UI-F2.23 below is now UI-F2.24, "Release A" is Release 0.4.0, and the hours moved ([walkthrough](./Task-docs-release-renumbering-Walkthrough.md)). The text below keeps the wording of its day.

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

They are written into [ADR 042](../architecture/042-aggregate-objects-and-parent-links.md) (Decisions 4, 8, 10, 11 and 13), API-S-039, MD-S-015, SRS-F-004, the OCFL principles page and the plan rows. The deletion warning needs a read-only deletion preview in the API and a confirmation dialog in the default UI, and an aggregate that never expires needs a permanent-deletion command for a user, so API-F2.37 goes from 24 to 28 hours, UI-F2.23 from 4 to 6 and UI-F2.17 (Release A) from 18 to 20. Task FS-2.12 is 88 proposed hours (82 before), phase F2 876, the MVP about 1,271, phases F0 to F3 about 1,407 and the total about 3,090. The progress bar reads 86%.

Two points were the orchestrator's proposal, and the owner confirmed them on 2026-12-11: "I confirm the 1,000 cap and aggregate_not_empty too":

1. The deletion warning lists at most 1,000 aggregates and states the total when there are more.
2. An aggregate cannot be permanently deleted while an object that has not been expired or permanently deleted still names it as parent (`aggregate_not_empty`).

The 90 added hours (88 in Task FS-2.12 and 2 on UI-F2.17 in Task FS-2.10) are also proposed. Review round 1 below added three more open points, and the owner confirmed them on 2026-12-11: "I confirm all three".

## Conflicts found and how they were handled

- **ADR 041 Decision 8** marks every file of a deleted collection deleted "in the same command and version". With state on each object there is no single version. Raised as open question 1 of ADR 042 and answered by the owner: the state is written on the aggregate, and everything beneath it counts as deleted.
- **Rows in flight.** API-F2.21 is open in a pull request and writes row facts on today's layout. It is left as it is, and API-F2.37 depends on it.
- **Code on `main`** implements the earlier layout. The upstream documents were changed on the owner's explicit instruction, and the OCFL principles page says the code has not caught up.

## Sync Execution Report

ADR 042 (new) → ADR 041 and ADR 010 (amended) → module SRS (API-S-039 new, API-S-026 amended, MD-S-015 new, DE-S-009 and DE-S-010 amended) → product SRS (SRS-F-004, SRS-F-008, SRS-F-042) → PRD (F-042) → product vision (terminology) → architecture section 4 → OCFL principles page → implementation plan, checklist and the five module plans. No BDD feature file was changed: the new requirements have no code yet, and each new module row's Agent Prompt invokes `@feature-writer` for its scenarios.

## Reference files the owner removed

The owner deleted seven files from `resources/references/` and asked that the deletions stick (verbatim: "I want my deletions to stick so please fix all the broken links before we attempt a commit"): `EU-AI-act-analysis.md`, `FileSquid backup design report.html`, `FileSquid backup design report.pdf`, `FileSquid backup product vision.md`, `FileSquid field media pipeline.html`, `filesquid-migration-playbook.md` and `rust-language-dev-briefing.md`. Nine links pointed at them, in the PRD (2), the architecture document (1), the product vision (1), ADR 012 (3) and two earlier walkthroughs (1 each). Each link is now plain text followed by "(removed from the repository on 2026-12-11)". No requirement text changed.

## Review round 1 (Cubic, 35 findings)

All 35 were valid in whole or in part and were fixed. Most were older sentences that still stated the snapshot-authority rule beside the new one. What changed beyond wording:

- **One deletion rule.** The older "Recently deleted" bullet of SRS-F-004 now states the aggregate-only rule. ADR 042 Decision 8 and API-S-039 separate an item's own deleted state, kept in its record, from its effective deleted state, derived from its nearest deleted ancestor and held only in the indexes. The expiry job uses the effective state.
- **Identifiers.** The library aggregate and the snapshot object would both have been `urn:uuid:<library-id>`. The snapshot becomes `urn:filesquid:snapshot:<library-id>`, in the form the history object uses (confirmed by the owner on 2026-12-11).
- **Expected revision.** The envelope keeps the field; it now carries the head version of the object the command changes, `0` for a new object and the library aggregate's head for a command on the library. API-S-002, API-S-011, API-S-019, API-S-025 and DE-S-010 are amended to match (confirmed by the owner on 2026-12-11).
- **PROV-O.** ADR 040, PRD F-067 and API-S-028 now except the derived snapshot's versions, as the owner agreed.
- **Empty folders.** A folder is an aggregate, so a new empty folder is persisted. PRD F-040, F-055 and F-062 and SRS-F-055 said it was not.
- **Listing order.** MD-S-015 defines the order key (1 to 64 bytes of `[0-9A-Za-z]`, placed between its neighbours' keys), so moving one item writes one record (form confirmed by the owner on 2026-12-11). API-F2.36 measures six cases, with a reorder and a hide of 10,000 files added.
- **Schema.** MD-S-008 names `filesquid.original.v2`. DE-1.10 names catalog schema v5 and its step from v4.
- **Row order.** UI-F2.23 leaned on surfaces that UI-F2.17 builds, and UI-F2.17 is Release A work. UI-F2.23 now changes only surfaces the MVP has (6 hours), and the collection-deletion confirmation of mockup 46, Delete permanently for an aggregate and the upload-surface refusals moved to UI-F2.17 (18 to 20 hours). API-F2.25 depends on API-F2.37. The API-F2.32 note no longer describes an order its dependencies rule out.
- **Hours.** Task FS-2.12 is 88 proposed hours and Task FS-2.10 is 89; the MVP is about 1,271 hours; phase F2 (876), phases F0 to F3 (about 1,407) and the total (about 3,090) are unchanged. The desktop plan's total was recounted from its rows: 673 hours, 498 unchecked and 175 checked. The 631 that stood there before this branch was already stale.
- **PRD.** A sentence repeated three times in the paragraph this branch edited is kept once. The repetition was there before this branch.

Owner points still open after this round, all marked in ADR 042: the cap of 1,000 aggregates in the deletion warning; refusing the permanent deletion of an aggregate that an unexpired item names as parent; the snapshot's new identifier; the form of the order key; the per-object meaning of the expected revision; and the proposed hours.

## Review round 2 (Cubic, 11 findings)

- **Architecture overview.** The import diagram, its completion note, the synchronization paragraph, the database decision, the deployment diagram and three table cells still called the snapshot canonical. They now say the file and aggregate objects are canonical and the snapshot is derived.
- **Snapshot identifier.** ADR 021 required a UUID in `urn:uuid:` form for collection-snapshot objects. It is amended by ADR 042 Decision 9, which the owner confirmed.
- **Purged members of a virtual collection.** ADR 042 Decision 10 and API-S-039 now say a listed member whose object is gone is skipped and dropped at the next write of that record. The owner confirmed it on 2026-12-11: "I confirm both".
- **Smaller corrections.** DE-S-010 rebuilds the file object identifier again; ADR 041's amendment says which items have no parent; ADR 040's amendment sits in date order; the critical path names Task FS-2.12; UI-F2.17's 2 added hours name the work they cover, without the warning dialog that UI-F2.23 builds; the 90 added hours are split into 88 and 2.
- **Already settled.** The count of open points and the 1,000 bound were settled by the owner's confirmations in commit 0902f225.

## Review round 3 (Cubic, 3 findings)

- **Bound.** The API-F2.37 row still called the 1,000 bound proposed. It now records the owner's confirmation.
- **Virtual collection parent.** ADR 042 Decision 4, API-S-039 and ADR 041's amendment now say a virtual collection's `parent_id` is empty. The owner confirmed it on 2026-12-11: "I confirm both".
- **Failed first attempt of commit 0902f225.** The first hook attempt failed in `filesquid-desktop`, in the scenario "A window that fell behind is told to reread" of `desktop_transport_F-057.feature` (step at line 40: "Step panicked. Captured output: an event"; 70 of 71 scenarios passed). The second attempt passed on the same tree. This is the scenario of the open row [DE-F3.6](../../apps/filesquid/crates/desktop/resources/plan.md), whose cause is not yet found, so the run counts as one more occurrence of that flaky test and the row stays open. An earlier note on the pull request named `collection_move_revision_API-S-011.feature` instead. That was wrong: its "Background step failed" lines are printed 214 times in every passing run of this branch as well, and the failing run stopped in the desktop tests.

## Verification

Run on the working tree of the review-round commit. The Markdown file count includes two untracked local files that are not part of this branch.

```text
$ bash scripts/verify_docs.sh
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
checked 336 Markdown files: 0 broken link(s)
✅ Relative links and anchors passed.
🔍 FileSquid and ImageSquid document boundary...
checked 184 documents: 0 link(s) cross the FileSquid/ImageSquid boundary
✅ FileSquid and ImageSquid document boundary passed.
🔍 MVP queue and merge driver tests...
Ran 54 tests in 5.855s
OK
✅ MVP queue and merge driver tests passed.
🔍 MVP progress bar...
✅ MVP progress bar passed.
🔍 Task cleanup...
✅ Task cleanup passed.
✅ Documentation validation passed.
```

Pre-commit hook summary lines. The scope names Rust crates and the UI package because plan and SRS files live under `apps/`; no source file changed.

```text
commit 134f2507: ✅ All Pre-Commit Hooks Passed! Test scope: rust:filesquid-api,filesquid-cli,filesquid-desktop,filesquid-metadata,filesquid-native,filesquid-server npm:apps/filesquid/ui (494s)
commit d5f70fd5: ✅ All Pre-Commit Hooks Passed! Test scope: rust:filesquid-api,filesquid-cli,filesquid-desktop,filesquid-metadata,filesquid-native,filesquid-server npm:apps/filesquid/ui (362s)
commit d5f70fd5, FULL=1: ✅ All Pre-Commit Hooks Passed! Test scope: full (407s)
commit 33226217: ✅ All Pre-Commit Hooks Passed! Test scope: rust:filesquid-api,filesquid-cli,filesquid-desktop,filesquid-metadata,filesquid-native,filesquid-server npm:apps/filesquid/ui (426s)
commit 0902f225: ✅ All Pre-Commit Hooks Passed! Test scope: rust:filesquid-api,filesquid-cli,filesquid-desktop,filesquid-metadata,filesquid-native,filesquid-server npm:apps/filesquid/ui (395s, second attempt)
commit d11162bd: ✅ All Pre-Commit Hooks Passed! Test scope: rust:filesquid-api,filesquid-cli,filesquid-desktop,filesquid-metadata,filesquid-native,filesquid-server npm:apps/filesquid/ui (363s)
commit b34e247f: ✅ All Pre-Commit Hooks Passed! Test scope: rust:filesquid-api,filesquid-cli,filesquid-desktop,filesquid-metadata,filesquid-native,filesquid-server npm:apps/filesquid/ui (366s)
```

The summary line of the latest commit is recorded in the pull request, because a commit cannot contain the output of its own hook run.
