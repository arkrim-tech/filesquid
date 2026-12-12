# Task API-F2.36 ToDos

Each constraint of the [Plan](./Task-API-F2.36-Plan.md) has a gate here.

## Tests first

- [ ] Failing unit tests in `tests/unit/aggregate_profile.rs`, run and seen to fail
- [ ] Cucumber feature for API-S-039

## Layout

- [ ] Aggregate object at `aggregates/<aggregate-id>`, identifier `urn:uuid:<aggregate-id>`
- [ ] The library aggregate's identifier is the library's
- [ ] An aggregate object holds only its record and `provenance/<version>.jsonld`, no content bytes
- [ ] The record is read and written only through the `metadata` codec
- [ ] The snapshot is identified as `urn:filesquid:snapshot:<library-id>`
- [ ] `library` is reserved: exactly one, created with the library, never by a request

## Parent links

- [ ] `parent_id` on every file and aggregate; no version of the parent on add, move or remove
- [ ] Collection, virtual collection and library aggregate have an empty parent
- [ ] A folder's and a file's parent is a collection or a folder
- [ ] `parent_not_found` stages nothing and is journaled once
- [ ] `parent_not_allowed` (other library, `library`, `virtual-collection`, itself, wrong parent type) stages nothing and is journaled once
- [ ] `parent_cycle` stages nothing and is journaled once
- [ ] `parent_too_deep` at 17 parents (constant 16) stages nothing and is journaled once

## Derived facts

- [ ] Home collection is the nearest `collection` ancestor, not stored
- [ ] Collection logical path is the ancestor folder titles then the name, not stored
- [ ] Same-logical-path numbering among the children of one parent, deleted children included, cap 9,999

## One version per changed object

- [ ] Moving a file writes one version of the file and none of a folder
- [ ] Moving a folder writes one version of the folder and none of a descendant
- [ ] Rename writes one version and rewrites no bytes
- [ ] Hide, unhide, delete, restore and reorder each write one version of that object
- [ ] A deleted object keeps its `parent_id` after the parent is deleted
- [ ] Deleting an aggregate writes its state only; items beneath read as deleted with its dates
- [ ] Effective state walks at most 16 parents, is held in the snapshot only, never in an object
- [ ] An item deleted before its ancestor keeps its own dates; restoring the ancestor clears only the ancestor

## Library aggregate and virtual collections

- [ ] The library aggregate holds the name, the creation record and the retention period
- [ ] A virtual collection lists members in order; a listed file keeps its one parent
- [ ] Changing the list writes a version of the virtual collection only
- [ ] A member whose object is gone is skipped by the listing and the rebuild; dropped at the next write
- [ ] At most 100,000 members (codec constant)

## Derived snapshot

- [ ] Every entity is derivable from the objects
- [ ] Object versions first, the snapshot last, one operation ID
- [ ] A crash between them leaves the operation pending; it resumes once under the same operation ID
- [ ] Rebuild from the objects alone equals the snapshot before; deleted or altered snapshot
- [ ] Read limits of API-S-026 (1 MiB entity, 1,000,000 entities, digests verified, fixed reasons)
- [ ] The object wins a disagreement; the rebuild is journaled once
- [ ] No PROV-O record on a snapshot version

## Earlier layout

- [ ] A snapshot-only root is refused as `conflict` / `library_layout_unsupported`, byte for byte unchanged, journaled once, never read

## Boundaries and close

- [ ] `filesquid-ocfl` has no change; the profile does no storage I/O of its own
- [ ] No filesystem path in a storage failure
- [ ] The six measurements recorded
- [ ] Rustdoc on every module, type and function; functions under 60 lines
- [ ] fmt, Clippy, tests, rustdoc
- [ ] SRS, plan row, README and contract checked for cascade
- [ ] Walkthrough written, Plan and ToDos deleted, plan box ticked
- [ ] `FULL=1 bash scripts/pre-commit.sh` on the head commit
