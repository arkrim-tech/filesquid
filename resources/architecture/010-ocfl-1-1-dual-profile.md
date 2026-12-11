# Architecture Decision Record - FileSquid

010-ocfl-1-1-dual-profile.md

## Title

OCFL 1.1 owner-readable local profile and separate ciphertext hosted profile

## Status

Accepted

Accepted: 2026-09-16T22:24:57Z. Revised: 2026-09-22T04:34:37Z.

Amended 2026-10-19T03:00:00Z by Task DE-0.3 (pending owner review in its pull request): the first library writer specifies the owner-readable local layout this ADR left open. One collection-snapshot object per library (`snapshot/`, `urn:uuid:<library-id>`, one logical file per entity) and one object per file (`files/<file-id>`, original under the universally unique name `original/<file-uuid>.<ext>` (the file identifier and the original extension, with no other part of the owner's file name), with the file's metadata record `original/<file-uuid>.metadata.md` beside it holding the owner's original file name, the extension and the media type; identifiers and names in paths are 1 to 255 bytes of `[A-Za-z0-9._-]` and not `.` or `..`), defined in [API-S-026](../../apps/filesquid/crates/api/resources/srs.md). The local profile's transform is the identity on bytes; the encrypted profile, which also encodes names, needs a path-mapping hook added with the [ADR 009](./009-cryptography-webcrypto-compatible-suite.md) cipher; the owner accepted that deferral on 2026-10-19. The owner decided on 2026-10-19 that the stored name is a storage detail only: people always see the original file name from the metadata record, and an owner download or owner archival/original export names the file by it; sharing, publication and privacy-on exports follow the F-046 outgoing filename policy (FileId plus extension by default). A command or catalog index refresh that succeeds without changing anything writes no version, and (owner decisions 2026-10-19) stores no receipt and no journal entry either; a retry of such a command is planned again against the current state. A refused or failed one is still journaled as `failed`.

Amended 2026-12-11 by [ADR 042](./042-aggregate-objects-and-parent-links.md) (owner decision, verbatim: "Yes. I accept and want this built into the MVP roadmap"): the local layout also holds one aggregate object for each library, collection, folder and virtual collection (`aggregates/<aggregate-id>`); every file and aggregate names its parent in its own record; and the collection-snapshot object is an index derived from those objects, with no information of its own. This supersedes the statements of the 2026-10-19 and 2026-10-22 amendments below that the snapshot holds one authoritative logical file per entity, that it records each file's home collection, logical path, `deleted_at`, `purge_after` and the library's retention period, and that the catalog index is rebuilt from the snapshot alone: those facts live in the file and aggregate objects, and both indexes are rebuilt from them. The snapshot object's identifier becomes `urn:filesquid:snapshot:<library-id>`, because `urn:uuid:<library-id>` now identifies the library aggregate.

Amended 2026-10-22 by [ADR 041](./041-owner-folder-libraries-and-home-collections.md) (owner decision, "Lets do option A with Owner-chosen folder library"): the default local profile's storage root is the folder the owner chose for the library, and the host's data directory holds no storage root. Every file has exactly one home collection, and the collection snapshot records, for each file, its home collection, its logical path inside that collection and the identifier of its file object, so the catalog index can be rebuilt from the snapshot alone ([API-S-026](../../apps/filesquid/crates/api/resources/srs.md)). Later the same day the owner decided that deletion is a state, not a move ("They are not moved."), so the snapshot also records a deleted file's `deleted_at` and `purge_after` and the library's own retention period, and that at retention expiry a file's object is either deleted ("delete all version history") or kept "with only version history, no other content" ("keep version history", the default). To stay valid OCFL 1.1, the kept object is a tombstone: the host deletes the original object and recreates it with the same identifier at the same path, holding only the history, and its version history records the original's deletion and the tombstone's creation as events (owner decisions 2026-10-22, verbatim: "yes, for deletion with version history kept, use the tombstone model where the OCFL object remains in the library but ALL of its contents other than version history is fully deleted"; then "fine on your proposed method to keep tombstone a valid OCFL but then make sure that the original deletion and tombstone creation are also an event in the version history"; [ADR 041](./041-owner-folder-libraries-and-home-collections.md) Decision 11).

## Context / Requirement Reference

Canonical local state MUST be owner-readable OCFL 1.1 files and snapshots, not SQLite alone ([FE-001](../product-vision.md#independent-library), [FE-033](../product-vision.md#portable-preservation), [FE-065](../product-vision.md#independent-library), [U-03](../product-vision.md#platform-ownership-and-access), [ADR 005](./005-sqlite-local-postgres-hosted.md)). Hosted roots MUST describe ciphertext. The vision already requires this; it lacked an ADR.

## Decision

Preservation uses **OCFL 1.1** with two profiles:

1. **Default local:** owner-readable media, documented sidecars, inventories and collection snapshots. Sensitive HTTP evidence stays separately encrypted. Owners can copy a completed OCFL snapshot with ordinary file tools and rebuild supported organization without the operational database ([FE-065](../product-vision.md#independent-library)). Changes MUST remain visibly pending until that snapshot is durable ([T-035](../product-vision.md#canonical-ocfl-state-and-evidence)). Direct inspection and copy MUST NOT authorize in-place inventory or signed-original edits ([T-036](../product-vision.md#canonical-ocfl-state-and-evidence)).
2. **Hosted / optional encrypted package:** inventories and digest sidecars remain structurally readable over **ciphertext**; names, media, metadata, plaintext digests and HTTP evidence are encrypted per [ADR 009](./009-cryptography-webcrypto-compatible-suite.md). One opaque stable user ID maps to one independently exportable root. Shared buckets with per-user prefixes are the default; dedicated buckets are justified exceptions.

Commit sequence remains intent → durable OCFL version/snapshot → catalog/job update from the canonical receipt ([ADR 005](./005-sqlite-local-postgres-hosted.md), [ADR 007](./007-durable-jobs-and-interactive-performance.md)). Exact on-disk object layout is specified when the first library writer is implemented; this ADR freezes the profiles and authority, not every path name.

## Rationale

OCFL is the portable, versioned, fixity-aware layout the product already promised. Two profiles keep local convenience without putting plaintext in the mailbox.

## Assumptions

- OCFL 1.1 remains the published standard at implementation.
- Standard OCFL validators check structure/ciphertext fixity; clients check plaintext recovery.

## Alternatives Considered

- **BagIt or ad-hoc folders only:** Weaker versioning/fixity. Rejected as the canonical layout.
- **Ciphertext-only local libraries by default:** Violates owner-readable MVP.
- **SQLite as canonical store:** Forbidden by [FE-001](../product-vision.md#independent-library) and [U-03](../product-vision.md#platform-ownership-and-access).

## Consequences / Implications

Easier: exit and rebuild stories. Harder: dual-profile testing; layout/path names remain for first implementation of the OCFL library ([ADR 016](./016-rust-ocfl-library.md) freezes ownership and read/write/browse scope, not every path). No named cloud vendor is implied.

## Related Decisions / Notes

- [ADR 005](./005-sqlite-local-postgres-hosted.md), [ADR 009](./009-cryptography-webcrypto-compatible-suite.md), [ADR 012](./012-s3-compatible-ciphertext-storage.md), [ADR 016](./016-rust-ocfl-library.md)
- [OCFL 1.1](https://ocfl.io/1.1/spec/)
