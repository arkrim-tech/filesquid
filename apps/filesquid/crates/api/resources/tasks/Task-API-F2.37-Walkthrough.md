# Task API-F2.37 Walkthrough: Library commands and routes on the aggregate layout

## Summary of Changes

Implemented `API-F2.37` ("Library commands and routes on the aggregate layout") so library commands and routes commit per-object OCFL versions under the ADR 042 aggregate layout (`aggregates/<id>/` and `files/<id>/`) with the current-state derived snapshot under `extensions/filesquid-snapshot/` and no OCFL object at `snapshot/`:

1. **Aggregate-backed catalog and commit application** (`apps/filesquid/crates/api/src/library/profile_catalog.rs`, `profile_apply.rs`):
   - Added `ProfileCatalog<B, R, S>` implementing `LibraryCatalog` and `ObjectPurger` over `canonical::profile::Profile`.
   - Every committed object version records one PROV-O record (`provenance/vN.jsonld`) via `CommitRecorder`; no-op commands write zero versions and zero PROV-O records.
   - Multi-object commands share one `operation_id` and sync the derived snapshot under `extensions/filesquid-snapshot/`.
   - Library retention period (`set_library_retention`) is stored in the library aggregate (`aggregates/<library-id>`) and survives deleting the derived snapshot and rebuilding from objects alone.

2. **Namespace registry moved to the library aggregate** (`apps/filesquid/crates/api/src/files/statements.rs`, `handle.rs`, `command.rs`, `metadata_routes.rs`):
   - Moved `metadata/namespaces.md` from `snapshot/` to `aggregates/<library-id>` (`urn:uuid:<library-id>`).
   - `POST /api/v1/files/metadata/registrations` now accepts a `CommandEnvelope` (`FileCommand<RegisterNamespaceRequest>`) whose `expected_revision` is checked against the library aggregate's head version before committing; stale revisions are refused as `409 conflict` with no change.

3. **Aggregate deletion preview, confirmed deletion, restore, and permanent deletion** (`apps/filesquid/crates/api/src/canonical/hierarchy.rs`, `profile.rs`, `refusal.rs`, `library/command.rs`, `plan.rs`, `recently_deleted.rs`, `error.rs`):
   - Added `MAX_DELETION_PREVIEW_AGGREGATES = 1_000`, `OtherAggregateRef`, `DeletionPreview`, and `GET /api/v1/recently-deleted/deletion-preview` (`Action::ReadFiles`).
   - Added `confirmed: bool` to `DeleteCollection` and new commands `DeleteAggregate` and `PurgeAggregate` (and `ReorderItem`), refusing unconfirmed deletes with `400 invalid_request` (`sub_code: "confirmation_required"`).
   - Deleting a collection or folder writes one version of that aggregate only; descendants inherit effective deleted state without new versions.
   - Restoring a file beneath a deleted aggregate lands it in its nearest non-deleted ancestor collection, or creates one `"untitled collection"` aggregate when its home collection is deleted.
   - Expiry purges expired files only and never expires an aggregate, even an empty deleted one.
   - Confirmed `purge_aggregate` permanently removes a deleted aggregate and refuses non-empty aggregates with `409 conflict` (`sub_code: "aggregate_not_empty"`).
   - Registered the seven ADR 042 `SubCode` variants (`confirmation_required`, `aggregate_not_empty`, `library_layout_unsupported`, `parent_not_found`, `parent_not_allowed`, `parent_cycle`, `parent_too_deep`).

4. **Per-object `expected_revision` and layout refusal** (`apps/filesquid/crates/api/src/library/plan.rs`, `local_library/commands.rs`, `local_library/service.rs`):
   - In aggregate mode, `expected_revision` checks `"0"` for create, the target object's head version (`"vN"`) for object edits, and the library aggregate's head version for library-level commands.
   - `LocalLibraryService::rebuild` rebuilds the derived snapshot from objects; `LibraryCommands::open` refuses legacy `snapshot/` storage roots as `library_layout_unsupported` by default (with a temporary `with_legacy_snapshot_open(true)` bridge in `DesktopLibraries` until Wave 4 Task `DE-1.10` migrates `SqliteCatalog`).

5. **OpenAPI contract and UI types** (`apps/filesquid/crates/api/openapi.json`, `apps/filesquid/crates/api/src/lib.rs`, `apps/filesquid/ui/src/api/schema.d.ts`, `contract-version.ts`):
   - Bumped `API_VERSION` and `openapi.json` to `0.47.0`, added `/api/v1/recently-deleted/deletion-preview`, updated `/api/v1/files/metadata/registrations`, `ErrorSubCode`, `DeletionPreview`, `OtherAggregateRef`, and `DeleteAggregate`/`PurgeAggregate` schemas, and regenerated `schema.d.ts` and `contract-version.ts`.

## SRS Traceability Mapping

| SRS / PRD / ADR ID | Full Human-Readable Title | Verification |
|---|---|---|
| `API-S-039` | Aggregate objects, parent links and the derived snapshot | `tests/integration/aggregate_routes.rs` (7 tests), `tests/features/aggregate_library_commands_and_routes_API-S-039.feature` (8 scenarios) |
| `API-S-019` | Library domain commands and queries | `tests/integration/aggregate_routes.rs`, `tests/integration/library_routes.rs` (31 tests), `tests/features/aggregate_library_commands_and_routes_API-S-039.feature` |
| `API-S-035` | Metadata property routes and namespace registry | `tests/integration/metadata_routes.rs` (13 tests), `tests/integration/aggregate_routes.rs::namespace_registration_lives_in_library_aggregate_and_checks_expected_revision` |
| `API-S-028` | Journal and commit linkage and PROV-O history | `tests/integration/commit_linkage.rs` (12 tests), `tests/integration/aggregate_routes.rs::noop_collection_rename_writes_no_version_and_no_provo_record` |
| `API-S-025` | Local library operations, rebuild and repair routes | `apps/filesquid/crates/api/src/local_library/commands.rs`, `service.rs`, `apps/filesquid/crates/desktop/tests/integration/library_routes.rs` (16 tests) |
| `API-S-038` | Library name, facts and recent libraries | `apps/filesquid/crates/api/src/local_library/commands.rs`, `tests/features/library_facts_API-S-038.feature` |
| `API-S-002` | Versioned API contract | `tests/unit/contract.rs` (28 tests), `apps/filesquid/ui` TypeScript & Vitest suite |
| `ADR 042` | Aggregate objects and parent links | All aggregate layout, deletion preview (1,000 cap), non-expiring aggregates, and layout refusal tests |

## Verification

Full local verification passed via `FULL=1 bash scripts/pre-commit.sh`:

```text
✅ Branch Validation passed.
🚀 VALIDATION PASSED: All modules maintain strict port isolation.
✅ Document Sync Validation passed.
✅ Traceability Validation passed: 102 PRD requirements, 91 resolved SRS references.
✅ Portable Documentation validation passed.
✅ Workspace Boundary validation passed.
✅ Archive layer isolation validation passed.
✅ Logging rule validation passed.
✅ Format validation passed.
✅ Documentation validation passed.
✅ Change scope validation passed (181 assertions).
ℹ️  Test scope: full
[Summary]
49 features
600 scenarios (458 passed, 142 skipped)
2264 steps (2122 passed, 142 skipped)
Test Files  131 passed (131)
     Tests  2982 passed (2982)
✅ Lint and test validation passed (test scope: full).
========================================
✅ All Pre-Commit Hooks Passed! Test scope: full
========================================
```
