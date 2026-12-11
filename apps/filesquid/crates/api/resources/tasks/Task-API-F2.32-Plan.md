# Task API-F2.32 Plan: Create-collection route

Global Task FS-2.5. Requirement: [API-S-019](../srs.md) **Create-collection route** (owner decision 2026-11-02, verbatim: "make sure each API row issues gets a fix in MVP"; narrowed 2026-12-10 to this route). The UI's command: [Task-UI-1.3-Conflict.md](../../../../ui/resources/tasks/Task-UI-1.3-Conflict.md) conflict 2.

## Constraints

1. `POST /api/v1/libraries/collections`, action `files.write`.
2. Body `{"envelope": CommandEnvelope, "input": {"library_id", "title"}}`, exactly what `ClientLibrarySource.createCollection` sends. The envelope is schema version 1, scope `library:<library_id>`, and its expected revision is the library's current revision.
3. Answer: a `CommandOutcome`, kind `committed`, `result` `{collection_id, title}`.
4. One snapshot version with its PROV-O activity (API-S-028): on the desktop the catalog commit publishes it.
5. Journaled `library.collection.create`, opaque IDs only, once.
6. Announced by `navigation.change`.
7. A library this host has not opened: `404 not_found`, journaled `library_not_found`.
8. Another scope, or a malformed input (blank title, a title over 1,024 bytes, unknown member, not JSON): `invalid_request`.
9. A stale revision: `409` with a `conflict` outcome, nothing changed.
10. A repeated operation ID answers its first outcome; no second collection.
11. A host without a library registry: `503 unavailable`.
12. The desktop serves it through its library service (`-p filesquid-desktop`).
13. Contract: minor bump to 0.42.0 (one above the highest version on main or in any open PR), regenerated `ui/src/api/schema.d.ts`.

## Approach

- `src/library/route.rs`: the route. It checks the body and the scope, refuses a library the caller may not read or the catalog does not hold (`library_not_found`), runs `LibraryCommand::CreateCollection` through `LibraryService::execute` (revision, validation, replay, journal and `navigation.change` stay in the service), and answers `{collection_id, title}`.
- Tests: `tests/integration/create_collection.rs`, cucumber steps for `create_collection_route_API-S-019.feature`, a desktop integration test for the snapshot version and its PROV-O activity, and auth and contract tests updated.
