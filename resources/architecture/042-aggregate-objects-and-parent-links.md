# Architecture Decision Record - FileSquid

042-aggregate-objects-and-parent-links.md

## Title

Aggregate objects and parent links: every grouping is an OCFL object, every object names its parent, and the snapshot is a derived index

## Status

Accepted

Accepted: 2026-12-11 by owner decision. The owner's decisions, verbatim:

- On the comparison of today's layout with the layout the archival network needs (a folder or collection as "Its own OCFL object holding metadata and provenance"; a file's place as "parent_id in the file's own metadata record"; the snapshot as "An index rebuilt from parent links, with no information of its own"; a move as "Writes a new version of the moved object's record"): "Yes. I accept and want this built into the MVP roadmap".
- To "If the snapshot holds no information of its own, where do a file's or folder's hide state, deleted state (with its deletion and purge dates) and listing order live?", the owner chose: "In its own record" — "Each file or aggregate keeps these in its own metadata record, next to parent_id. Hiding, deleting or reordering writes a new version of that one object. The snapshot stays fully rebuildable."
- To "Where do the library's own facts live: its name, its creation record and its Recently deleted retention period?", the owner chose: "A library aggregate" — "One aggregate object of a reserved type 'library' holds them. Top-level collections still have an empty parent_id, so the hierarchy matches the network design."
- To "Virtual collections list hand-picked members in order, and a file can be in many. Where do they live?", the owner chose: "Aggregate with a member list" — "A virtual collection is an aggregate object of its own type whose record lists its members in order. It is a reference list, not a parent, so 'one parent per object' still holds."
- To "What happens to libraries already written in today's snapshot-only layout?", the owner chose: "No migration" — "No library holds real data before the MVP ships. The new layout replaces the old one, and an old-layout library is refused with a clear message. Test libraries are recreated."

The owner's answers of 2026-12-11 to this ADR's open questions, verbatim (recorded as Decisions 4, 8, 10, 11, 13 and 17):

- Question 1, deleting a collection or folder that still holds items: "Yes, deleting an aggregate deletes the files that list it as a parent_id, a warning should be displayed first, including a list of all other aggregates that the file is a member of"
- Question 2, the depth limit: "make it 16"
- Question 3, no history on the snapshot: "agreed"
- Question 4, expiry of an aggregate: "Dont expire an aggregate, even if it has 0 children. Only a user can make that decision."
- Question 5, the refusal code `library_layout_unsupported`: "sure"
- Question 6, at most 100,000 members in a virtual collection: "sure"

