# Task DE-1.10 Walkthrough: Catalog index and reconcile from file and aggregate objects

Branch `feat/de-1.10-catalog-reconcile-aggregate-objects`. Module row [DE-1.10](../plan.md) of global [Task FS-2.12](../../../../../../resources/implementation-plan.md#task-fs-2.12). Follows [ADR 042](../../../../../../resources/architecture/042-aggregate-objects-and-parent-links.md) (including the 2026-12-12 current-state derived snapshot amendment). No API contract change (`openapi.json` and `API_VERSION` unchanged).

Tests were written first under TDD (`crates/native/tests/unit/aggregate_catalog.rs`, `crates/desktop/tests/integration/aggregate_reconcile.rs`, and the aggregate-layout BDD scenarios in `intent_ocfl_commit_reconcile_NFR-001.feature`, `per_library_sqlite_catalog_F-001.feature`, and `desktop_libraries_F-001.feature`), followed by the implementation and migration of existing fixtures to the aggregate layout.

## What changed

- **`filesquid-native`**:
  - [`catalog/schema.rs`](../../../native/src/catalog/schema.rs): catalog schema steps forward to `CATALOG_SCHEMA_VERSION = 6` (v5 was taken by Task API-F2.15; v1..v5 step cleanly to v6, discarding legacy index tables and creating aggregate-backed index tables with `parent_id`, own and effective deleted state, order keys, derived `home_collection_id` and logical path, and no `snapshot_version` column, while keeping `receipts`, `pending_intents`, `journal_outbox`, `reserved_files`, and `pending_purges`). Catalogs newer than v6 are refused.
  - [`catalog/canonical.rs`](../../../native/src/catalog/canonical.rs), [`catalog/attach.rs`](../../../native/src/catalog/attach.rs), [`catalog/reconcile.rs`](../../../native/src/catalog/reconcile.rs), [`catalog/index_db.rs`](../../../native/src/catalog/index_db.rs): moved `CanonicalRoot` onto `filesquid_api::canonical::Profile`. Snapshot-only folders (`snapshot/` OCFL object) are refused before schema migration with `library_layout_unsupported` and left byte-for-byte unchanged. Reconcile rebuilds missing, foreign, or stale indexes from `files/<id>` and `aggregates/<id>` objects in one journaled `library.reconcile` transaction, rebuilds missing/incomplete/disagreeing derived snapshots under `extensions/filesquid-snapshot/`, restores receipts and clears published intents, and counts missing-parent file objects as `unregistered` without placing them.
  - [`catalog/write.rs`](../../../native/src/catalog/write.rs), [`catalog/apply_aggregate.rs`](../../../native/src/catalog/apply_aggregate.rs), [`catalog/intent.rs`](../../../native/src/catalog/intent.rs): per-object intent records (`objects` with expected head versions), ADR 042 write order (intent -> OCFL object versions -> derived snapshot shards -> SQLite transaction), pre-publication refusal intent cleanup, and crash resume between object versions and derived snapshot rewrite under the same operation ID.
  - [`catalog/mod.rs`](../../../native/src/catalog/mod.rs), [`catalog/rows.rs`](../../../native/src/catalog/rows.rs), [`catalog/placement.rs`](../../../native/src/catalog/placement.rs), [`catalog/register.rs`](../../../native/src/catalog/register.rs), [`catalog/home.rs`](../../../native/src/catalog/home.rs), [`catalog/purge.rs`](../../../native/src/catalog/purge.rs): `SqliteCatalog` implements `aggregate_mode() -> true`, `object_revision`, `deletion_preview`, `is_aggregate_deleted`, and `has_live_children`; expiry purges expired files by own/effective dates and library aggregate retention and never expires an aggregate. Removed obsolete `catalog/project.rs`.
- **`filesquid-desktop`**:
  - [`src/libraries.rs`](../../src/libraries.rs): removed the temporary Wave-4 `.with_legacy_snapshot_open(true)` bridge from `DesktopLibraries::new`, so desktop strictly refuses snapshot-only folders with `library_layout_unsupported`.
  - Integration and BDD test suites updated to the aggregate layout (`tests/integration/aggregate_reconcile.rs`, `tests/features/desktop_libraries_F-001.feature`, `tests/support/library_steps.rs`, `tests/support/import_rig.rs`, `tests/integration/library_routes.rs`, `tests/integration/durable_jobs.rs`, `tests/integration/history_wiring.rs`, `tests/integration/library_catalog.rs`).

## DE-S-009: Per-library SQLite catalog index

| Constraint | Verification |
|---|---|
| Schema step to v6 keeping receipts/intents, no `snapshot_version`, refusal of v7+ | `unit_aggregate_catalog::schema_steps_from_v5_to_v6_keeping_receipts_and_intents_and_refuses_v7` |
| Snapshot-only folder refused before migration and byte-for-byte unchanged | `unit_aggregate_catalog::snapshot_only_folder_is_refused_before_migration_and_byte_for_byte_unchanged` |
| Index rebuilt from file and aggregate objects with `parent_id`, derived home collection and path | `unit_aggregate_catalog::copied_library_rebuilds_from_objects_with_and_without_derived_snapshot_and_validates_ocfl` |

## DE-S-010: Intent, OCFL commit, and reconcile at open

| Constraint | Verification |
|---|---|
| Per-object intent record and crash resume between object versions and derived snapshot shards | `unit_aggregate_catalog::crash_between_object_versions_and_snapshot_rewrite_resumes_once_under_same_op_id`, `catalog_features` (`intent_ocfl_commit_reconcile_NFR-001.feature`) |
| Missing-parent file object counted as `unregistered` in `library.reconcile` and never placed | `unit_aggregate_catalog::file_object_with_missing_parent_is_reported_and_never_placed` |
| Pre-publication refusal (W010 head) discards intent and leaves head unrepaired | `unit_canonical_commit::a_head_without_its_version_inventory_is_refused_and_not_repaired` |
| No-op commands and index refreshes publish no version, receipt, or journal entry | `unit_canonical_commit::a_recorded_no_op_commits_no_version_and_journals_nothing`, `unit_canonical_commit::an_index_refresh_that_changes_nothing_journals_nothing` |

## DE-S-018: Library routes over owner-chosen folders

| Constraint | Verification |
|---|---|
| Desktop refuses snapshot-only folder with 409 `library_layout_unsupported` unchanged | `integration_aggregate_reconcile::desktop_refuses_snapshot_only_folder_with_library_layout_unsupported_unchanged`, `desktop_libraries_F-001.feature` |
| Copied library without `extensions/filesquid-snapshot/` opens through `filesquid://` and validates as OCFL 1.1 before and after | `integration_aggregate_reconcile::copied_library_opens_through_scheme_without_derived_snapshot_and_validates_ocfl`, `desktop_libraries_F-001.feature` |

## API-S-039: Aggregate objects, parent links, derived snapshot, and expiry

| Constraint | Verification |
|---|---|
| Expiry purges files by own/effective dates and library aggregate retention, never expires aggregates (even empty) | `unit_aggregate_catalog::expiry_purges_files_by_record_dates_and_never_expires_aggregates` |

## Verification

Raw test output excerpts for the DE-1.10 unit, integration, and BDD suites (absolute machine paths omitted for portability):

```text
running 6 tests (unit_aggregate_catalog)
test snapshot_only_folder_is_refused_before_migration_and_byte_for_byte_unchanged ... ok
test schema_steps_from_v5_to_v6_keeping_receipts_and_intents_and_refuses_v7 ... ok
test file_object_with_missing_parent_is_reported_and_never_placed ... ok
test crash_between_object_versions_and_snapshot_rewrite_resumes_once_under_same_op_id ... ok
test expiry_purges_files_by_record_dates_and_never_expires_aggregates ... ok
test copied_library_rebuilds_from_objects_with_and_without_derived_snapshot_and_validates_ocfl ... ok
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.48s

running 2 tests (integration_aggregate_reconcile)
test desktop_refuses_snapshot_only_folder_with_library_layout_unsupported_unchanged ... ok
test copied_library_opens_through_scheme_without_derived_snapshot_and_validates_ocfl ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.84s

[Summary] (filesquid-native catalog_features)
3 features
17 scenarios (17 passed)
95 steps (95 passed)

[Summary] (filesquid-desktop features, --features test-webdriver)
9 features
81 scenarios (81 passed)
374 steps (374 passed)
```

Ran `FULL=1 bash scripts/pre-commit.sh` on the head tree:

```text
✅ Branch Validation passed.
✅ Document Sync Validation passed.
✅ Traceability Validation passed: 102 PRD requirements, 91 resolved SRS references.
✅ Portable Documentation validation passed.
✅ Workspace Boundary validation passed.
✅ Archive layer isolation validation passed.
✅ Logging rule validation passed.
✅ Format validation passed.
✅ Documentation validation passed.
✅ Change scope validation passed (181 assertions).
✅ Clippy passed.
✅ Workspace tests passed (unit_aggregate_catalog: 6 passed; unit_canonical_commit: 18 passed; catalog_features: 17 scenarios / 94 steps passed; features: 14 scenarios / 43 steps passed; unit_import_job: 28 passed).
✅ Rustdoc passed (5s).
✅ Clippy (desktop, test-instrumented) passed (6s).
✅ Desktop tests (test-instrumented) passed (88s; features: 9 features, 81 scenarios, 374 steps passed; integration_aggregate_reconcile: 2 passed).
✅ ESLint passed (5s).
✅ TypeScript passed (4s).
✅ Vitest passed (54s; 133 files, 3009 tests passed).
ℹ️  Playwright e2e skipped for apps/filesquid/ui (set FILESQUID_E2E=1 to run).
ℹ️  Desktop packaged-window e2e skipped (set FILESQUID_DESKTOP_E2E=1 to run).
✅ Lint and test validation passed (test scope: full).
✅ All Pre-Commit Hooks Passed! Test scope: full (932s)
```

Not run: Playwright e2e for `apps/filesquid/ui`, desktop packaged-window e2e, and ImageSquid's npm suite (skipped by the hook during the MVP per owner decision 2026-10-23).
