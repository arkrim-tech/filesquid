# FileSquid OCFL principles and assumptions

Written 2026-12-10. This page summarises how FileSquid uses OCFL 1.1. It is a reading aid, not a requirement source: the owning documents are ADRs [010](./architecture/010-ocfl-1-1-dual-profile.md), [016](./architecture/016-rust-ocfl-library.md), [023](./architecture/023-filesquid-ocfl-engine-and-parquet.md), [040](./architecture/040-prov-o-history.md), [041](./architecture/041-owner-folder-libraries-and-home-collections.md) and [042](./architecture/042-aggregate-objects-and-parent-links.md), the [OCFL module SRS](../apps/filesquid/crates/ocfl/resources/srs.md) and API-S-026 and API-S-039 in the [API SRS](../apps/filesquid/crates/api/resources/srs.md). Where this page and an owning document disagree, the owning document wins.

The summary was made from those documents and the source layout, not from a line-by-line code review. "Implemented" here means "specified, with matching modules present".

Revised 2026-12-12 for the amendment of ADR 042 that takes the derived snapshot out of OCFL versioning. Revised 2026-12-11 for [ADR 042](./architecture/042-aggregate-objects-and-parent-links.md). The aggregate objects, parent links and derived snapshot below are decided and in the MVP plan (Task FS-2.12) but not yet built: the code on `main` still writes the earlier layout, in which folders and collections exist only in the snapshot.

## Principles

### Authority

- OCFL 1.1 on disk is the source of truth. SQLite and the search indexes are rebuildable from it.
- A change stays pending until its OCFL version is durable. The catalog is updated from the published receipt.
- A command that changes nothing writes no version, no receipt and no journal entry.

### Library layout