This ADR amends [ADR 041](./041-owner-folder-libraries-and-home-collections.md) (Decisions 3, 5, 8, 9, 10 and 11; Decision 11 because retention expiry now applies to files only and an aggregate never expires), [ADR 010](./010-ocfl-1-1-dual-profile.md) (the local layout of its 2026-10-19 and 2026-10-22 amendments) and [ADR 040](./040-prov-o-history.md) (Decision 1: the derived snapshot's versions carry no PROV-O activity).

## Context / Requirement Reference

Until now FileSquid's first user was one person at a desktop. Its first real deployment will be a network of archive nodes that hold institutional collections, replicate them between nodes and prove what each node holds. That network needs every unit that is described as a whole (a collection, a series, a folder) to be an object that can be validated, listed, signed, replicated, audited and restored like a file.

Today's layout cannot give it that ([ADR 041](./041-owner-folder-libraries-and-home-collections.md) Decision 5, [API-S-026](../../apps/filesquid/crates/api/resources/srs.md)):

- A folder or collection exists only as a JSON file in the library's one snapshot object. It has no object of its own, no metadata record and no version history of its own.
- A file's place is recorded in the snapshot, not on the file. A file object copied to another node says nothing about where it belongs.
- The snapshot is the authority for the hierarchy. Every change to any part of the hierarchy is a version of that one object, so two nodes cannot exchange a part of a library without exchanging the snapshot.

The MVP has no users yet, so its layout can still change without a migration ([ADR 041](./041-owner-folder-libraries-and-home-collections.md) made the same judgement for in-app libraries). After the MVP ships, a change of layout would need one.

Requirements touched: [F-004](../prd.md#f-004-collections-folders-and-navigation), [F-008](../prd.md#f-008-deletion-hidden-files-and-duplicate-review), [F-042](../prd.md#f-042-ocfl-preservation-and-portable-recovery), [F-052](../prd.md#f-052-metadata-module), [F-067](../prd.md#f-067-prov-o-history-of-every-version-and-change), [API-S-026](../../apps/filesquid/crates/api/resources/srs.md), [API-S-039](../../apps/filesquid/crates/api/resources/srs.md), [MD-S-015](../../apps/filesquid/crates/metadata/resources/srs.md).

## Decision

1. **Aggregate objects.** Every grouping that is described as a whole MUST be its own OCFL object, an **aggregate object**, at `aggregates/<aggregate-id>` with the identifier `urn:uuid:<aggregate-id>` (UUID v4, [ADR 021](./021-uuid-v4-identifiers.md)). An aggregate object MUST hold only metadata: its record `metadata/<aggregate-uuid>.metadata.md` and, for each version, `provenance/<version>.jsonld` ([ADR 040](./040-prov-o-history.md)). It MUST NOT hold content bytes. The file object of [API-S-026](../../apps/filesquid/crates/api/resources/srs.md) is unchanged: one object per file at `files/<file-id>`.
2. **Aggregate types.** An aggregate's record MUST name its type. The types of the MVP are `library`, `collection`, `folder` and `virtual-collection`. A later release MAY register further types (for example a series or an album) without a change to this decision. `library` is a reserved type that only FileSquid creates.
3. **Parent links.** The record of every file and of every aggregate MUST carry `parent_id`: the identifier of one aggregate in the same library, or empty at the top of the hierarchy. It is also expressed as `dcterms:isPartOf`. Every object has exactly one parent or none. Parent membership is recorded on the child only: adding, moving or removing a child MUST NOT write a version of the parent.
4. **Hierarchy rules.** The profile MUST refuse a `parent_id` that names a missing aggregate, an aggregate of another library, a `library` or `virtual-collection` aggregate, or the object itself, and MUST refuse a change that would make a cycle or a chain of more than 16 parents (owner decision, verbatim: "make it 16"). In the MVP a collection has an empty `parent_id`, a folder's parent is a collection or a folder, and a file's parent is a collection or a folder. There is still no file at a library's top level ([ADR 041](./041-owner-folder-libraries-and-home-collections.md) Decision 4).
5. **Home collection.** A file's home collection is the nearest `collection` aggregate found by walking up its parent links. It is derived, not stored. "Every file has exactly one home collection" ([ADR 041](./041-owner-folder-libraries-and-home-collections.md) Decision 3) therefore still holds, as a consequence of "every object has exactly one parent". A file's collection logical path is likewise derived: the titles of its ancestor folders, then its own name.
6. **Names.** A file's name stays in its record as today ([MD-S-008](../../apps/filesquid/crates/metadata/resources/srs.md)). A collection's or folder's name is the `dcterms:title` of its aggregate record. The duplicate-name rule of [ADR 041](./041-owner-folder-libraries-and-home-collections.md) Decision 12 is unchanged and is applied among the children of one parent.
7. **A move is a new version of the moved object.** Moving or renaming a file or an aggregate MUST write one new version of that object's record and nothing else. No bytes are rewritten. Moving a folder writes one version of the folder's aggregate and leaves its descendants untouched.
8. **Item state lives in the item's own record** (owner decision). A file's or aggregate's hide state, its own deleted state with `deleted_at` and `purge_after`, and its listing order MUST be kept in its own record. The listing order is a short sort key chosen between the keys of the item's neighbours, so placing one item writes one version of that item and none of its siblings ([MD-S-015](../../apps/filesquid/crates/metadata/resources/srs.md)). Hiding, deleting, restoring or reordering writes a new version of that one object. Deletion stays a state and not a place, and Recently deleted stays a filter ([ADR 041](./041-owner-folder-libraries-and-home-collections.md) Decision 8). A deleted object keeps its `parent_id`, even after that parent is deleted.
   - **Deleting an aggregate deletes what is beneath it** (owner decision, verbatim: "Yes, deleting an aggregate deletes the files that list it as a parent_id, a warning should be displayed first, including a list of all other aggregates that the file is a member of"). The command MUST write the deleted state on that aggregate only. Every file and aggregate beneath it MUST count as deleted, with the aggregate's `deleted_at` and `purge_after`, for as long as an ancestor is deleted; no version of a descendant is written.
   - **Own state and effective state.** An item's record holds only its own deleted state: the one written when that item itself was deleted. Its **effective** deleted state is its own when it has one, and otherwise that of its nearest deleted ancestor, found by walking up at most 16 parent links (Decision 4). The effective state is derived, never stored in an object; the derived snapshot and the catalog index hold it so that views, Recently deleted and the expiry job do not walk the chain on every read. The expiry job purges a file when its effective `purge_after` has passed. An item that was already deleted when its ancestor was deleted keeps its own, earlier dates. Restoring the ancestor clears only the ancestor's state, so an item that was deleted on its own stays deleted. This replaces "in the same command and version" of [ADR 041](./041-owner-folder-libraries-and-home-collections.md) Decision 8.
   - **Warning first.** Before the deletion is committed, the caller MUST be shown a warning that states how many files and aggregates will be deleted and lists every other aggregate that an affected file is a member of, which in the MVP means each virtual collection that lists one of them. The API MUST offer that preview as a read-only query, and the delete command MUST be refused unless the request confirms it. The preview is bounded (orchestrator's proposal, owner to confirm): at most 1,000 listed aggregates, with the total count stated when there are more.
   - **Restoring one item** from beneath a deleted aggregate follows [ADR 041](./041-owner-folder-libraries-and-home-collections.md) Decision 9: it is placed in its nearest ancestor collection that is not deleted, or in an "untitled collection", which writes one version of that item.
   - **An aggregate never expires by itself** (owner decision, verbatim: "Dont expire an aggregate, even if it has 0 children. Only a user can make that decision."). The retention expiry of [ADR 041](./041-owner-folder-libraries-and-home-collections.md) Decision 11 applies to files only. A deleted aggregate stays a deleted aggregate, with or without children, until a user permanently deletes it by an explicit, confirmed, journaled command. That command MUST be refused while a file or aggregate that has not itself been expired or permanently deleted still names it as parent (orchestrator's reading, owner to confirm: it keeps every parent link resolvable).
9. **The library aggregate** (owner decision). Each library MUST have exactly one aggregate of type `library`, whose identifier is the library's identifier and whose `parent_id` is empty. Its record holds the library's name, its creation record and its own retention period when the owner set one ([ADR 041](./041-owner-folder-libraries-and-home-collections.md) Decision 10). The snapshot object, which until now used `urn:uuid:<library-id>`, takes the identifier `urn:filesquid:snapshot:<library-id>`, in the form the history object already uses, so no two objects of a storage root share an identifier (orchestrator's choice, owner to confirm). It is not a parent: top-level collections keep an empty `parent_id`.
10. **Virtual collections** (owner decision). A virtual collection MUST be an aggregate of type `virtual-collection` whose record lists its members in order, by identifier. The list is a reference list and not a parent link: a file MAY be listed by many virtual collections and still has one parent. A record MUST accept at most 100,000 members (owner decision, verbatim: "sure"). Changing the list writes a version of the virtual collection only.
11. **The snapshot is a derived index.** The snapshot object at `snapshot/` MUST hold no information of its own. Everything in it MUST be derivable from the file objects and aggregate objects of the same storage root, and the profile MUST be able to rebuild it, and the catalog index, from those objects alone. Where the snapshot and an object disagree, the object is right and the snapshot is rebuilt. The snapshot's own versions carry no PROV-O record, because each change already has its record on the object it changed (owner decision, verbatim: "agreed"). This amends [ADR 040](./040-prov-o-history.md) Decision 1 and [F-067](../prd.md#f-067-prov-o-history-of-every-version-and-change), which now except the derived snapshot. This replaces "the snapshot is the source of truth" ([ADR 041](./041-owner-folder-libraries-and-home-collections.md) Decision 5). The catalog index in the app data directory stays a rebuildable index, as before.
12. **Write order and concurrency.** A command MUST commit its object versions first and bring the snapshot up to date last, all under one operation ID ([API-S-019](../../apps/filesquid/crates/api/resources/srs.md)). A crash before the snapshot is current MUST leave a stale index that the next open repairs, never a lost change. The command envelope keeps its expected-revision field, and its meaning becomes per object: the head version the caller last read of the object the command changes, and `0` for an object the command creates. A library-scoped command names the library aggregate's head version. A stale value is refused as a conflict with no change. There is no longer one library-wide revision that every command advances. The engine's fenced head and rebase stay underneath ([OCFL-S-016](../../apps/filesquid/crates/ocfl/resources/srs.md)).
13. **No migration** (owner decision). This layout replaces the snapshot-only layout. The profile MUST NOT read or convert a library in the old layout: opening one MUST be refused with the code `library_layout_unsupported` (owner decision, verbatim: "sure") and a message that says the library was made by a development build and has to be created again. No reader for both layouts is kept.
14. **One format everywhere.** Every FileSquid library uses this layout: on the desktop, on `filesquid-server` and on an archive node. There is no second profile for networked use.
15. **Module boundaries.** `filesquid-ocfl` is unchanged and still knows nothing of files, aggregates or snapshots ([ADR 023](./023-filesquid-ocfl-engine-and-parquet.md)). The record formats (the file record's new fields and the aggregate record) belong to `filesquid-metadata` ([MD-S-015](../../apps/filesquid/crates/metadata/resources/srs.md)). The layout, the hierarchy rules and the derived snapshot belong to the `canonical` module of `filesquid-api` ([API-S-039](../../apps/filesquid/crates/api/resources/srs.md)).
16. **In the MVP.** The work is global Task FS-2.12 of the [implementation plan](../implementation-plan.md#task-fs-2.12), and the MVP gate (Task FS-3.9) depends on it.
17. **Open questions answered.** The owner answered all six open questions on 2026-12-11; the answers are in Decisions 4, 8, 10, 11 and 13.

## Rationale

- **An object that says where it belongs can travel alone.** A file or folder copied, replicated or restored on its own carries its place, its description and its history. That is what replication between nodes, signed lists of holdings and audits need, and it is also what a person reading a library with ordinary tools needs.
- **A folder or collection becomes describable.** It gets its own record, its own versions and its own PROV-O history, in the same form as a file's.
- **The index can always be rebuilt.** When the snapshot owns nothing, losing or corrupting it loses nothing.
- **Cheaper large moves.** Moving a folder of 10,000 files writes one small version, not a rewrite of 10,000 snapshot entries.
- **Now is the cheapest time.** No library holds real data, so no migration and no second reader are needed. After the MVP ships both would be.
- **One format** keeps one profile, one validator and one set of tests for the desktop and for the network.

## Assumptions

- No library with data that matters exists in the snapshot-only layout when this ships. Development and test libraries are recreated.
- A metadata record is small, so one object version for each hidden, deleted, moved or reordered item is acceptable. The cost of a command that touches many items at once is measured in Task FS-2.12 before the gate.
- OCFL 1.1 allows an object that holds only metadata files; nothing in this decision needs an OCFL extension.
- The API's routes and the default UI keep their present shape, because they read the catalog index and the snapshot, which still exist as indexes. The API contract changes only where a route exposed the library revision.

## Alternatives Considered

- **Keep the snapshot as the authority (today's layout).** Rejected: a part of a library cannot be replicated, signed or audited on its own, and a folder cannot be described or versioned.
- **Aggregate objects only for archive-node libraries.** Rejected: two layouts mean two profiles and validators, and a library made on a desktop could not be deposited or replicated as it is.
- **Record membership on the parent (a list of children in each aggregate).** Rejected: every upload would write a version of its folder, concurrent uploads into one folder would conflict, and a large folder's record would grow without bound.
- **Keep hide, delete and order state in the snapshot.** Rejected by the owner: the snapshot would again hold information of its own and could not be rebuilt from the objects.
- **Make the library aggregate the root parent of every collection.** Rejected by the owner: the hierarchy would differ from the network's, where top-level parents are empty.
- **Migrate old-layout libraries, or read both layouts.** Rejected by the owner: there is no real data to migrate, and a second reader would have to be kept and tested for good.

## Consequences / Implications

- **Easier:** replication, deposit, signed holdings lists, audit and restore of any part of a library; describing collections and folders; rebuilding every index; moving large folders.
- **Harder:** a command that changes many items writes many object versions under one operation ID, so it is no longer one atomic snapshot version. Recovery after a crash part-way relies on the operation ID and the durable job, as imports already do. Listing a folder from OCFL alone means reading the index or scanning records, so the derived snapshot and the catalog index matter more for speed.
- **Rework of built code.** The `canonical` profile, the library commands, the catalog rebuild and reconcile, and the tests that assert snapshot contents were built for the old layout and are reworked in Task FS-2.12. Rows still open that write hierarchy to the snapshot are built on the new layout or reworked there.
- **Documents amended with this ADR:** [ADR 041](./041-owner-folder-libraries-and-home-collections.md), [ADR 010](./010-ocfl-1-1-dual-profile.md), [ADR 040](./040-prov-o-history.md), [API-S-026](../../apps/filesquid/crates/api/resources/srs.md) with API-S-002, API-S-011, API-S-019, API-S-025 and API-S-028, the product SRS ([SRS-F-004](../srs.md#srs-f-004-collections-folders-and-navigation), [SRS-F-042](../srs.md#srs-f-042-ocfl-preservation-and-portable-recovery)), [PRD F-042](../prd.md#f-042-ocfl-preservation-and-portable-recovery) and the [OCFL principles page](../ocfl-principles.md).
- **PROV-O.** One activity per committed object version stands ([ADR 040](./040-prov-o-history.md)). A move's activity now belongs to the moved object, not to the snapshot. The derived snapshot's own versions carry none (Decision 11).
- **MVP size.** Task FS-2.12 adds proposed hours to the MVP, not yet confirmed by the owner.

## Related Decisions / Notes

Related: [ADR 010](./010-ocfl-1-1-dual-profile.md), [ADR 016](./016-rust-ocfl-library.md), [ADR 021](./021-uuid-v4-identifiers.md), [ADR 023](./023-filesquid-ocfl-engine-and-parquet.md), [ADR 033](./033-activity-journal-and-live-health-monitoring.md), [ADR 038](./038-import-file-record.md), [ADR 040](./040-prov-o-history.md), [ADR 041](./041-owner-folder-libraries-and-home-collections.md).

Not decided here: the archive layer that the network adds above this profile (deposit, holdings lists, replication, audit), its cryptographic suite, and the releases that deliver them.

The six open questions this ADR first listed were answered by the owner on 2026-12-11 (see Status). Two points remain the orchestrator's proposal, owner to confirm:

1. The bound of 1,000 listed aggregates in the deletion warning (Decision 8).
2. That an aggregate cannot be permanently deleted while an object that has not been expired or permanently deleted still names it as parent (Decision 8).
3. The snapshot object's new identifier `urn:filesquid:snapshot:<library-id>` (Decision 9).
4. The form of the listing order key (Decision 8, [MD-S-015](../../apps/filesquid/crates/metadata/resources/srs.md)).
5. The per-object meaning of the envelope's expected revision (Decision 12).
