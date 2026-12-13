# Task API-F2.36 Conflict: the snapshot object outgrows the engine's inventory bound

Found on 2026-12-12 while taking the measurements of [Task API-F2.36](../plan.md) ([walkthrough](./Task-API-F2.36-Walkthrough.md#measurements)). For the owner's decision. Nothing was changed to work around it.

**Resolved 2026-12-12: option 2.** The derived snapshot is kept outside OCFL versioning, as one current state. Options 1 and 3 were not taken. The orchestrator decided it under the owner's authority for that run, not the owner in person, and it is the owner's to confirm or change. The decision and its details are in [ADR 042](../../../../../../resources/architecture/042-aggregate-objects-and-parent-links.md) (Status and Decisions 9, 11, 12, 13 and 15) and in [API-S-039](../srs.md). The work is [Task API-F2.39](../plan.md), and [Task IO-1.9](../../../ocfl/resources/plan.md) for the separate bound on the engine's root listing. The text below is the artifact as it was written.

## Conflict Description

A library's collection snapshot is one OCFL object with one logical file per entity, and every command writes one version of it. An OCFL inventory repeats the full state of every version, so the snapshot's `inventory.json` grows as versions × entity files. `filesquid-ocfl` refuses a single stored file of more than 8 MiB (`MAX_PUT_BYTES`), and the inventory is such a file. Once the inventory would pass 8 MiB the commit is refused (`LimitExceeded { what: "single put size", limit: 8388608 }`, answered as `unavailable`), and no later command on that library can write its snapshot version.

This holds for the snapshot-only layout on `main` today and for the derived snapshot of the aggregate layout alike. File objects and aggregate objects are not affected: each is small.

Measured:

- With the existing `commit_snapshot` on the in-memory backend: a snapshot of 1,000 file entities refused its 55th one-entity command, with the inventory at 8,360,167 bytes.
- With the aggregate profile on the filesystem backend: after an import of 10,000 files (one snapshot version of 10,000 entity files), a move and a reorder, the snapshot version of "hide 10,000 files" was refused.

The first measurement gives the cost: 8,360,167 bytes ÷ (1,000 entity files × 55 versions) is about 152 bytes of inventory for each entity file in each version's state. The version that first writes an entity file also adds its manifest line, of about the same size again. From those two figures, as estimates and not measurements:

- a library of 100 files accepts about 550 commands, one of 1,000 files 55 (measured), one of 10,000 files about 5;
- one version cannot hold more than about 27,000 new entity files (8 MiB ÷ about 304 bytes), so a snapshot of 100,000 files cannot be written at all.

A separate bound, not this one, refused the row's rebuild of a library of 100,000 files: the engine's listing of a storage root visits at most 1,000,000 directory entries (`MAX_WALK_ENTRIES`), and the read of the objects was refused there, before any snapshot was derived. The walkthrough lists it under "Known limits".

## PRD/SRS Reference

- [API-S-026](../srs.md): "A library's storage root MUST hold one collection-snapshot object at `snapshot/` ... with one logical file per entity" and "Reads MUST ... refuse a snapshot of more than 1,000,000 entities before reading them".
- [API-S-039](../srs.md): "A command MUST commit its object versions first and bring the snapshot up to date last under the same operation ID", and the plan row asks for "a snapshot rebuild of a library of 100,000 files".
- [PRD NFR-001](../../../../../../resources/prd.md#nfr-001-preservation-and-transactional-integrity).

## ADR Reference

- [ADR 042](../../../../../../resources/architecture/042-aggregate-objects-and-parent-links.md) Decision 11: "The snapshot object at `snapshot/` MUST hold no information of its own." Assumptions: "A metadata record is small, so one object version for each hidden, deleted, moved or reordered item is acceptable. The cost of a command that touches many items at once is measured in Task FS-2.12 before the gate."
- [ADR 023](../../../../../../resources/architecture/023-filesquid-ocfl-engine-and-parquet.md): the engine and its storage bounds.

The requirements assume a snapshot object that takes a version for every command of a library of up to 1,000,000 entities. The engine's bound allows a small fraction of that.

## Recommended Resolution

The snapshot is derived (ADR 042 Decision 11), so it does not need a history of its own. Three ways, for the owner to choose:

1. **Pack and recreate.** Keep the snapshot an OCFL object, pack the entities into a fixed number of shard files, and delete and recreate the snapshot object from the file and aggregate objects when its inventory nears the bound. Needs the owner's permission to delete and recreate that one object.
2. **Keep the derived snapshot outside OCFL versioning**: one current state beside the objects, replaced as a whole, with no versions.
3. **Raise or lift the inventory bound in `filesquid-ocfl`.** This only moves the limit, because the growth is versions × entity files.

Recommended: 1 or 2. Artifacts to update with the decision: ADR 042 (Decision 11 and Assumptions), API-S-026 and API-S-039, MD-S-012 if the namespace registry moves with it, the `canonical` module (`derived`, `profile`), Task API-F2.37, Task DE-1.10 and the `ocfl` module plan if option 3 is taken.

## Impact Assessment

- Until this is resolved, a library stops accepting commands after the number given above. A library of a few hundred files reaches it in ordinary use.
- Task API-F2.36 is recorded as done for what its row builds; its plan row names this bound as open.
- The MVP gate (Task FS-3.9) and the performance budgets of the foundation evidence cannot be met at their library sizes.
- Task API-F2.37 can move the commands onto the aggregate profile as planned, but they inherit the bound through the snapshot version each command writes.
- No committed object version is lost when the snapshot version is refused: the operation stays pending and resumable, and the objects stay the record.
