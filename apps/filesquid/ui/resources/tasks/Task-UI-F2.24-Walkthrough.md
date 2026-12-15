# Task UI-F2.24 Walkthrough: Deletion warning on the built remove control, the unsupported-layout refusal and the contract change

## Summary of Changes

Implemented Task `UI-F2.24` in `apps/filesquid/ui/` (plus matching white-label keys in `apps/imagesquid/src/theme/labels.en.json`) following strict TDD:

1. **API `ErrorSubCode` parsing and HTTP 409 command conflict preservation (`src/api/client.ts`, `src/api/commands.ts`, `src/libraries/client-source.ts`, `src/files/source.ts`):**
   - Parsed contract `ErrorSubCode` values into `ApiError.sub_code` via `errorBody()`, keeping `response.text()` inside the `try` block of `readErrorBody()`.
   - Updated `FileSquidClient.outcome()` so HTTP 409 command conflicts read and preserve `sub_code` on `CommandAnswer` (`conflictOutcome(operationId, body.sub_code)`), and propagated `sub_code` on thrown `ApiError(409, ...)` in `ClientLibrarySource` and `ClientFileSource`.
   - Added `ClientFileSource.collectionMove()` typed with `FileMoveResult` (`NonNullable<FileMoveOutcome["result"]>`) sending `POST /api/v1/files/moves` with per-object `expected_revision` in `CommandEnvelope`.

2. **Unsupported-layout refusal (`library_layout_unsupported`) on open-library surface (`src/libraries/errors.ts`, `src/components/library-parts.ts`, `src/components/fs-library-start.ts`):**
   - Mapped HTTP 409 `library_layout_unsupported` on `open` to `{ kind: "unsupported-layout", text: labels.libraryLayoutUnsupported }`.
   - Rendered the plain-words refusal alert explaining that the library was made by a development build of FileSquid, cannot be opened by this version, must be created again, and that nothing in the folder was changed.
   - Offered **Create library** (`data-action="create-library"`) and **Choose another folder** (`data-action="choose-another-folder"`), moved focus to the first action button when shown, restored focus to the feedback container on `clear()`, cleared `this.progress` so no retry loop can run, preserved `recover` flow restart on **Choose another folder**, and kept `<fs-states>` hidden.

