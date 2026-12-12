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
- **No deposit.** The member is absent. No empty string, `null` or placeholder. A reader treats absence as "not delivered by a deposit" and infers nothing from other fields. A reconstructed record never carries it.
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

No test suite ran: the change scope is `docs`. `bash scripts/pre-commit.sh` on the head commit:

```text
HOOK_OUTPUT
```
