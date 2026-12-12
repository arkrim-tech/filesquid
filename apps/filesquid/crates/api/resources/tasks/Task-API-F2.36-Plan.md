# Task API-F2.36 Plan: Aggregate objects, parent links and the derived snapshot in the profile

Module row of global Task FS-2.12 ([plan](../plan.md)). Requirements: [API-S-039](../srs.md), [API-S-026](../srs.md), [API-S-028](../srs.md), [API-S-011](../srs.md), [MD-S-015](../../../metadata/resources/srs.md), [ADR 042](../../../../../../resources/architecture/042-aggregate-objects-and-parent-links.md), [PRD F-042](../../../../../../resources/prd.md#f-042-ocfl-preservation-and-portable-recovery), [PRD F-004](../../../../../../resources/prd.md#f-004-collections-folders-and-navigation). Feature file: `tests/features/aggregate_objects_and_derived_snapshot_API-S-039.feature`.

## Approach

The profile of the new layout is added to the `canonical` module of `filesquid-api`. It is generic over the host's storage backend and does no storage I/O of its own. `filesquid-ocfl` and `filesquid-metadata` are not changed.

| File | Holds |
|---|---|
| `src/canonical/aggregate.rs` | Pure layout: the aggregate object root, identifier and record path, and the snapshot identifier |
| `src/canonical/hierarchy.rs` | Pure: the in-memory library index, the parent rules, home collection, collection logical path, effective deleted state, sibling numbering |
| `src/canonical/derived.rs` | Pure: the derived snapshot's entities, their encoding, and the difference between an index and a stored snapshot |
| `src/canonical/refusal.rs` | The refusals with their fixed codes and their journal entries |
| `src/canonical/profile.rs` | Storage through the backend: create the library aggregate, commit an aggregate or file record, read every object, bring the snapshot up to date, resume, rebuild, refuse the earlier layout |
| `tests/unit/aggregate_profile.rs` | Unit and integration tests against the in-memory backend |
| `tests/performance/aggregate_profile.rs` | The six measurements, ignored by default |

The commands and routes still write the snapshot of the earlier layout. Moving them is Task API-F2.37, so this task adds the profile beside the functions they call and removes none of them.

## Constraints taken from the requirements

Layout:

- One aggregate object for the library and for each collection, folder and virtual collection, at `aggregates/<aggregate-id>`, identifier `urn:uuid:<aggregate-id>` (UUID v4). The library aggregate's identifier is the library's.
- An aggregate object holds only `metadata/<aggregate-uuid>.metadata.md` and `provenance/<version>.jsonld` for each version. It holds no content bytes. The record is read and written only through the `metadata` module's codec.
- The snapshot object at `snapshot/` is identified as `urn:filesquid:snapshot:<library-id>`. No two objects of a storage root share an identifier.
- Types the MVP creates: `library`, `collection`, `folder`, `virtual-collection`. `library` is reserved, exactly one exists, and it is created with the library and never by a request. The type vocabulary is open.

Parent links:

- Every file record and aggregate record carries `parent_id`: one aggregate of the same library, or empty. Membership is recorded on the child only; a command that adds, moves or removes a child writes no version of the parent.
- A collection's, a virtual collection's and the library aggregate's `parent_id` is empty. A folder's parent is a collection or a folder. A file's parent is a collection or a folder.
- Refused before anything is staged, each as `invalid_request` with a fixed code, journaled once:
  - `parent_not_found`: the parent names a missing aggregate;
  - `parent_not_allowed`: an aggregate of another library, a `library` or `virtual-collection` aggregate, the object itself, or a parent type the child's type may not have;
  - `parent_cycle`: the change would make a cycle;
  - `parent_too_deep`: a chain of more than 16 parents (named constant; refused at 17).

Derived facts:

- Home collection: the nearest `collection` aggregate on the parent chain. Not stored.
- Collection logical path: the titles of the ancestor folders, then the name. Not stored.
- Same logical path (API-S-011): a hyphen and the first free number from 1, at most 9,999, among the children of one parent, deleted children included. A folder takes the number at its end, a file before the first dot of its name.

One version per changed object:

- A move or rename writes exactly one version of the moved object's record and rewrites no bytes. Moving a folder writes no version of a descendant.
- Hide state, deleted state (`deleted_at`, `purge_after`) and listing order live in the item's own record. Hiding, unhiding, deleting, restoring or reordering writes one version of that object.
- A deleted object keeps its `parent_id`, also after the parent is deleted.
- Deleting a collection or folder writes the state on that aggregate only. Everything beneath reads as deleted with the aggregate's dates while an ancestor is deleted.
- Effective deleted state: the item's own when it has one, otherwise that of its nearest deleted ancestor, found by walking up at most 16 parent links. It is held in the derived snapshot and the catalog index and never written to an object. An item deleted before its ancestor keeps its own earlier dates. Restoring the ancestor clears only the ancestor's state.

Library aggregate and virtual collections:

- The library aggregate holds the name, the creation record and the library's own retention period when one is set (1 to 3,650 days, MD-S-015).
- A virtual collection's record lists its members in order by identifier, at most 100,000 (named constant in the codec). The list is not a parent link. A file may be listed by several. Changing the list writes a version of the virtual collection only.
- A listed member whose object is gone is skipped by listings and by the rebuild, never a failure. The stale identifier is dropped the next time the record is written.

Derived snapshot:

- It holds no information of its own: every entity file is derivable from the file and aggregate objects of the same storage root.
- A command commits its object versions first and brings the snapshot up to date last, under one operation ID. A crash in between leaves the operation pending and resumable and loses no committed change.
- A rebuild of the snapshot from the file and aggregate objects alone, bounded by the read limits of API-S-026: an entity file of at most 1 MiB, at most 1,000,000 entities, every digest verified, fixed decode reasons.
- Where the snapshot and an object disagree, the object wins and the rebuild is journaled once.
- The snapshot's own versions carry no PROV-O record.

Earlier layout:

- A storage root with a snapshot object and no library aggregate is refused on open as `conflict` with the code `library_layout_unsupported`, unchanged, journaled once, with a message that says the library was made by a development build and has to be created again. It is never read, converted or repaired.

Boundaries:

- `filesquid-ocfl` is unchanged. The profile does no storage I/O of its own.
- Storage failures pass no filesystem path to the API.

## Verification

- Failing tests first: `cargo test -p filesquid-api --test unit_aggregate_profile --locked`.
- Cucumber scenarios for API-S-039 in `tests/features/`.
- Measurements: `cargo test -p filesquid-api --release --test performance_aggregate_profile --locked -- --ignored --nocapture`.
- `cargo fmt --all`, Clippy with `-D warnings`, `cargo doc`, then `FULL=1 bash scripts/pre-commit.sh` on the head commit.