3. **Deletion warning on the built remove control (`src/drive/deletion-source.ts`, `src/drive/model.ts`, `src/drive/actions.ts`, `src/components/drive-entries.ts`, `src/components/drive-dialogs.ts`, `src/components/fs-drive-view.ts`, `src/app/main.ts`):**
   - Added `ClientAggregateDeletionSource` (`GET /api/v1/recently-deleted/deletion-preview` with non-negative safe integer count validation and `POST /api/v1/recently-deleted/commands` with `confirmed: true`, stable `operationId` reuse across retries, and the aggregate object's head version as `expected_revision`).
   - Added `deleteAggregateDialog()` in `drive-dialogs.ts` reusing `folderCountText` from `src/drive/model.ts`: keeps **Delete** disabled while the preview loads, focuses **Cancel** initially, displays file and descendant folder counts and every listed virtual collection (`textContent` only), states when the list is cut at 1,000 with the total count, keeps **Delete** disabled on preview error while offering **Try again**, aborts in-flight preview reads on Cancel/Escape/disconnect, keeps the dialog open with error and re-enabled **Delete** on confirm failure, and sends no delete request on Cancel.
   - Wired **Remove** on removable folder/collection rows in `<fs-drive-view>` (requiring both `deletions` and `actions` so no revision is fabricated) and `main.ts`.

4. **Four parent refusals in the move surface (`src/files/ops.ts`, `src/components/drive-dialogs.ts`, `src/drive/actions.ts`, `src/components/fs-drive-view.ts`, `src/imports/model.ts`, `src/imports/destination-source.ts`):**
   - Added `moveFailureText()` wording all four `API-S-039` parent refusals (`parent_not_found`, `parent_not_allowed`, `parent_cycle`, `parent_too_deep`) from the label table.
   - Wired destination resolution (`GET /api/v1/navigation/destination`, refusing empty/non-string `folder` values), cross-library destination guard in `DriveActions.moveOrCopy`, partial-commit view refresh on multi-row move failure, and `collectionMove` in `<fs-drive-view>` with per-object `expected_revision` on `POST /api/v1/files/moves`.

5. **White-label label tables and BDD features (`src/theme/labels.ts`, `src/theme/labels.en.json`, `apps/imagesquid/src/theme/labels.en.json`, `tests/features/*.feature`):**
   - Added all 15 new label keys to `REQUIRED_LABEL_KEYS`, FileSquid's default `labels.en.json`, and ImageSquid's `labels.en.json` (no new CSS tokens required; `tests/unit/distribution-tables.test.ts` passes).
   - Added Gherkin scenarios to `tests/features/independent_local_library_and_ownership_F-001.feature` and `tests/features/albums_folders_and_navigation_F-004.feature`.

## UI-S-029 Recently deleted, collection deletion, restore, duplicate names, write refusals and their settings

Covered by `tests/unit/aggregate-deletion-and-refusals.test.ts`, `tests/ui/aggregate-deletion-and-refusals.test.ts`, `tests/e2e/preview/aggregate-deletion-and-refusals.spec.ts`, and `tests/features/albums_folders_and_navigation_F-004.feature`: deletion warning confirmation dialog populated from `GET /api/v1/recently-deleted/deletion-preview` (counts, virtual collections, 1,000 truncation notice with total, disabled Delete while loading or on failure with Try again, Cancel sends no delete, Escape/disconnect aborts preview, initial focus on Cancel, confirmed delete sends `confirmed: true` with stable `operationId` and aggregate `expected_revision`).

## UI-S-002 Default UI Drive-style browser, destination rules, recently deleted and restore

Covered by `tests/ui/aggregate-deletion-and-refusals.test.ts`, `tests/e2e/preview/aggregate-deletion-and-refusals.spec.ts`, and `tests/e2e/preview/drive-view.spec.ts`: folder/collection remove entry on `<fs-drive-view>`, destination-resolved move with cross-library guard, partial-commit refresh, and all four `API-S-039` parent refusals worded in the move dialog.

## UI-S-005 Distribution label table and token completeness

Covered by `tests/unit/distribution-tables.test.ts`: every new label key is present and non-empty in `apps/filesquid/ui/src/theme/labels.ts`, `apps/filesquid/ui/src/theme/labels.en.json`, and `apps/imagesquid/src/theme/labels.en.json`.

## UI-S-012 FileSquidClient transport and CommandEnvelope

Covered by `tests/unit/aggregate-deletion-and-refusals.test.ts` and `tests/unit/client-io.test.ts`: `ApiError.sub_code` parsing, HTTP 409 command conflict `sub_code` preservation, and per-object `expected_revision` on `CommandEnvelope` for `POST /api/v1/recently-deleted/commands` and `POST /api/v1/files/moves`.

## UI-S-013 Production-build UI test suite (`vite build` plus `vite preview`)

Covered by `tests/e2e/preview/aggregate-deletion-and-refusals.spec.ts`: light and dark themes at 1440 x 900 against `vite build` + `vite preview` with strict DOM assertions, computed style checks, and zero unexpected console or page errors.

## API-S-039 Aggregate objects, parent links and the derived snapshot

Covered by `tests/unit/aggregate-deletion-and-refusals.test.ts`, `tests/ui/aggregate-deletion-and-refusals.test.ts`, `tests/e2e/preview/aggregate-deletion-and-refusals.spec.ts`, and `tests/features/independent_local_library_and_ownership_F-001.feature`: `library_layout_unsupported` refusal on open/recover without retry loop, deletion preview and confirmed aggregate delete with aggregate head `expected_revision`, and all four parent refusals (`parent_not_found`, `parent_not_allowed`, `parent_cycle`, `parent_too_deep`).

## Test Execution Output

### Suites Run vs Not Run

- **Ran:**
  - Vitest unit and UI suites (`npm test` in `apps/filesquid/ui`, including `tests/unit/distribution-tables.test.ts`).
  - Playwright production preview suite (`npx playwright test --config=playwright.preview.config.ts` against `vite build` + `vite preview`): targeted run of `aggregate-deletion-and-refusals.spec.ts`, `drive-view.spec.ts`, and `library.spec.ts` (46/46 passed), plus full preview suite (299/301 passed; the 2 failures are `tests/e2e/preview/first-use.spec.ts:78` light and dark reading `input.input` `borderColour` mid-150ms `--fs-motion-duration` transition — the documented pre-existing `UI-F2.23` flake in `apps/filesquid/ui/resources/plan.md`).
  - Pre-commit hook (`bash scripts/pre-commit.sh`, `Test scope: npm:apps/filesquid/ui`).
- **Did not run:**
  - Server-backed Playwright suite (`playwright.config.ts`, requires a `filesquid-server` build).
  - Performance Playwright suite (`playwright.performance.config.ts`).

### TDD Red-Phase Failing Output (Before Implementation)

```text
$ npx vitest run tests/unit/aggregate-deletion-and-refusals.test.ts tests/ui/aggregate-deletion-and-refusals.test.ts

 FAIL  tests/unit/aggregate-deletion-and-refusals.test.ts
Error: Cannot find module '../../src/drive/deletion-source' imported from tests/unit/aggregate-deletion-and-refusals.test.ts
 ❯ tests/unit/aggregate-deletion-and-refusals.test.ts:13:1
     13| import { ClientAggregateDeletionSource } from "../../src/drive/deletion-source";
       | ^
```

### Raw Targeted Vitest Output (Task Tests and Distribution Table Check)

```text
$ npx vitest run tests/unit/aggregate-deletion-and-refusals.test.ts tests/ui/aggregate-deletion-and-refusals.test.ts tests/unit/distribution-tables.test.ts

 ✓ tests/unit/distribution-tables.test.ts (7 tests)
 ✓ tests/unit/aggregate-deletion-and-refusals.test.ts (15 tests)
 ✓ tests/ui/aggregate-deletion-and-refusals.test.ts (12 tests)

 Test Files  3 passed (3)
      Tests  34 passed (34)
```

### Raw Full Vitest Output (Summary; machine paths omitted)

```text
$ npm test

 Test Files  133 passed (133)
      Tests  3009 passed (3009)
```

### Raw Playwright Preview Output (Targeted Affected Specs)

```text
$ npx playwright test --config=playwright.preview.config.ts \
    tests/e2e/preview/aggregate-deletion-and-refusals.spec.ts \
    tests/e2e/preview/drive-view.spec.ts \
    tests/e2e/preview/library.spec.ts

Running 46 tests using 3 workers
  46 passed
```

### Pre-Commit Hook

```text
Test scope: npm:apps/filesquid/ui
```