- A library is a folder the owner chooses, and it holds only the OCFL storage root.
- Each library, collection, folder and virtual collection has one aggregate object at `aggregates/<aggregate-id>` (identifier `urn:uuid:<aggregate-id>`). It holds only its metadata record `metadata/<aggregate-uuid>.metadata.md` and its provenance records, never content bytes (API-S-039).
- Each library has one derived snapshot: an index derived from the file and aggregate objects, with no information of its own. It is not an OCFL object and has no versions. It is one current state, kept as JSON files under `extensions/filesquid-snapshot/` of the storage root (a manifest and at most 4,096 shard files), and described by `filesquid-snapshot.md` in the storage root. Only the shards that changed are rewritten, and deleting the directory loses nothing (API-S-039; ADR 042 as amended 2026-12-12).
- The library's namespace registry, `metadata/namespaces.md`, lives in the library aggregate object, because it cannot be derived from the other objects.
- Each managed file (an upload, a copying import or a copy) has one object at `files/<file-id>` (identifier `urn:uuid:<file-id>`), holding its original and `original/<file-uuid>.metadata.md` beside it. The original is stored as `original/<file-uuid>.<ext>` when the owner's file name has an extension of 1 to 16 ASCII letters or digits, and as `original/<file-uuid>` with no suffix when it has none (API-S-026).
- An explicit referenced import is the exception: it records the existing bytes and their location instead of copying them, so its object holds the metadata record, which states that the bytes were referenced, and no independent original ([ADR 038](./architecture/038-import-file-record.md) Decision 1, [F-009](./prd.md#f-009-multiple-libraries-and-filesystem-administration)). A referenced original is never claimed as an independent copy.
- The stored name is a storage detail. The owner's original file name lives in the metadata record and is the default display name; an owner rename overrides it, and the stored name is never shown (API-S-027).
- Each library has its own journal object for sealed activity-journal segments ([ADR 033](./architecture/033-activity-journal-and-live-health-monitoring.md)).

### Object granularity

- One OCFL object per file, not per folder (owner decision confirmed 2026-12-10: "we wont change").
- Folders, collections, virtual collections and the library itself are aggregate objects. They are not entries that exist only in the snapshot.
- Every file and aggregate names one parent in its own record (`parent_id`). At the top of the hierarchy it is empty: a collection and the library aggregate have no parent. Parent membership is recorded on the child only, so adding a file never writes a version of its folder.
- Every file has exactly one home collection: the nearest collection found by walking up its parents.
- A move writes one new version of the moved object's record. Its bytes stay where they are, and moving a folder writes nothing for the items inside it.
- Hide state, deleted state and listing order live in each item's own record. A library's own facts live in its library aggregate, and a virtual collection's ordered members in its own record.

### Deletion

- Deletion is a state, not a move, and it is recorded on the deleted item. A deleted file keeps its object and its parent until its retention expires.
- Deleting a collection or folder marks that aggregate only. Everything beneath it counts as deleted while it is, and the user is warned first.
- No aggregate (library, collection, folder or virtual collection) expires by itself, even when it is empty. Only a user's explicit permanent deletion removes one.
- At expiry a file's object is either deleted outright ("delete all version history") or replaced by a tombstone that keeps only the version history ("keep version history", the default).

### Writing

- There is one write path, a git-like change model: stage, status, diff, commit, log, checkout, revert and reinstate.
- Versions are forward deltas. Only bytes with a new digest are written, and earlier versions are never modified.
- Rename, delete and reinstate change `state` only and copy no bytes.
- A writer reserves `vN` under a fenced per-object lease before it writes, and writes the root inventory and its sidecar last.
- If the head moved, the engine rebases when no staged path conflicts, and otherwise reports a conflict. Rebasing is bounded.
- Each committed version of a file or aggregate object carries its own `provenance/<version>.jsonld` record. The derived snapshot has no versions and no record.
- A command commits its object versions first and brings the derived snapshot up to date last, under one operation ID. The snapshot's files are written with conditional writes, so a second writer rebases or reports a conflict.

### Reading and integrity

- Content addressing: the engine writes SHA-256 objects and reads objects whose digest algorithm is SHA-256 or SHA-512. Validation also verifies every fixity value in the algorithms of the OCFL 1.1 fixity table (`md5`, `sha1`, `sha256`, `sha512`, `blake2b-512`) against the content, and ignores values in other algorithms (OCFL-S-009).
- Readers resolve logical paths only through the root inventory. A `vN` above `head` is unpublished and unreadable.
- Reading, browsing, validating or copying never changes an object. The one exception is the owner-consented repair of a missing head version inventory (OCFL-S-020).
- Untrusted inventories are parsed within fixed bounds, and logical files stream in chunks of at most 8 MiB.
- No `.git` directory, link or empty directory is allowed in the storage hierarchy.

### Independence

- A plain recursive copy of the storage root must validate, and must be recoverable by a program that uses only a JSON parser and SHA-2. The derived snapshot sits in the storage root's `extensions/` directory, where OCFL 1.1 allows local extensions, so it does not change that.
- `filesquid-ocfl` is a generic, stand-alone engine. It knows nothing of FileSquid's file, snapshot or encryption types and treats content as opaque bytes.
- The FileSquid profile lives in the API crate's `canonical` module and does no storage I/O of its own.

## Assumptions

- OCFL 1.1 remains the published standard.
- Community validators accept what the engine writes. The conformance suite runs against the pinned OCFL fixtures.
- Only one host process writes a library at a time. This is the accepted basis for the known fencing gap in OCFL-S-018.
- Owners may inspect and copy a library with ordinary tools, but must not edit inventories or originals in place.

## Decided but not yet built

- **Aggregate objects, parent links and the derived snapshot:** [ADR 042](./architecture/042-aggregate-objects-and-parent-links.md), in the MVP as Task FS-2.12. A library in the earlier layout is refused, not migrated. The profile is built (Task API-F2.36); the current-state snapshot (Task API-F2.39), the engine's bounded discovery of object roots (Task IO-1.9) and the commands and hosts on the new layout are not.
- **Encrypted hosted profile:** ciphertext content and encoded names over structurally readable inventories. Its path-mapping hook was deferred on 2026-10-19 ([ADR 010](./architecture/010-ocfl-1-1-dual-profile.md)).
- **S3-compatible backend:** required by [ADR 016](./architecture/016-rust-ocfl-library.md). On 2026-12-10 the engine's storage directory held only the filesystem and in-memory backends.
- **Per-library history object:** moved to after the MVP by the 2026-12-10 amendment to [ADR 040](./architecture/040-prov-o-history.md).

---
© Pieter Van Garderen (2026)
