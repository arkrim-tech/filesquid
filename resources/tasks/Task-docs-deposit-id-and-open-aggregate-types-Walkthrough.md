# Task docs/deposit-id-and-open-aggregate-types: Walkthrough

Branch `docs/deposit-id-and-open-aggregate-types`. Documentation only: no source, contract or test changed. TDD-ENFORCE: Not applicable - documentation updates.

## What changed

Three owner decisions of 2026-12-11 are recorded and carried through the documents.

1. **The deposit link.** Owner decisions, verbatim: "yes, add it with the field name upload_id", then "yes, rename both to deposit and deposit_id". Each version of a file that a deposit commits carries `deposit_id` in that version's provenance record. It names the aggregate of the deposit that delivered the version, and it is separate from the single `parent_id`. The aggregate of a deposit has the type `deposit`, not `upload`. "Upload" names only the act of sending and a single network session.
2. **Open aggregate types.** Owner decision, verbatim: "an album is one type of aggregate object and like every aggregate object, its identifier it is an option for a parent_id value. This allows for any user-defined hierarchies, the vocabulary for aggregate object types is open." [ADR 042](../architecture/042-aggregate-objects-and-parent-links.md) Decision 2 is amended. The two refusals of its Decision 4 are kept: a `library` aggregate and a `virtual-collection` aggregate are not named as a parent. `parent_id` stays single-valued.
3. **Four constraint IDs removed from the network vision.** The revised [ArchivesNetworkXYZ vision](../product-vision-archivesnetworkxyz.md) no longer lists C-068, C-069, C-090 and C-095. The owner confirmed that the removal was intended and that the four decisions still hold, verbatim: "they still hold, remove the dangling IDs". Citations of those IDs are removed, and the statements they supported are unchanged.

The branch also carries the revised vision with its diagrams under `resources/assets/archivesnetworkxyz/`.

## Sync Execution Report

| Document | Change |
|---|---|
| [ADR 042](../architecture/042-aggregate-objects-and-parent-links.md) | Decision 2 states an open type vocabulary; the owner's decision is quoted in Status |
| [ADR 043](../architecture/043-archive-node-and-network-deployments.md) | The open point on aggregate types is marked decided; the list of recorded decisions names only IDs that exist |
| [ADR 029](../architecture/029-filesquid-unified-product-and-distributions.md) | The amendment line cites C-070 and states the deferred-rows decision in words |
| ADRs 009, 044 and 045 | Links point at the vision's renamed headings |
| [PRD](../prd.md) | F-004 gains the open-vocabulary criterion, with the two parent exclusions and the rule that a file's parents reach a collection; F-069 gains the `deposit_id` criterion; the allocation rows of the removed IDs are deleted |
| [SRS](../srs.md) | SRS-F-004 gains the open-vocabulary rule; SRS-F-069 gains the "Deposit link" rule |
| [Implementation plan](../implementation-plan.md) | Two task descriptions say `deposit`; citations of the removed IDs are dropped |
| [ArchivesNetworkXYZ vision](../product-vision-archivesnetworkxyz.md) | Terminology defines the `deposit` aggregate and `deposit_id`; open question 11 is marked decided |
| [FileSquid vision](../product-vision.md) and `AGENTS.md` section 12 | One citation each: C-095 dropped, anchor repointed |

The root README's "About this project" section was reviewed and needs no change.

## Links repointed

The revised vision renamed two headings. Every link to them was repointed: `#owner-decisions` to `#design-decisions`, and `#sovereignty-exit-sync-and-vps-nodes-new-in-this-revision-accepted` to `#sovereignty-exit-sync-and-vps-nodes`. Citations that named only a removed ID were replaced by the dated phrase "owner decision" and carry no link.

## Open after this change

- [ADR 040](../architecture/040-prov-o-history.md) and the `prov` module SRS do not yet define a term for `deposit_id`. The profile's other terms are written in camel case, so its spelling inside the JSON-LD record is still to be settled.
- What a version that no deposit delivered carries is open. The SRS and PRD state it as open and no longer require an absent `deposit_id`.
- ADR 042 Decision 4 gains a refusal that follows from its Decision 5: a file's chain of parents must reach a collection. It was added in review round 1 and the owner has not confirmed it.
- The three decisions that lost their allocation rows in the PRD (formerly C-068, C-069 and C-090) are now traced only by the dated phrase "owner decision 2026-12-11".

## Validation

`bash scripts/pre-commit.sh` on the head commit:

```text
✅ Lint and test validation passed (test scope: docs).
✅ All Pre-Commit Hooks Passed! Test scope: docs
```

## Follow-up after the merge

Pull request 217 was merged before the reviewer's second review of its head commit arrived. That review raised six findings on the documents, and branch `docs/deposit-id-review-follow-up` fixes them:

- [ADR 042](../architecture/042-aggregate-objects-and-parent-links.md) Decision 2 says the open type vocabulary is a rule of the record format and leaves ADR 041 Decision 4 unchanged: writes still name a collection or a folder.
- [ADR 043](../architecture/043-archive-node-and-network-deployments.md) qualifies its summary with the parent exclusions and the collection rule of ADR 042 Decision 4.
- The [network vision](../product-vision-archivesnetworkxyz.md) says `deposit_id` is kept only in the provenance record and is separate from `parent_id`, that its terminology table governs where it defines a name the FileSquid vision also defines, such as collection, and that FileSquid's other names keep their meaning.
- Two links in the [release renumbering walkthrough](./Task-docs-release-renumbering-Walkthrough.md) point at the vision's renamed heading, and its citation no longer names C-095.
- The owner removed `resources/architecture-Rust-in-FileSquid.html`. No document linked it. The first follow-up commit also removed `resources/capability-register.md` and `resources/foundation-evidence.md`; the reviewer pointed out that [PRD F-040](../prd.md#f-040-compatibility-and-parity-register), RC-008 and [Task 0.8](../implementation-plan.md#task-0.8) still require them, and the owner decided to restore both (verbatim: "Restore both files"). The second commit restores them, with the README, the implementation plan and the Task 0.8 walkthrough as they were on `main`.

`bash scripts/pre-commit.sh` on the follow-up commit:

```text
✅ All Pre-Commit Hooks Passed! Test scope: docs
```
