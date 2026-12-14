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
| `API-S-019` | Library domain commands and queries | `tests/integration/aggregate_routes.rs`, `tests/integration/library_routes.rs` (32 tests), `tests/features/aggregate_library_commands_and_routes_API-S-039.feature` |
| `API-S-035` | Metadata property routes and namespace registry | `tests/integration/metadata.rs` (13 tests), `tests/integration/aggregate_routes.rs::namespace_registration_lives_in_library_aggregate_and_checks_expected_revision` |
| `API-S-028` | Journal and commit linkage and PROV-O history | `tests/integration/commit_linkage.rs` (12 tests), `tests/integration/aggregate_routes.rs::noop_collection_rename_writes_no_version_and_no_provo_record` |
| `API-S-025` | Local library operations, rebuild and repair routes | `apps/filesquid/crates/api/src/local_library/commands.rs`, `service.rs`, `apps/filesquid/crates/desktop/tests/integration/library_routes.rs` (16 tests) |
| `API-S-038` | Library name, facts and recent libraries | `apps/filesquid/crates/api/src/local_library/commands.rs`, `tests/features/library_facts_API-S-038.feature` |
| `API-S-002` | Versioned API contract | `tests/unit/contract.rs` (28 tests), `apps/filesquid/ui` TypeScript & Vitest suite |
| `ADR 042` | Aggregate objects and parent links | All aggregate layout, deletion preview (1,000 cap), non-expiring aggregates, and layout refusal tests |

## Verification

Full local verification passed via `FULL=1 bash scripts/pre-commit.sh` on commit `72e779c4` (and re-verified on the final head commit). Excerpts below show the verbatim gate, Rust integration/BDD, and UI test output with host-local absolute paths omitted per the portable-documentation rule:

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
running 7 tests
test noop_collection_rename_writes_no_version_and_no_provo_record ... ok
test deletion_preview_caps_other_aggregates_at_one_thousand_and_reports_total ... ok
test retention_period_in_library_aggregate_survives_loss_of_snapshot_and_catalog ... ok
test create_collection_writes_aggregate_and_derived_snapshot_with_no_snapshot_object ... ok
test namespace_registration_lives_in_library_aggregate_and_checks_expected_revision ... ok
test folder_delete_restores_into_nearest_live_collection_and_expiry_skips_aggregates ... ok
test deletion_preview_confirmed_delete_restore_untitled_and_aggregate_purge ... ok
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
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

### Skipped / Not-Run Suites

- All 8 scenarios in `tests/features/aggregate_library_commands_and_routes_API-S-039.feature` ran and passed (0 skipped).
- The 142 pre-existing skipped scenarios in `filesquid-api --test features` belong to future-task or other-crate feature suites that have no step definitions in `filesquid-api`:
  - `activity_journal_and_live_health_monitoring_F-061.feature`
  - `archive_crate_F-068.feature`
  - `collections_and_virtual_collections_F-004.feature`
  - `copy_provenance_and_streamed_copies_API-S-011.feature`
  - `durable_journal_and_journal_tab_F-061.feature`
  - `error_operation_ids_API-S-009.feature`
  - `fixity_and_resources_API-S-027.feature`
  - `history_order_API-S-029.feature`
  - `import_reserve_and_job_titles_API-S-036.feature`
  - `navigation_listing_API-S-021.feature`
  - `portable_contracts_isolation_CORE-S-003.feature`
  - `prov_o_history_F-067.feature`
  - `reusable_metadata_engine_F-052.feature`
  - `reusable_ocfl_engine_F-051.feature`
  - `reusable_provenance_engine_F-054.feature`
  - `zip_download_and_history_object_API-S-028.feature`
- Playwright E2E (`FILESQUID_E2E=1`) and packaged desktop E2E (`FILESQUID_DESKTOP_E2E=1`) were not run (skipped by default in `verify_tests.sh`).

### Code Coverage

- Line-coverage tooling (`cargo-llvm-cov`) is not installed in this environment and is not part of `scripts/pre-commit.sh`, so no percentage coverage report was generated.
- Executed test counts for this task: 93 `filesquid-api` unit tests, 7 `integration_aggregate_routes` tests, 32 `integration_library_routes` tests, 13 `integration_metadata` tests, 12 `integration_commit_linkage` tests, 28 `unit_contract` tests, 8 new BDD scenarios (`aggregate_library_commands_and_routes_API-S-039.feature`), 38 `filesquid-native` `unit_catalog` tests, 16 `filesquid-desktop` `integration_library_routes` tests, and 2,982 `@filesquid/ui` Vitest tests.
