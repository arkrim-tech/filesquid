# Task FS-2.12 Walkthrough: Aggregate objects and parent links

Global task [Task FS-2.12](../../../../../../resources/implementation-plan.md#task-fs-2.12), closed on branch `feat/fs-3.9-mvp-gate-macos` (2026-12-15 UTC) after all seven module rows merged into `main` (verified at `origin/main` commit `a81f4cec`). Decision: [ADR 042](../../../../../../resources/architecture/042-aggregate-objects-and-parent-links.md) (including the 2026-12-12 Decision 11 amendment moving the derived snapshot outside OCFL versioning).

## Completed Module Rows

All seven module rows of `Task FS-2.12` were implemented under TDD in dependency order, reviewed, and merged to `main`:

| Order | Module Row | Scope Delivered | Module Walkthrough |
|---|---|---|---|
| 1 | `MD-0.11` | `ItemState` (`parent_id`, `hidden`, `deleted_at`/`purge_after`, bytewise order key), `filesquid.original.v2` (with `dcterms:isPartOf` parity and `v1` refusal), `filesquid.aggregate.v1` (`library`, `collection`, `folder`, `virtual-collection`, open type vocabulary), and OCFL store rebase/conflict checks | [Task-MD-0.11-Walkthrough.md](../../../metadata/resources/tasks/Task-MD-0.11-Walkthrough.md) |
| 2 | `API-F2.36` | Aggregate OCFL application profile (`files/<id>`, `aggregates/<id>`), parent-link and depth-16 hierarchy rules, derived facts, single-version moves/renames, legacy `snapshot/` refusal, and initial 7 acceptance measurements | [Task-API-F2.36-Walkthrough.md](./Task-API-F2.36-Walkthrough.md) |
| 3 | `IO-1.9` | Generic bounded paged object-root discovery (`StorageRoot::discover`, `ObjectRootDiscovery::next_page`) descending one directory level at a time without reading inside objects, accepting `extensions/` at the storage root, and opening 100,000 objects on memory and filesystem backends | [Task-IO-1.9-Walkthrough.md](../../../ocfl/resources/tasks/Task-IO-1.9-Walkthrough.md) |
| 4 | `API-F2.39` | Current-state sharded derived snapshot (`filesquid.snapshot.v3`) under `extensions/filesquid-snapshot/` (4,096 shards, CAS rebase, crash resume, stale-on-overflow, 1,000,000 entity bound, no OCFL `snapshot/` object) and re-run of all 7 acceptance measurements with zero refusals | [Task-API-F2.39-Walkthrough.md](./Task-API-F2.39-Walkthrough.md) |
| 5 | `API-F2.37` | `ProfileCatalog` library commands and routes on the aggregate layout, namespace registry moved to `aggregates/<library-id>` with `CommandEnvelope`, deletion preview (`GET /api/v1/recently-deleted/deletion-preview`, 1,000 cap), confirmed delete and permanent purge of non-expiring aggregates, 7 ADR 042 `ErrorSubCode` variants, and OpenAPI `0.47.0` | [Task-API-F2.37-Walkthrough.md](./Task-API-F2.37-Walkthrough.md) |
| 6 | `DE-1.10` | `filesquid-native` SQLite catalog schema v6, aggregate-backed reconcile and crash resume, strict `library_layout_unsupported` refusal before migration (removing the temporary legacy bridge in `filesquid-desktop`), and non-expiring aggregate expiry rules | [Task-DE-1.10-Walkthrough.md](../../../desktop/resources/tasks/Task-DE-1.10-Walkthrough.md) |
| 7 | `UI-F2.24` | `FileSquidClient` `ErrorSubCode` and HTTP 409 conflict preservation, unsupported-layout refusal on open/recover without retry loop, deletion-preview confirmation dialog on the built remove control, all four parent-refusal messages in move dialogs, and matching FileSquid/ImageSquid label keys | [Task-UI-F2.24-Walkthrough.md](../../../../ui/resources/tasks/Task-UI-F2.24-Walkthrough.md) |

## SRS-F-004: Collections, folders and navigation

- Covered by [SRS-F-004](../../../../../../resources/srs.md#srs-f-004-collections-folders-and-navigation), [API-S-039](../srs.md), [MD-S-015](../../../metadata/resources/srs.md), and [UI-S-029](../../../../ui/resources/srs.md).
- Every library, collection, folder, and virtual collection is an aggregate OCFL object at `aggregates/<aggregate-id>`; every file and aggregate stores its single `parent_id` in its own record (depth limit 16), and virtual collections hold an ordered member reference list without becoming parents.
- Moving or renaming a file or folder writes one OCFL version of the moved object only.

## SRS-F-042: OCFL preservation and portable recovery

- Covered by [SRS-F-042](../../../../../../resources/srs.md#srs-f-042-ocfl-preservation-and-portable-recovery), [RC-010](../../../../../../resources/prd.md#rc-010-complete-ocfl-preservation-and-independent-recovery), [NFR-001](../../../../../../resources/prd.md#nfr-001-preservation-and-transactional-integrity), [OCFL-S-004](../../../ocfl/resources/srs.md), [API-S-026](../srs.md), [API-S-039](../srs.md), [DE-S-009](../../../desktop/resources/srs.md), and [DE-S-010](../../../desktop/resources/srs.md).
- The derived snapshot under `extensions/filesquid-snapshot/` holds no independent state: deleting it from an ordinary copy of the storage root rebuilds both the derived snapshot and the SQLite catalog index identically from `files/<id>` and `aggregates/<id>` objects alone, and the storage root validates as OCFL 1.1 before and after.
- Legacy snapshot-only storage roots (`snapshot/` OCFL object) are refused with `409 conflict` (`library_layout_unsupported`) before any migration and left byte-for-byte unchanged.

## SRS-F-008: Deletion, hidden files and duplicate review

- Covered by [PRD F-008](../../../../../../resources/prd.md#f-008-deletion-hidden-files-and-duplicate-review), [API-S-039](../srs.md), [API-S-026](../srs.md), [DE-S-009](../../../desktop/resources/srs.md), and [UI-S-029](../../../../ui/resources/srs.md).
- Deleting a collection or folder marks that aggregate only, counts descendants as effectively deleted, requires confirmation after `GET /api/v1/recently-deleted/deletion-preview` (listing other aggregates up to the 1,000 cap with total), and never expires aggregates automatically. Permanent deletion (`PurgeAggregate`) requires confirmation and is permitted for any aggregate that is deleted (either directly or effectively through a deleted ancestor) and has no live children, refusing non-empty aggregates with `409 conflict` (`aggregate_not_empty`).

## SRS-F-052: Metadata module

- Covered by [MD-S-015](../../../metadata/resources/srs.md), [MD-S-008](../../../metadata/resources/srs.md), [MD-S-012](../../../metadata/resources/srs.md), and [API-S-035](../srs.md).
- `filesquid.original.v2` and `filesquid.aggregate.v1` store item state and descriptive statements with byte-for-byte round-trip fidelity, `OriginalName` scrubbing on outgoing copies, and `metadata/namespaces.md` persisted on the library aggregate (`aggregates/<library-id>`).

## SRS-F-067: PROV-O history of every version and change

- Covered by [API-S-028](../srs.md) and [ADR 040](../../../../../../resources/architecture/040-prov-o-history.md).
- Every committed file or aggregate object version writes its PROV-O record (`provenance/vN.jsonld`) in the same OCFL version; no-op and refused commands write zero object versions and zero PROV-O records.

## Seven Acceptance Measurements (`API-F2.36` vs `API-F2.39`)

Side-by-side comparison of the seven acceptance measurements from [Task-API-F2.36-Walkthrough.md](./Task-API-F2.36-Walkthrough.md) (OCFL snapshot object, Linux tmpfs) and [Task-API-F2.39-Walkthrough.md](./Task-API-F2.39-Walkthrough.md) (current-state sharded snapshot under `extensions/filesquid-snapshot/`, macOS APFS SSD with per-write `sync_all()`):

| # | Measurement | `API-F2.36` (OCFL snapshot object, tmpfs) | `API-F2.39` (current-state sharded snapshot, APFS SSD) |
|---|---|---|---|
| 1 | Import of 10,000 files into one folder | `26.048 s` (`10.368 s` object versions, `15.681 s` snapshot); `10,000` object versions; `1` snapshot version writing `10,000` entity files | `998.900 s` (`975.277 s` object versions, `23.623 s` snapshot); `10,000` object versions; `0` snapshot versions, `4,096` shards written |
| 2 | Moving a folder of 10,000 files | `0.584 s` (`0.003 s` object versions, `0.582 s` snapshot); `1` object version; `1` snapshot version writing `1` entity file | `0.070 s` (`0.056 s` object versions, `0.014 s` snapshot); `1` object version; `0` snapshot versions, `1` shard written |
| 3 | Moving one item to a new position in a folder of 10,000 | `0.697 s` (`0.002 s` object versions, `0.696 s` snapshot); `1` object version; `1` snapshot version writing `1` entity file | `0.074 s` (`0.057 s` object versions, `0.016 s` snapshot); `1` object version; `0` snapshot versions, `1` shard written |
| 4 | Hiding 10,000 selected files | **REFUSED** (`unavailable`, inventory > 8 MiB bound after `33.436 s`: `16.537 s` objects, `16.899 s` snapshot; `10,000` object versions committed, `0` snapshot versions) | **PASSED** — `719.006 s` (`694.383 s` object versions, `24.623 s` snapshot); `10,000` object versions; `0` snapshot versions, `4,096` shards written |
| 5 | Deleting a collection of 10,000 files | **REFUSED** (`unavailable`, inventory > 8 MiB bound after `18.057 s`: `0.009 s` objects, `18.048 s` snapshot; `1` object version committed, `0` snapshot versions) | **PASSED** — `24.361 s` (`0.078 s` object versions, `24.283 s` snapshot); `1` object version; `0` snapshot versions, `4,096` shards written |
| 6 | Snapshot rebuild of a library of 10,000 files | `29.703 s` (`0.000 s` object versions, `29.703 s` snapshot); `1` snapshot version writing `10,004` entity files | **PASSED** — `29.562 s` (`0.000 s` object versions, `29.562 s` snapshot); `0` snapshot versions, `4,096` shards written |
| 7 | Snapshot rebuild of a library of 100,000 files | **REFUSED** (`unavailable` after `2.645 s`: root listing > 1,000,000 entries) | **PASSED** — `166.806 s` (`0.000 s` object versions, `166.806 s` snapshot); `0` snapshot versions, `4,096` shards written (via `IO-1.9` paged discovery) |

All seven measurements passed in `API-F2.39` with **zero refusals**, **zero stale transitions**, and **zero pending operations**.

## Workspace Verification

Baseline verification on macOS `26.7.3` (`arm64`) against `origin/main` (`a81f4cec`, which holds all source code unchanged by this documentation-only PR) as recorded in [Task-FS-3.9-Walkthrough.md](../../../../../../resources/tasks/Task-FS-3.9-Walkthrough.md):

- `cargo test --workspace --locked`: 241 test suites, `3,209 passed`, `0 failed`, `3 ignored`.
- `npm test` (`apps/filesquid/ui`): `133` test files, `3,009 passed`.
- Head-commit gate (`FULL=1 bash scripts/pre-commit.sh`, recorded in the PR description): `✅ All Pre-Commit Hooks Passed! Test scope: full`.
