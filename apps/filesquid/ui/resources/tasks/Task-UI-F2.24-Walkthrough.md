# Task UI-F2.24 Walkthrough: Deletion warning on the built remove control, the unsupported-layout refusal and the contract change

## Summary of Changes

Implemented Task `UI-F2.24` in `apps/filesquid/ui/` (plus matching white-label keys in `apps/imagesquid/src/theme/labels.en.json`) following strict TDD (failing unit and UI tests written and verified red before implementation):

1. **API `ErrorSubCode` parsing and HTTP 409 command conflict preservation (`src/api/client.ts`, `src/api/commands.ts`, `src/libraries/client-source.ts`, `src/files/source.ts`):**
   - Parsed contract `ErrorSubCode` values into `ApiError.sub_code` via `errorBody()`.
   - Updated `FileSquidClient.outcome()` so HTTP 409 command conflicts read and preserve `sub_code` on `CommandAnswer` (`conflictOutcome(operationId, body.sub_code)`), and propagated `sub_code` on thrown `ApiError(409, ...)` in `ClientLibrarySource` and `ClientFileSource`.
   - Added `ClientFileSource.collectionMove()` sending `POST /api/v1/files/moves` with per-object `expected_revision` in `CommandEnvelope`.

2. **Unsupported-layout refusal (`library_layout_unsupported`) on open-library surface (`src/libraries/errors.ts`, `src/components/library-parts.ts`, `src/components/fs-library-start.ts`):**
   - Mapped HTTP 409 `library_layout_unsupported` on `open` to `{ kind: "unsupported-layout", text: labels.libraryLayoutUnsupported }`.
   - Rendered the plain-words refusal alert explaining that the library was made by a development build of FileSquid, cannot be opened by this version, must be created again, and that nothing in the folder was changed.
   - Offered **Create library** (`data-action="create-library"`) and **Choose another folder** (`data-action="choose-another-folder"`), cleared `this.progress` so no retry loop can run, and kept `<fs-states>` hidden.

