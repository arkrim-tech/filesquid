# Task FS-2.5 Walkthrough: Drive-parity views, search and version restore

Global task: [Task FS-2.5](../../../../../../resources/implementation-plan.md#task-fs-2.5) ([ADR 041](../../../../../../resources/architecture/041-owner-folder-libraries-and-home-collections.md)). It ran as 16 module rows on their own branches, 11 in `filesquid-api` and 5 in `@filesquid/ui`. All 16 were ticked on `main` before this close-out. Each row's walkthrough holds its own failing runs, raw test output and SRS mapping. This walkthrough indexes them, records how the task's requirements are tested on `main` today, and holds the raw output of the verification commands of the task's Agent Prompt, run for this close-out on 2026-12-11 against `main` at `9650d76`.

The task closes on these 16 rows (owner decision 2026-12-10, the MVP cut). API-F2.22, API-F2.24, API-F2.25, API-F2.26, API-F2.31, API-F2.34, UI-F2.17, UI-F2.20 and UI-F2.22 moved to Task FS-2.10 (Release 0.2.0) and are not part of it. Until Task FS-2.10 the MVP has no ZIP download, no library history object, no drag-and-drop upload and no Recent view in the default UI, and copies over 64 MiB are refused.

## Summary of changes

- This walkthrough.
- The Task FS-2.5 box in `resources/implementation-plan.md`, with a Status line that records the open gaps below, and its row in `resources/implementation-plan-checklist.md`, with the MVP progress redrawn (`python3 scripts/docs/update_mvp_progress.py`).
- No code changes. The task had no Plan or ToDos document to delete.

## Module rows

| Row | Title | Walkthrough | Pull requests |
|---|---|---|---|
| [API-F2.2](../plan.md) | View operation, preferences, storage use, copy, move and ZIP download (narrowed 2026-10-31 to what parts 1 and 2 delivered; the ZIP download is API-F2.22 in Task FS-2.10) | [Task-API-F2.2-Walkthrough.md](./Task-API-F2.2-Walkthrough.md) | [#104](https://github.com/arkrim-tech/filesquid/pull/104), [#117](https://github.com/arkrim-tech/filesquid/pull/117) |
| [API-F2.3](../plan.md) | Search operation and operator grammar | [Task-API-F2.3-Walkthrough.md](./Task-API-F2.3-Walkthrough.md) | [#120](https://github.com/arkrim-tech/filesquid/pull/120) |
| [API-F2.5](../plan.md) | Version listing, labels, restore and history size | [Task-API-F2.5-Walkthrough.md](./Task-API-F2.5-Walkthrough.md) | [#99](https://github.com/arkrim-tech/filesquid/pull/99) |
| [API-F2.13](../plan.md) | Command envelopes and operation-ID idempotency on the file write routes | [Task-API-F2.13-Walkthrough.md](./Task-API-F2.13-Walkthrough.md) | [#135](https://github.com/arkrim-tech/filesquid/pull/135) |
| [API-F2.14](../plan.md) | Home collections for uploads, copies and moves | [Task-API-F2.14-Walkthrough.md](./Task-API-F2.14-Walkthrough.md) | [#156](https://github.com/arkrim-tech/filesquid/pull/156), [#159](https://github.com/arkrim-tech/filesquid/pull/159) |
| [API-F2.15](../plan.md) | Recently deleted filter, restore, retention and expiry settings, and retirement of "unfiled" | [Task-API-F2.15-Walkthrough.md](./Task-API-F2.15-Walkthrough.md) | [#166](https://github.com/arkrim-tech/filesquid/pull/166) |
| [API-F2.19](../plan.md) | Command envelopes on the library routes | [Task-API-F2.19-Walkthrough.md](./Task-API-F2.19-Walkthrough.md) | [#147](https://github.com/arkrim-tech/filesquid/pull/147), [#154](https://github.com/arkrim-tech/filesquid/pull/154) |
| [API-F2.21](../plan.md) | View and search row facts, the Recent view and destination identifiers | [Task-API-F2.21-Walkthrough.md](./Task-API-F2.21-Walkthrough.md) | [#183](https://github.com/arkrim-tech/filesquid/pull/183) |
| [API-F2.30](../plan.md) | Configurable expiry interval for Recently deleted | [Task-API-F2.30-Walkthrough.md](./Task-API-F2.30-Walkthrough.md) | [#180](https://github.com/arkrim-tech/filesquid/pull/180) |
| [API-F2.32](../plan.md) | Create-collection route | [Task-API-F2.32-Walkthrough.md](./Task-API-F2.32-Walkthrough.md) | [#202](https://github.com/arkrim-tech/filesquid/pull/202) |
| [API-F2.35](../plan.md) | Dependency fixes for the wasm32 build of filesquid-api | [Task-API-F2.35-Walkthrough.md](./Task-API-F2.35-Walkthrough.md) | [#204](https://github.com/arkrim-tech/filesquid/pull/204) |
| [UI-F2.18](../../../../ui/resources/plan.md) | Conform the built surfaces and the shell to the active v3 mockups | [Task-UI-F2.18-Walkthrough.md](../../../../ui/resources/tasks/Task-UI-F2.18-Walkthrough.md) | [#133](https://github.com/arkrim-tech/filesquid/pull/133) |
| [UI-F2.8](../../../../ui/resources/plan.md) | Drive-style views, sorting, selection and preferences | [Task-UI-F2.8-Walkthrough.md](../../../../ui/resources/tasks/Task-UI-F2.8-Walkthrough.md) | [#152](https://github.com/arkrim-tech/filesquid/pull/152) |
| [UI-F2.9](../../../../ui/resources/plan.md) | Global search bar and filter chips | [Task-UI-F2.9-Walkthrough.md](../../../../ui/resources/tasks/Task-UI-F2.9-Walkthrough.md) | [#155](https://github.com/arkrim-tech/filesquid/pull/155) |
| [UI-F2.11](../../../../ui/resources/plan.md) | Versions panel labels, download and history size | [Task-UI-F2.11-Walkthrough.md](../../../../ui/resources/tasks/Task-UI-F2.11-Walkthrough.md) | [#145](https://github.com/arkrim-tech/filesquid/pull/145) |
| [UI-F2.19](../../../../ui/resources/plan.md) | Preview top bar and zoom chip | [Task-UI-F2.19-Walkthrough.md](../../../../ui/resources/tasks/Task-UI-F2.19-Walkthrough.md) | [#181](https://github.com/arkrim-tech/filesquid/pull/181), [#184](https://github.com/arkrim-tech/filesquid/pull/184) |

## Open gaps

- **Playwright did not run.** `npm run test:e2e` in `apps/filesquid/ui` could not start a browser on this machine (output below), so the Playwright specs of this task's surfaces (`tests/e2e/preview/drive-view.spec.ts`, `search.spec.ts`, `versions-panel.spec.ts`, `preview-top-bar.spec.ts`, `mockup-fidelity.spec.ts` and the server-backed `tests/e2e/` suite) were not run for this close-out. They still have to pass on a machine with the matching browser build.
- **No coverage report.** See "Coverage" below.
- **wasm32 build of `filesquid-api`.** API-F2.35 was narrowed on 2026-12-11 to its two dependency fixes. The crate does not build for `wasm32-unknown-unknown` yet ([API-S-010](../srs.md) "Known gap"); the `Send` work is API-F5.1 in Task FS-5.1. This machine has no `wasm32-unknown-unknown` target installed, so the build was not attempted here; the [API-F2.35 walkthrough](./Task-API-F2.35-Walkthrough.md) holds the last recorded attempt.

## SRS mapping

The tables name the tests on `main` that cover each requirement. Every Cargo and Vitest test that executed in the runs below passed. Not everything named here executed:

- The cucumber harnesses skip the scenarios whose steps are not bound yet; the run's summaries below count them. Of the features named here, one is skipped whole: all 32 scenarios of `file_search_query_language_F-063.feature` (outline rows counted) stop at their background step, which needs `filesquid-server` users that the harness does not provide yet ([API-F2.3 walkthrough](./Task-API-F2.3-Walkthrough.md), "Remaining"). Search is tested through `search_operation_API-S-012.feature` and `tests/integration/search.rs`.
- Vitest skipped 1 of its 2,977 tests: a case of `tests/unit/test-scripts.test.ts` that skips itself on Windows or when run as root, as this run was.
- The feature files under `apps/filesquid/ui/tests/features/` are the acceptance scenarios; no runner executes them. The Vitest and Playwright tests beside them in each row are what runs.
- The Playwright specs did not run (see "Open gaps").

## SRS-F-062: Drive-style views, sorting, selection and layout preferences

| Requirement of the task | Tests on `main` |
|---|---|
| View operation, sort keys, storage use per collection, preferences ([API-S-011](../srs.md), API-F2.2) | [`view_copy_and_storage_use_API-S-011.feature`](../../tests/features/view_copy_and_storage_use_API-S-011.feature), [`preferences_downloads_listings_API-S-011.feature`](../../tests/features/preferences_downloads_listings_API-S-011.feature); `tests/integration/drive.rs`, `drive_views.rs`, `scope_listing.rs` |
| Row facts (library, head version, home collection and its title, folder counts and bytes), the Recent view and destination identifiers (API-F2.21) | [`row_facts_recent_and_destinations_API-S-011.feature`](../../tests/features/row_facts_recent_and_destinations_API-S-011.feature); `tests/integration/row_facts.rs`, `navigation.rs` |
| Drive-style views, sorting, selection and preferences in the default UI ([UI-S-006](../../../../ui/resources/srs.md), [UI-S-017](../../../../ui/resources/srs.md), UI-F2.8) | [`drive_style_views_and_preferences_F-062.feature`](../../../../ui/tests/features/drive_style_views_and_preferences_F-062.feature); Vitest `tests/ui/drive-view.test.ts`, `drive-shell.test.ts`, `tests/unit/drive-model.test.ts`, `drive-selection.test.ts`, `drive-source.test.ts`, `preferences.test.ts`, `user-preferences.test.ts`; Playwright `tests/e2e/preview/drive-view.spec.ts` (not run) |
| Shell, tokens and built surfaces conform to the active v3 mockups ([UI-S-024](../../../../ui/resources/srs.md) to UI-S-033, UI-F2.18) | Vitest `tests/ui/app-shell.test.ts`, `tests/unit/theme.test.ts`, `contrast.test.ts`, `component-styles.test.ts`, `distribution-tables.test.ts`; Playwright `tests/e2e/preview/mockup-fidelity.spec.ts` (not run) |
| Preview top bar and zoom chip of mockup 22, without the deferred filmstrip ([UI-S-031](../../../../ui/resources/srs.md), UI-F2.19) | [`preview_top_bar_and_zoom_chip_UI-S-031.feature`](../../../../ui/tests/features/preview_top_bar_and_zoom_chip_UI-S-031.feature); Vitest `tests/ui/file-preview.test.ts`, `tests/unit/zoom.test.ts`; Playwright `tests/e2e/preview/preview-top-bar.spec.ts` (not run) |

## SRS-F-063: File search query language and filter chips

| Requirement of the task | Tests on `main` |
|---|---|
| Search operation and operator grammar, filtered by permission before ranking ([API-S-012](../srs.md), API-F2.3) | [`search_operation_API-S-012.feature`](../../tests/features/search_operation_API-S-012.feature); `tests/integration/search.rs`; [`file_search_query_language_F-063.feature`](../../tests/features/file_search_query_language_F-063.feature) (skipped whole, see above) |
| Global search bar, results and filter chips ([UI-S-007](../../../../ui/resources/srs.md), [UI-S-030](../../../../ui/resources/srs.md), UI-F2.9) | [`global_search_bar_and_filter_chips_UI-S-030.feature`](../../../../ui/tests/features/global_search_bar_and_filter_chips_UI-S-030.feature); Vitest `tests/ui/search-bar.test.ts`, `search-results.test.ts`, `search-route.test.ts`, `tests/unit/search-model.test.ts`, `search-source.test.ts`; Playwright `tests/e2e/preview/search.spec.ts` (not run) |

## SRS-F-065: File version history and retention

| Requirement of the task | Tests on `main` |
|---|---|
| Version listing, labels, restore and history size with no thinning ([API-S-014](../srs.md), API-F2.5) | [`version_history_labels_restore_API-S-014.feature`](../../tests/features/version_history_labels_restore_API-S-014.feature); `tests/integration/versions.rs` |
| Versions panel: download, edit label and history size ([UI-S-009](../../../../ui/resources/srs.md), UI-F2.11) | [`file_version_history_F-065.feature`](../../../../ui/tests/features/file_version_history_F-065.feature); Vitest `tests/ui/versions-panel.test.ts`, `version-label.test.ts`, `tests/unit/versions-model.test.ts`, `version-label-source.test.ts`; Playwright `tests/e2e/preview/versions-panel.spec.ts` (not run) |

## SRS-F-004: Collections, folders and navigation

| Requirement of the task | Tests on `main` |
|---|---|
| Every upload, copy and move names a destination collection and is refused without one; numbered names up to 9,999 at a taken logical path (API-S-011, [API-S-019](../srs.md), API-F2.14) | [`home_collections_API-S-011.feature`](../../tests/features/home_collections_API-S-011.feature), [`moves_renames_and_folders_API-S-011.feature`](../../tests/features/moves_renames_and_folders_API-S-011.feature); `tests/integration/home_collections.rs`; `tests/unit/collection_path.rs` |
| Create-collection route (API-S-019, API-F2.32) | [`create_collection_route_API-S-019.feature`](../../tests/features/create_collection_route_API-S-019.feature); `tests/integration/create_collection.rs` |

## SRS-F-008: Deletion, hidden files and duplicate review

| Requirement of the task | Tests on `main` |
|---|---|
| Recently deleted as a filter over deleted files, restore, retention, the tombstone or full deletion at expiry, retirement of "unfiled" (API-S-019, API-F2.15) | [`recently_deleted_API-S-019.feature`](../../tests/features/recently_deleted_API-S-019.feature); `tests/integration/recently_deleted.rs`, `tests/unit/recently_deleted.rs` |
| Expiry at launch and then at a configurable interval, default 1 hour (API-S-019, API-F2.30) | [`expiry_interval_API-S-019.feature`](../../tests/features/expiry_interval_API-S-019.feature) |

## SRS-F-056: Single FileSquid API

| Requirement of the task | Tests on `main` |
|---|---|
| Command envelopes and operation-ID idempotency on the file write routes ([API-S-002](../srs.md), [UI-S-012](../../../../ui/resources/srs.md), API-F2.13) | [`file_command_envelopes_API-S-002.feature`](../../tests/features/file_command_envelopes_API-S-002.feature); `tests/integration/file_commands.rs`; Vitest `tests/unit/commands.test.ts`, `files-ops.test.ts` |
| Command envelopes on the library routes (API-S-002, API-F2.19) | [`library_command_envelopes_API-S-002.feature`](../../tests/features/library_command_envelopes_API-S-002.feature); `tests/integration/library_commands.rs`; Vitest `tests/unit/library-client.test.ts` |
| `openapi.json` and the generated `schema.d.ts` agree with the code | `tests/unit/contract.rs`, `schema_check.rs`; Vitest `tests/unit/contract.test.ts` |
| wasm32 dependency fixes ([API-S-010](../srs.md), API-F2.35) | The build is a known gap (see "Open gaps"); [API-F2.35 walkthrough](./Task-API-F2.35-Walkthrough.md) |

## Test output

All commands are those of the task's Agent Prompt, run from `apps/filesquid` (Cargo) and `apps/filesquid/ui` (npm). The Cargo commands ran through the hook's `cargo_locked` wrapper with `CARGO_TARGET_DIR` set to the lane's shared target and `TMPDIR` on a memory file system.

### `cargo fmt --all --check`

Exit 0, no output.

### `cargo clippy --workspace --all-targets --locked -- -D warnings`

Exit 0. Last line:

```text
    Finished `dev` profile [unoptimized] target(s) in 0.41s
```

### `cargo test --workspace --locked`

Exit 0: 217 `test result` lines with 2950 tests passed and 0 failed, and the cucumber harnesses' summaries:

```text
571 scenarios (413 passed, 158 skipped)
2083 steps (1925 passed, 158 skipped)
38 scenarios (30 passed, 8 skipped)
97 steps (89 passed, 8 skipped)
13 scenarios (13 passed)
42 steps (42 passed)
72 scenarios (68 passed, 4 skipped)
229 steps (225 passed, 4 skipped)
59 scenarios (58 passed, 1 skipped)
181 steps (180 passed, 1 skipped)
16 scenarios (16 passed)
83 steps (83 passed)
14 scenarios (14 passed)
43 steps (43 passed)
166 scenarios (163 passed, 3 skipped)
793 steps (790 passed, 3 skipped)
18 scenarios (18 passed)
81 steps (81 passed)
5 scenarios (5 passed)
26 steps (26 passed)
```

The skipped scenarios are those whose steps later tasks add (the rows moved to Task FS-2.10 among them). Every `test result` line of the run:

```text
test result: ok. 88 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.50s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.11s
test result: ok. 26 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.37s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.46s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.23s
test result: ok. 35 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.63s
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 16.01s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.12s
test result: ok. 30 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.30s
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
test result: ok. 37 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.08s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.34s
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 35 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.79s
test result: ok. 41 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.43s
test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.27s
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 31 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 31 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.50s
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.17s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 37 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.11s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.16s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.52s
test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.30s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.20s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.22s
test result: ok. 29 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.26s
test result: ok. 27 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.22s
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.37s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.36s
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.22s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.20s
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.77s
test result: ok. 55 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.61s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.00s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.74s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.46s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.43s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.26s
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 18.45s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 31 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 71 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 47 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 29 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.84s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.16s
test result: ok. 37 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.75s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.27s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.75s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.19s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.94s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.68s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 45 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
test result: ok. 30 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.43s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.52s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.22s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.24s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.84s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.20s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.61s
test result: ok. 36 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.24s
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.19s
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.47s
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.17s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
test result: ok. 35 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.02s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.21s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### `@filesquid/ui`: `npm run lint`, `npm run check`, `npm test`

`npm run lint` and `npm run check` exit 0 with no findings. `npm test`, exit 0:

```text
 Test Files  130 passed (130)
      Tests  2976 passed | 1 skipped (2977)
   Start at  20:21:33
   Duration  51.64s (transform 5.24s, setup 3.62s, import 20.39s, tests 56.76s, environment 55.50s)

JUNIT report written to /home/user/filesquid/apps/filesquid/ui/tests/allure-results/vitest-junit.xml
```

### `@filesquid/ui`: `npm run test:e2e` (Playwright), could not run on this machine

Exit 1. Every test failed before it started, because the browser build this package's Playwright needs (`chromium_headless_shell-1248`) is not installed on this machine, which has build 1243 only. This environment forbids `npx playwright install`, and the package's Playwright configuration takes no other browser path, so the suite could not run here. Raw output (the three configurations and the first error):

```text
> @filesquid/ui@0.1.0 pretest:e2e
> node tests/support/clean-results.mjs tests/allure-results/playwright tests/allure-results/playwright-junit.xml tests/allure-results/playwright-preview-junit.xml tests/allure-results/playwright-performance-junit.xml tests/allure-results/performance
> @filesquid/ui@0.1.0 test:e2e
> node tests/support/run-e2e.mjs
Running 42 tests using 2 workers
  42 failed
Running 295 tests using 2 workers
  295 failed
Running 31 tests using 1 worker
  31 failed
    Error: browserType.launch: Executable doesn't exist at /opt/pw-browsers/chromium_headless_shell-1248/chrome-headless-shell-linux64/chrome-headless-shell
    ╔════════════════════════════════════════════════════════════╗
    ║ Looks like Playwright was just installed or updated.       ║
    ║ Please run the following command to download new browsers: ║
    ║                                                            ║
    ║     npx playwright install                                 ║
    ║                                                            ║
    ║ <3 Playwright Team                                         ║
```

## Coverage

No coverage report was produced. The suites ran, so [`REVIEW.md`](../../../../../../REVIEW.md) asks for one, and this close-out does not meet that. The repository sets no numeric coverage threshold, no Architecture Decision Record approves a coverage tool, and none is installed in the Cargo workspace or in `@filesquid/ui` (its `package.json` has no coverage provider), so there was nothing to run without adding a dependency, which this documentation task may not do. No exemption has been approved; the gap is recorded in the task's Status line for the owner. The "SRS mapping" tables above stand in for it: they name the tests that cover each requirement.

## Mocked Environment Variables

None.

## Hook run

`FULL=1 bash scripts/pre-commit.sh` on the head commit; its `Test scope:` line is in the pull request.