3. **Deletion warning on the built remove control (`src/drive/deletion-source.ts`, `src/drive/model.ts`, `src/drive/actions.ts`, `src/components/drive-entries.ts`, `src/components/drive-dialogs.ts`, `src/components/fs-drive-view.ts`, `src/app/main.ts`):**
   - Added `ClientAggregateDeletionSource` (`GET /api/v1/recently-deleted/deletion-preview` and `POST /api/v1/recently-deleted/commands` with `confirmed: true` and the aggregate object's head version as `expected_revision`).
   - Added `deleteAggregateDialog()` in `drive-dialogs.ts`: keeps **Delete** disabled while the preview loads, focuses **Cancel** initially, displays file and descendant folder counts and every listed virtual collection (`textContent` only), states when the list is cut at 1,000 with the total count, keeps **Delete** disabled on preview error, aborts in-flight preview reads on Cancel/Escape/disconnect, and sends no delete request on Cancel.
   - Wired **Remove** on removable folder/collection rows in `<fs-drive-view>` and `main.ts`.

4. **Four parent refusals in the move surface (`src/files/ops.ts`, `src/components/drive-dialogs.ts`, `src/drive/actions.ts`, `src/components/fs-drive-view.ts`, `src/imports/model.ts`, `src/imports/destination-source.ts`):**
   - Added `moveFailureText()` wording all four `API-S-039` parent refusals (`parent_not_found`, `parent_not_allowed`, `parent_cycle`, `parent_too_deep`) from the label table.
   - Wired destination resolution (`GET /api/v1/navigation/destination`) and `collectionMove` in `<fs-drive-view>` with per-object `expected_revision` on `POST /api/v1/files/moves`.

5. **White-label label tables and BDD features (`src/theme/labels.ts`, `src/theme/labels.en.json`, `apps/imagesquid/src/theme/labels.en.json`, `tests/features/*.feature`):**
   - Added all 17 new label keys to `REQUIRED_LABEL_KEYS`, FileSquid's default `labels.en.json`, and ImageSquid's `labels.en.json` (no new CSS tokens required; `tests/unit/distribution-tables.test.ts` passes).
   - Added Gherkin scenarios to `tests/features/independent_local_library_and_ownership_F-001.feature` and `tests/features/albums_folders_and_navigation_F-004.feature`.

## SRS Traceability

- **UI-S-029 — Recently deleted, collection deletion, restore, duplicate names, write refusals and their settings:** Covered by `tests/unit/aggregate-deletion-and-refusals.test.ts`, `tests/ui/aggregate-deletion-and-refusals.test.ts`, `tests/e2e/preview/aggregate-deletion-and-refusals.spec.ts`, and `tests/features/albums_folders_and_navigation_F-004.feature`.
- **UI-S-002 — Default UI Drive-style browser, destination rules, recently deleted and restore:** Covered by `tests/ui/aggregate-deletion-and-refusals.test.ts`, `tests/e2e/preview/aggregate-deletion-and-refusals.spec.ts`, and `tests/e2e/preview/drive-view.spec.ts`.
- **UI-S-005 — Distribution label table and token completeness:** Covered by `tests/unit/distribution-tables.test.ts`.
- **UI-S-012 — FileSquidClient transport and CommandEnvelope:** Covered by `tests/unit/aggregate-deletion-and-refusals.test.ts` and `tests/unit/client-io.test.ts`.
- **UI-S-013 — Production-build UI test suite (`vite build` plus `vite preview`):** Covered by `tests/e2e/preview/aggregate-deletion-and-refusals.spec.ts`.
- **API-S-039 — Aggregate objects, parent links and the derived snapshot:** Covered by `tests/unit/aggregate-deletion-and-refusals.test.ts`, `tests/ui/aggregate-deletion-and-refusals.test.ts`, `tests/e2e/preview/aggregate-deletion-and-refusals.spec.ts`, and `tests/features/independent_local_library_and_ownership_F-001.feature`.

## Test Execution Output

### Suites Run vs Not Run

- **Ran:**
  - Vitest unit and UI suites (`npm test` in `apps/filesquid/ui`, 133 test files / 3,003 tests, including `tests/unit/distribution-tables.test.ts`).
  - Playwright production preview suite (`npx playwright test --config=playwright.preview.config.ts` against `vite build` + `vite preview`):
    - Targeted run of `aggregate-deletion-and-refusals.spec.ts`, `drive-view.spec.ts`, and `library.spec.ts`: **46 passed (46/46)**.
    - Full preview suite run: **299 passed, 2 failed** (`tests/e2e/preview/first-use.spec.ts:78` light and dark, reading `input.input` `borderColour` mid-150ms `--fs-motion-duration` transition — the documented pre-existing `UI-F2.23` transition flake in `apps/filesquid/ui/resources/plan.md`, untouched by this task).
  - Pre-commit hook (`bash scripts/pre-commit.sh`, `Test scope: npm:apps/filesquid/ui`).
- **Did not run:**
  - Server-backed Playwright suite (`playwright.config.ts`, requires a `filesquid-server` build).
  - Performance Playwright suite (`playwright.performance.config.ts`).

### Raw Vitest Output

```text
> @filesquid/ui@0.1.0 test
> vitest run

 ✓ tests/unit/distribution-tables.test.ts (7 tests)
 ✓ tests/unit/aggregate-deletion-and-refusals.test.ts (12 tests)
 ✓ tests/ui/aggregate-deletion-and-refusals.test.ts (9 tests)
 ...
 Test Files  133 passed (133)
      Tests  3003 passed (3003)
   Duration  13.80s
```

### Raw Playwright Preview Output (Targeted Affected Specs)

```text
npx playwright test --config=playwright.preview.config.ts \
  tests/e2e/preview/aggregate-deletion-and-refusals.spec.ts \
  tests/e2e/preview/drive-view.spec.ts \
  tests/e2e/preview/library.spec.ts

Running 46 tests using 3 workers
  46 passed (15.5s)
```

### Raw Playwright Preview Output (Full Preview Suite)

```text
npx playwright test --config=playwright.preview.config.ts

Running 301 tests using 5 workers
  2 failed
    [chromium] › tests/e2e/preview/first-use.spec.ts:78:5 › light theme › first use (57, UI-S-034): the dialog over the welcome screen, region by region
    [chromium] › tests/e2e/preview/first-use.spec.ts:78:5 › dark theme › first use (57, UI-S-034): the dialog over the welcome screen, region by region
  299 passed (34.2s)
```

### Pre-Commit Hook

```text
Test scope: npm:apps/filesquid/ui
```
