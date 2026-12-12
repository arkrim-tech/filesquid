# Task UI-F3.6 Walkthrough

## UI-S-013: UI tests run against production artifacts (`vite build` plus `vite preview`) with strict DOM assertions: custom elements defined, labels from the active label table, computed token values in light and dark, no console errors

Task UI-F3.6, "MVP gate preparation: the UI suites pass on Linux" ([plan row](../plan.md)), prepares the MVP gate, global [Task FS-3.9](../../../../../resources/implementation-plan.md#task-fs-3.9). The gate has no human tester in this run, so every UI verification command that runs on Linux has to pass on `main`. Requirements: [UI-S-013](../srs.md) (above), [UI-S-035](../srs.md) (production-build browsing performance), [UI-S-017](../srs.md) (the navigation tree in sections by kind), [UI-S-005](../srs.md) (label tables) and [API-S-021](../../../crates/api/resources/srs.md) (the navigation listing the fixtures stand in for).

Only test code changes. No product code, no requirement, no budget, no expected value and no strict-DOM excused line changes. No test is skipped, no retry is added and no assertion is removed.

## What ran and what did not

Every run on this page was made on 2026-12-12 in a Linux container (4 cores, Node 22.23.5), on a branch cut from `origin/main` at `b09b20f`, one Playwright run at a time under the shared lock (`flock -w 5400 /dev/shm/filesquid-ui-playwright.lock <command>`), with `--trace off` and `FILESQUID_E2E=1`.

| Command | Where | Before the fixes | After the fixes |
|---|---|---|---|
| `npm test` (Vitest) | `apps/filesquid/ui` | 2,976 passed, 1 skipped, 130 files | 2,980 passed, 1 skipped, 131 files |
| `npm run build` (`tsc --noEmit`, `vite build`) | `apps/filesquid/ui` | passed | passed |
| `npm run lint` (ESLint) and `npx prettier --check .` | `apps/filesquid/ui` | passed | passed |
| `npm test` (Vitest) | `apps/imagesquid` | 1 failed, 31 passed, 1 skipped | 34 passed, 1 skipped |
| Preview suite, `playwright.preview.config.ts` | `apps/filesquid/ui` | run 1: 13 failed, 282 passed | run 2: 295 passed; run 3: 1 failed, 294 passed; run 4: 295 passed |
| Performance suite, `playwright.performance.config.ts` | `apps/filesquid/ui` | not run before the fixes | 31 passed |
| `npm run test:e2e` | `apps/filesquid/ui` | **not run** | **not run** |

- The skipped Vitest test in each package is the existing `it.skipIf` of `tests/unit/test-scripts.test.ts`, which does not run as the root user. This task did not add it.
- **`npm run test:e2e` was not run, and neither was the server-backed suite** (`playwright.config.ts`). `tests/support/run-e2e.mjs` runs the server-backed suite first, and that suite's web server command is `npm run build && cd .. && cargo run -q -p filesquid-server`: it builds `filesquid-server` with Cargo. This machine builds no Rust in this task and holds no built `filesquid-server`, so the command was not started. Its other two suites are the preview and performance suites above, which were run by themselves. This is a gap for the gate report: the server-backed suite has to run on a machine that builds Rust.
- Preview runs 2 and 3 ran with the navigation fixture fixed (cause A below) and before the four flaky tests were fixed. Run 4 ran with every fix. Four runs are not proof that the suite never fails: Task UI-F2.23 keeps the sweep of every one-shot style read and its ten runs in a row.
- No coverage report: the ADRs approve no coverage tool for these packages, so none was run.

## 1. The pinned Chromium launches

`@playwright/test` and `playwright-core` are 1.64.1 in `package-lock.json`. That version pins Chromium build 1248 (`node_modules/playwright-core/browsers.json`). The machine's Playwright browser directory (`PLAYWRIGHT_BROWSERS_PATH`, written `<browsers>` below) holds build 1248 next to an older build 1243, so Playwright launched the pinned build with the suites' own configuration files. No `executablePath`, no wrapper configuration and no `playwright install` was used.

```text
$ node -e 'const b=require("./node_modules/playwright-core/browsers.json");for(const x of b.browsers)if(/chromium|ffmpeg/.test(x.name))console.log(x.name,x.revision,x.browserVersion||"")'
chromium 1248 156.0.8078.4
chromium-headless-shell 1248 156.0.8078.4
ffmpeg 1013
$ npx playwright --version
Version 1.64.1
$ ls <browsers>
chromium  chromium-1243  chromium-1248  chromium_headless_shell  chromium_headless_shell-1243  chromium_headless_shell-1248  ffmpeg-1011  ffmpeg-1013  headless_shell_as_downloaded  network-process-on-tmp.sh
$ <browsers>/chromium_headless_shell-1248/chrome-headless-shell-linux64/chrome-headless-shell --version
Google Chrome for Testing 156.0.8078.4
```

A throwaway script outside the repository launched Chromium through the installed Playwright with no option, opened a page and read it back:

```text
executablePath: <browsers>/chromium-1248/chrome-linux64/chrome
launched, browser version: 156.0.8078.4
page text: ok
```

## 2. `npm test`, `npm run build` and lint in `apps/filesquid/ui`

All three passed on `main` with no change. The runs below are the final ones, with the changes of this task (one more test file, four more tests).

`npm test`:

```text

 Test Files  131 passed (131)
      Tests  2980 passed | 1 skipped (2981)
   Start at  17:23:57
   Duration  50.28s (transform 5.32s, setup 3.11s, import 21.46s, tests 60.32s, environment 47.94s)

JUNIT report written to apps/filesquid/ui/tests/allure-results/vitest-junit.xml
exit 0
```

`npm run build`:

```text
computing gzip size...
dist/index.html                   0.47 kB │ gzip:   0.30 kB
dist/assets/index-B2R5Z47t.css    3.87 kB │ gzip:   0.96 kB
dist/assets/index-D3q64sti.js   631.70 kB │ gzip: 169.73 kB

✓ built in 147ms
[plugin builtin:vite-reporter]
(!) Some chunks are larger than 500 kB after minification. Consider:
- Using dynamic import() to code-split the application
- Use build.rolldownOptions.output.codeSplitting to improve chunking: https://rolldown.rs/reference/OutputOptions.codeSplitting
- Adjust chunk size limit for this warning via build.chunkSizeWarningLimit.
exit 0
```

`npm run lint` and `npx prettier --check .`:

```text
> @filesquid/ui@0.1.0 lint
> eslint .

exit 0
Checking formatting...
All matched files use Prettier code style!
exit 0
```

## 3. ImageSquid unit tests: `theme.test.ts`

`npm test` in `apps/imagesquid` failed in one test on `main`. The received text is cut here; it is the joined text of every required label.

```text
> @imagesquid/ui@0.1.0 pretest
> node tests/support/clean-results.mjs tests/allure-results

> @imagesquid/ui@0.1.0 test
> vitest run

 RUN  v4.1.12 apps/imagesquid

 ❯ tests/unit/theme.test.ts (6 tests | 1 failed) 10ms
     × uses repo, album, gallery and exhibit for the internal nouns 6ms

⎯⎯⎯⎯⎯⎯⎯ Failed Tests 1 ⎯⎯⎯⎯⎯⎯⎯

 FAIL  tests/unit/theme.test.ts > ImageSquid label table > uses repo, album, gallery and exhibit for the internal nouns
AssertionError: expected 'repo library libraries album albums g…' not to contain 'collection'

- Expected
+ Received

- collection
+ repo library libraries album albums gallery galleries exhibit exhibits photo photos folder folders missing credentials invalid credentials not permitted monitor settings privacy health processes no processes running storage throughput and queues activity history operation search download json line …[line cut]

 ❯ node_modules/allure-vitest/src/matchers.ts:510:70
 ❯ runWithNestedMatcherStepsSuppressed node_modules/allure-vitest/src/matchers.ts:395:19
 ❯ node_modules/allure-vitest/src/matchers.ts:510:6
 ❯ runMatcherStep node_modules/allure-vitest/src/matchers.ts:461:19
 ❯ Proxy.<anonymous> node_modules/allure-vitest/src/matchers.ts:509:11
 ❯ tests/unit/theme.test.ts:36:25
     34|       .toLowerCase();
     35|     for (const internal of ["repository", "virtual collection", "virtu…
     36|       expect(nouns).not.toContain(internal);
       |                         ^
     37|     }
     38|   });

⎯⎯⎯⎯⎯⎯⎯⎯⎯⎯⎯⎯⎯⎯⎯⎯⎯⎯⎯⎯⎯⎯⎯⎯[1/1]⎯

 Test Files  1 failed | 3 passed (4)
      Tests  1 failed | 31 passed | 1 skipped (33)
   Start at  16:57:21
   Duration  1.37s (transform 794ms, setup 99ms, import 946ms, tests 577ms, environment 912ms)

JUNIT report written to apps/imagesquid/tests/allure-results/vitest-junit.xml
exit 1
```

**Cause.** The test joins the raw text of every required label and refuses the internal nouns. Three labels hold the word `collection` only as the name of a placeholder: `searchFileMeta` ("{collection} · {time}"), `jobsUploadInto` ("Upload into {collection} › {folder}") and `jobsUploadIntoCollection` ("Upload into {collection}"). `@filesquid/ui` sets those names and `formatLabel` replaces each with a value before the label is shown, so an owner never reads them. A script over both label tables confirmed it: no label of ImageSquid's table shows an internal noun once its placeholders are taken out, except the `automaticGalleriesHeading` "Collections" that IS-S-004 requires and the test already allows.

**Fix (test only, `apps/imagesquid/tests/unit/theme.test.ts`).** The test now checks the wording an owner reads: each label with its placeholders (a name in braces, as `formatLabel` reads one) taken out. The refusal of the four internal nouns is unchanged and now names the offending keys. Two tests were added so the check cannot go soft: one shows that an internal noun in the wording is still refused and that braces `formatLabel` would not fill are still checked as wording; the other requires that ImageSquid's labels use only the placeholders the default table has for the same key, because any other placeholder would never be filled and its name would be shown. No placeholder was renamed and no label changed, as ImageSquid's plan row for this failure (Task IS-F0.2) asks.

```text
 ✓ tests/unit/theme.test.ts (8 tests) 22ms
 ✓ tests/unit/test-reporting.test.ts (12 tests) 14ms
 ✓ tests/unit/test-scripts.test.ts (10 tests | 1 skipped) 702ms
 ✓ tests/ui/distribution.test.ts (5 tests) 201ms

 Test Files  4 passed (4)
      Tests  34 passed | 1 skipped (35)
   Start at  16:58:40
   Duration  2.48s (transform 1.64s, setup 243ms, import 1.89s, tests 940ms, environment 1.74s)

JUNIT report written to apps/imagesquid/tests/allure-results/vitest-junit.xml
exit 0
```

`npx tsc --noEmit`, `npx eslint .` and Prettier (with `@filesquid/ui`'s Prettier) also passed in `apps/imagesquid`.

## 4. Preview suite

Command, in `apps/filesquid/ui`: `FILESQUID_E2E=1 flock -w 5400 /dev/shm/filesquid-ui-playwright.lock npx playwright test -c playwright.preview.config.ts --trace off`. In the blocks below the `[WebServer]` lines and the lines of passing tests are left out, and each failure keeps its title, its error and what was expected and received.

### Run 1, on `main` unchanged: 13 failed, 282 passed

```text
Running 295 tests using 2 workers

  ✘   11 [chromium] › tests/e2e/preview/drive-view.spec.ts:471:5 › light theme › move or copy (mockup 13): the dialog, the destination tree and the honest refusal (5.3s)
  ✘   27 [chromium] › tests/e2e/preview/drive-view.spec.ts:471:5 › dark theme › move or copy (mockup 13): the dialog, the destination tree and the honest refusal (5.4s)
  ✘  162 [chromium] › tests/e2e/preview/metadata-panel.spec.ts:89:5 › light theme › Description (28): tab, filter, count, rows, chips, actions and Add property (432ms)
  ✘  178 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:203:5 › light theme › the navigation tree as built (55, UI-S-017): eyebrows, 30 px rows, 16 px icons (5.1s)
  ✘  193 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:203:5 › dark theme › the navigation tree as built (55, UI-S-017): eyebrows, 30 px rows, 16 px icons (5.1s)
  ✘  205 [chromium] › tests/e2e/preview/navigation.spec.ts:65:1 › the live tree fills the shell's navigation slot, worded from the label table (5.1s)
  ✘  203 [chromium] › tests/e2e/preview/navigation-tree-window.spec.ts:135:1 › the tree holds only its window of a 10,000-node level, counted over the whole level (30.0s)
  ✘  207 [chromium] › tests/e2e/preview/navigation.spec.ts:124:1 › a destination opens with a breadcrumb filled from ancestors (30.0s)
  ✘  231 [chromium] › tests/e2e/preview/production-build.spec.ts:82:1 › sidebar, header and Settings words come from the active label table (UI-S-025, UI-S-033) (5.1s)
  ✘  233 [chromium] › tests/e2e/preview/navigation.spec.ts:157:1 › navigation.change reads only the named level again, without a reload (5.1s)
  ✘  251 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:471:1 › keyboard: arrows move across the three tabs and the activities toggle with Enter (336ms)
  ✘  238 [chromium] › tests/e2e/preview/navigation.spec.ts:180:1 › a 503 shows the unavailable state with Retry, never an empty tree (5.3s)
  ✘  254 [chromium] › tests/e2e/preview/navigation.spec.ts:197:1 › computed token values of the tree and breadcrumb are exact in light and dark (5.2s)


  1) [chromium] › tests/e2e/preview/drive-view.spec.ts:471:5 › light theme › move or copy (mockup 13): the dialog, the destination tree and the honest refusal
    Error: expect(locator).toHaveText(expected) failed
    Locator: locator('fs-navigation-view fs-drive-view').locator('[role=dialog]').locator('fs-destination-picker').getByRole('treeitem')
    Timeout: 5000ms
    - Expected  - 5
    + Received  + 1
    - Array [
    -   /Family/,
    -   /Photos/,
    -   /Hobbies/,
    - ]
    + Array []

  2) [chromium] › tests/e2e/preview/drive-view.spec.ts:471:5 › dark theme › move or copy (mockup 13): the dialog, the destination tree and the honest refusal
    Error: expect(locator).toHaveText(expected) failed
    Locator: locator('fs-navigation-view fs-drive-view').locator('[role=dialog]').locator('fs-destination-picker').getByRole('treeitem')
    Timeout: 5000ms
    - Expected  - 5
    + Received  + 1
    - Array [
    -   /Family/,
    -   /Photos/,
    -   /Hobbies/,
    - ]
    + Array []

  3) [chromium] › tests/e2e/preview/metadata-panel.spec.ts:89:5 › light theme › Description (28): tab, filter, count, rows, chips, actions and Add property
    Error: expect(received).toMatchObject(expected)
    - Expected  - 1
    + Received  + 1
      Object {
        "background": "rgb(255, 255, 255)",
    -   "borderColour": "rgb(142, 142, 142)",
    +   "borderColour": "rgb(143, 143, 143)",
        "borderWidth": "1px",
        "radius": "6px",
        "size": "13px",
      }

  4) [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:203:5 › light theme › the navigation tree as built (55, UI-S-017): eyebrows, 30 px rows, 16 px icons
    Error: expect(locator).toHaveText(expected) failed
    Locator: locator('fs-app-shell fs-nav-tree').locator('section h2').first()
    Expected: "Collections"
    Timeout: 5000ms
    Error: element(s) not found

  5) [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:203:5 › dark theme › the navigation tree as built (55, UI-S-017): eyebrows, 30 px rows, 16 px icons
    Error: expect(locator).toHaveText(expected) failed
    Locator: locator('fs-app-shell fs-nav-tree').locator('section h2').first()
    Expected: "Collections"
    Timeout: 5000ms
    Error: element(s) not found

  6) [chromium] › tests/e2e/preview/navigation-tree-window.spec.ts:135:1 › the tree holds only its window of a 10,000-node level, counted over the whole level
    Test timeout of 30000ms exceeded.
    Error: locator.innerText: Test timeout of 30000ms exceeded.

  7) [chromium] › tests/e2e/preview/navigation.spec.ts:65:1 › the live tree fills the shell's navigation slot, worded from the label table
    Error: expect(locator).toHaveText(expected) failed
    Locator: locator('fs-app-shell fs-nav-tree').locator('section h2')
    Timeout: 5000ms
    - Expected  - 5
    + Received  + 1
    - Array [
    -   "Collections",
    -   "Virtual collections",
    -   "Folders",
    - ]
    + Array []

  8) [chromium] › tests/e2e/preview/navigation.spec.ts:124:1 › a destination opens with a breadcrumb filled from ancestors
    Test timeout of 30000ms exceeded.
    Error: locator.click: Test timeout of 30000ms exceeded.

  9) [chromium] › tests/e2e/preview/navigation.spec.ts:157:1 › navigation.change reads only the named level again, without a reload
    Error: expect(locator).toBeVisible() failed
    Locator: locator('fs-app-shell fs-nav-tree').getByRole('treeitem', { name: 'inbox', exact: true })
    Expected: visible
    Timeout: 5000ms
    Error: element(s) not found

  10) [chromium] › tests/e2e/preview/navigation.spec.ts:180:1 › a 503 shows the unavailable state with Retry, never an empty tree
    Error: expect(locator).toBeVisible() failed
    Locator: locator('fs-app-shell fs-nav-tree').getByRole('treeitem', { name: 'Photos', exact: true })
    Expected: visible
    Timeout: 5000ms
    Error: element(s) not found

  11) [chromium] › tests/e2e/preview/navigation.spec.ts:197:1 › computed token values of the tree and breadcrumb are exact in light and dark
    Error: expect(locator).toHaveAttribute(expected) failed
    Locator: locator('fs-app-shell fs-nav-tree').getByRole('treeitem', { name: 'Photos', exact: true })
    Expected: "page"
    Timeout: 5000ms
    Error: element(s) not found

  12) [chromium] › tests/e2e/preview/production-build.spec.ts:82:1 › sidebar, header and Settings words come from the active label table (UI-S-025, UI-S-033)
    Error: expect(locator).toHaveText(expected) failed
    Locator: locator('fs-app-shell').locator('fs-nav-tree section h2')
    Timeout: 5000ms
    - Expected  - 5
    + Received  + 1
    - Array [
    -   "Collections",
    -   "Virtual collections",
    -   "Folders",
    - ]
    + Array []

  13) [chromium] › tests/e2e/preview/provenance-panel.spec.ts:471:1 › keyboard: arrows move across the three tabs and the activities toggle with Enter
    Error: expect(received).toEqual(expected) // deep equality
    - Expected  - 3
    + Received  + 3
      Object {
    -   "offset": "2px",
    -   "style": "solid",
    -   "width": "2px",
    +   "offset": "",
    +   "style": "",
    +   "width": "",
      }

  13 failed
    [chromium] › tests/e2e/preview/drive-view.spec.ts:471:5 › light theme › move or copy (mockup 13): the dialog, the destination tree and the honest refusal
    [chromium] › tests/e2e/preview/drive-view.spec.ts:471:5 › dark theme › move or copy (mockup 13): the dialog, the destination tree and the honest refusal
    [chromium] › tests/e2e/preview/metadata-panel.spec.ts:89:5 › light theme › Description (28): tab, filter, count, rows, chips, actions and Add property
    [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:203:5 › light theme › the navigation tree as built (55, UI-S-017): eyebrows, 30 px rows, 16 px icons
    [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:203:5 › dark theme › the navigation tree as built (55, UI-S-017): eyebrows, 30 px rows, 16 px icons
    [chromium] › tests/e2e/preview/navigation-tree-window.spec.ts:135:1 › the tree holds only its window of a 10,000-node level, counted over the whole level
    [chromium] › tests/e2e/preview/navigation.spec.ts:65:1 › the live tree fills the shell's navigation slot, worded from the label table
    [chromium] › tests/e2e/preview/navigation.spec.ts:124:1 › a destination opens with a breadcrumb filled from ancestors
    [chromium] › tests/e2e/preview/navigation.spec.ts:157:1 › navigation.change reads only the named level again, without a reload
    [chromium] › tests/e2e/preview/navigation.spec.ts:180:1 › a 503 shows the unavailable state with Retry, never an empty tree
    [chromium] › tests/e2e/preview/navigation.spec.ts:197:1 › computed token values of the tree and breadcrumb are exact in light and dark
    [chromium] › tests/e2e/preview/production-build.spec.ts:82:1 › sidebar, header and Settings words come from the active label table (UI-S-025, UI-S-033)
    [chromium] › tests/e2e/preview/provenance-panel.spec.ts:471:1 › keyboard: arrows move across the three tabs and the activities toggle with Enter
  282 passed (2.3m)
exit 1
```

### Cause A (10 tests, failing): a navigation fixture the API cannot produce

The shared fixture `FAMILY` of `tests/e2e/support/navigation-api.ts` held a folder, `inbox`, directly under a library. The API lists a folder only inside a collection and gives it that collection's ID ([API-S-021](../../../crates/api/resources/srs.md)). Since API-F2.21 (merged 2026-12-11) the UI's contract check `parseNavigationPage` refuses a folder whose `collection_id` is `null`, and its unit test says so ("a null collection ID on a folder"). The fake answered the library's level with that folder, the built page refused the whole answer ("FileSquid navigation answer does not satisfy the contract") and drew an empty tree. A throwaway spec that logged every response and console line, deleted afterwards, showed it. The five tests of `navigation.spec.ts` failed again when that file was rerun alone, and all ten passed in every later run. The ten tests are the two "move or copy" tests of `drive-view.spec.ts`, the two "navigation tree as built" tests of `mockup-fidelity.spec.ts`, five tests of `navigation.spec.ts` and one of `production-build.spec.ts`. The product was right; the fixture was stale.

**Fix (test only).**

- `tests/e2e/support/navigation-api.ts`: `FAMILY` no longer holds the folder under the library. Its collections, the two folders inside `Photos` and the virtual collection stay. `serveNavigation` now refuses, when a test sets it up, a fixture with a folder outside a collection (`checkNavigationFixture`), naming the folder and API-S-021, so such a fixture stops with the reason and not with an empty tree.
- `tests/e2e/preview/navigation.spec.ts`: the `navigation.change` test renamed the removed folder. It now renames the collection `Hobbies` on the same level and also asserts that the old name is gone. Its assertions on the calls (only the level `l1` is read again) and on the page not reloading are unchanged.
- `tests/unit/e2e-navigation-fixture.test.ts` (new, written first): the check names the folders outside a collection and only those; `serveNavigation`'s check refuses such a tree; every level of `FAMILY` passes the UI's own `parseNavigationPage`; `FAMILY` still holds what the specs use.

The new unit test before the fix (4 failed) and after it:

```text
⎯⎯⎯⎯⎯⎯⎯ Failed Tests 4 ⎯⎯⎯⎯⎯⎯⎯
 FAIL  tests/unit/e2e-navigation-fixture.test.ts > the navigation fixture of the Playwright suites (API-S-021) > names the folders that are in no collection, and only those
TypeError: foldersOutsideCollections is not a function
 FAIL  tests/unit/e2e-navigation-fixture.test.ts > the navigation fixture of the Playwright suites (API-S-021) > refuses a tree with a folder outside a collection, naming the folder and the rule
AssertionError: expected [Function] to throw error matching /f9.*API-S-021/ but got '(0 , __vite_ssr_import_3__.checkNavig…'
 FAIL  tests/unit/e2e-navigation-fixture.test.ts > the navigation fixture of the Playwright suites (API-S-021) > serves by default a tree whose every level passes the UI's contract check
AssertionError: the level of l1: expected undefined to be defined
 FAIL  tests/unit/e2e-navigation-fixture.test.ts > the navigation fixture of the Playwright suites (API-S-021) > still holds a collection with folders, a second collection and a virtual collection
AssertionError: expected [ 'collection', 'collection', …(2) ] to deeply equal [ 'collection', 'collection', …(1) ]
 Test Files  1 failed (1)
      Tests  4 failed (4)
```

```text
 ✓ tests/unit/e2e-navigation-fixture.test.ts (4 tests) 6ms
 Test Files  1 passed (1)
      Tests  4 passed (4)
```

### Runs 2 and 3, with cause A fixed: 295 passed, then 1 failed and 294 passed

```text
Running 295 tests using 2 workers

  295 passed (2.1m)
exit 0
```

```text
Running 295 tests using 2 workers

  ✘  159 [chromium] › tests/e2e/preview/logs-view.spec.ts:593:3 › behaviour › every filter narrows the list: range, library, operation, outcome and level (861ms)

  1) [chromium] › tests/e2e/preview/logs-view.spec.ts:593:3 › behaviour › every filter narrows the list: range, library, operation, outcome and level

    Error: expect(received).toBe(expected) // Object.is equality

    Expected: "metadata.set"
    Received: undefined

      610 |     await choose(page, "library", label(labels, "logsMenuAllLibraries"));
      611 |     await choose(page, "operation", "metadata.set");
    > 612 |     expect(pages(api).at(-1)?.operation).toBe("metadata.set");
          |                                          ^
      613 |     await expect(page.locator("fs-logs tbody tr[data-key]")).toHaveCount(1);
      614 |     await choose(page, "operation", label(labels, "logsMenuAllOperations"));
      615 |     await choose(page, "outcome", label(labels, "logsOutcomeFailed"));
        at apps/filesquid/ui/tests/e2e/preview/logs-view.spec.ts:612:42

    Error Context: tests/test-results/logs-view-behaviour-every--40cdb-operation-outcome-and-level-chromium/error-context.md

  1 failed
    [chromium] › tests/e2e/preview/logs-view.spec.ts:593:3 › behaviour › every filter narrows the list: range, library, operation, outcome and level
  294 passed (1.8m)
exit 1
```

### Flaky tests (4): each failed in one run of three and passed in the others

| Test | Failed in | What it read | Cause | Fix |
|---|---|---|---|---|
| `metadata-panel.spec.ts`, light theme, "Description (28): …" | run 1 | the filter's border colour, `rgb(143, 143, 143)` for `rgb(142, 142, 142)` | A colour read once while it was still inside the 150 ms start-up transition (`--fs-motion-duration`): the kind of read Task UI-F2.23 describes. | Every style read of this test before its first interaction is polled (`expect.poll`), the fix the owner named for that row. Expected values unchanged. |
| `provenance-panel.spec.ts`, "keyboard: arrows move across the three tabs …" | run 1 | the focus ring of a toggle, all three values empty | The record of `v3` arrives after the toggle is collapsed and the panel draws its list again, then puts focus back on the same activity's toggle. The test read the ring once from the element the list had just replaced; a detached element has no computed style. | The ring is polled on the toggle that is in the list, and focus and `aria-expanded` are asserted again after it. Expected ring unchanged. |
| `navigation-tree-window.spec.ts`, "the tree holds only its window of a 10,000-node level …" | run 1 | item 29 of the drawn window, which no longer existed (30 s timeout) | The test counted the drawn items and then read each place with its own call. The window was drawn again between the count and a read, and then held fewer items. | One read of every drawn item (`evaluateAll`), so all come from the same window; each item's level, set size and position are then asserted as before, and the window bound is asserted on that read too. |
| `logs-view.spec.ts`, "every filter narrows the list …" | run 3 | the last journal query, with no `operation` | The test read the fake's list of queries right after the click returned, before the page's request for the new filter had reached the fake. | Each of the test's six query reads is polled. Expected values and the row counts after them unchanged. |

Run 1 holds the first three; they are in its block above. None of the four was reproduced on demand: each cause is read from the failure output and from the code the test exercises, and the fix removes the one-shot read that the failure shows.

The four fixed tests, five times each, with the seven tests of `navigation.spec.ts` (`--repeat-each=5`; the window test was run in a second command):

```text
Running 55 tests using 2 workers

  55 passed (32.0s)
exit 0
Running 5 tests using 2 workers

  5 passed (15.0s)
exit 0
```

### Run 4, with every fix: 295 passed

```text
Running 295 tests using 2 workers

  295 passed (1.7m)
exit 0
```

## 5. Performance suite: 31 passed

Command, in `apps/filesquid/ui`: `FILESQUID_E2E=1 flock -w 5400 /dev/shm/filesquid-ui-playwright.lock npx playwright test -c playwright.performance.config.ts --trace off`. It passed with no change to the suite. Nothing else ran on the machine during it. The numbers are this container's, with the host faked in process; they are not a claim about the packaged macOS app (Task DE-F3.2). `[WebServer]` lines are left out.

```text
Running 31 tests using 1 worker

  ✓   1 [chromium] › tests/performance/00-control.perf.spec.ts:27:1 › the browser build is recorded with the machine (5ms)
  ✓   2 [chromium] › tests/performance/00-control.perf.spec.ts:35:1 › control: an idle page keeps 60 Hz, so the machine can judge the app (10.9s)
  ✓   3 [chromium] › tests/performance/00-control.perf.spec.ts:59:1 › control: the route round trip under every request of the harness (1.1s)
  ✓   4 [chromium] › tests/performance/10-cold-start.perf.spec.ts:29:3 › first useful folder view, small catalog, cold (NFR-002 <= 3 s) (3.7s)
  ✓   5 [chromium] › tests/performance/10-cold-start.perf.spec.ts:29:3 › first useful folder view, medium catalog, cold (NFR-002 <= 3 s) (3.4s)
  ✓   6 [chromium] › tests/performance/10-cold-start.perf.spec.ts:29:3 › first useful folder view, large catalog, cold (NFR-002 <= 3 s) (3.7s)
  ✓   7 [chromium] › tests/performance/10-cold-start.perf.spec.ts:91:1 › a traced cold load of the Large catalog is recorded as evidence (397ms)
  ✓   8 [chromium] › tests/performance/20-browse.perf.spec.ts:73:3 › warm browse, Large catalog › selecting a row and moving with the keyboard (28.3s)
  ✓   9 [chromium] › tests/performance/20-browse.perf.spec.ts:88:3 › warm browse, Large catalog › sorting and switching the layout (31.2s)
  ✓  10 [chromium] › tests/performance/20-browse.perf.spec.ts:107:3 › warm browse, Large catalog › opening folders and going back (cache miss every time) (39.3s)
  ✓  11 [chromium] › tests/performance/20-browse.perf.spec.ts:129:3 › warm browse, Large catalog › narrowing with the sidebar filter (18.2s)
  ✓  12 [chromium] › tests/performance/30-scroll.perf.spec.ts:31:3 › list: frames while scrolling stay inside the 60 Hz limits (35.4s)
  ✓  13 [chromium] › tests/performance/30-scroll.perf.spec.ts:31:3 › grid: frames while scrolling stay inside the 60 Hz limits (35.5s)
  ✓  14 [chromium] › tests/performance/40-resources.perf.spec.ts:84:3 › medium: the DOM holds a bounded window with every page loaded (3.8s)
  ✓  15 [chromium] › tests/performance/40-resources.perf.spec.ts:84:3 › large: the DOM holds a bounded window with every page loaded (3.8s)
  ✓  16 [chromium] › tests/performance/40-resources.perf.spec.ts:152:1 › large: the navigation tree holds a bounded window of its 10,000 nodes (880ms)
  ✓  17 [chromium] › tests/performance/40-resources.perf.spec.ts:212:1 › heap growth after warm-up stays within 10% over 600 mixed interactions (1.4m)
  ✓  18 [chromium] › tests/performance/50-preview.perf.spec.ts:149:1 › a prepared display-size image paints at p95 <= 100 ms, over every image of the folder (24.5s)
  ✓  19 [chromium] › tests/performance/50-preview.perf.spec.ts:177:1 › a 12-megapixel original: first useful equals final, within 2 s warm (22.4s)
  ✓  20 [chromium] › tests/performance/50-preview.perf.spec.ts:205:1 › text reads one ranged request of at most 64 KiB, painted at p95 <= 100 ms (21.4s)
  ✓  21 [chromium] › tests/performance/50-preview.perf.spec.ts:255:3 › cold: the first small preview after load, in a new context (20) (7.0s)
  ✓  22 [chromium] › tests/performance/50-preview.perf.spec.ts:255:3 › cold: the first large preview after load, in a new context (20) (6.4s)
  ✓  23 [chromium] › tests/performance/50-preview.perf.spec.ts:320:1 › content that cannot be read shows the error state within 2 s, never a spinner (3.5s)
  ✓  24 [chromium] › tests/performance/60-search.perf.spec.ts:26:1 › search: query feedback, live files and completed results over 120 measured queries (1.3m)
  ✓  25 [chromium] › tests/performance/70-load.perf.spec.ts:49:1 › background work: select and open-folder keep their budgets while events stream in (14.5s)
  ✓  26 [chromium] › tests/performance/70-load.perf.spec.ts:90:1 › background work: opening folders under the same stream (43.1s)
  ✓  27 [chromium] › tests/performance/70-load.perf.spec.ts:128:1 › resource pressure: select, sort and open-folder at 4x CPU slowdown are reported (1.2m)
  ✓  28 [chromium] › tests/performance/80-composition.perf.spec.ts:43:5 › light theme › the shell and the list of mockup 05 hold with the Large catalog loaded (617ms)
  ✓  29 [chromium] › tests/performance/80-composition.perf.spec.ts:118:5 › light theme › the preview with its file panel (mockups 22 and 35) as built, over generated images (315ms)
  ✓  30 [chromium] › tests/performance/80-composition.perf.spec.ts:43:5 › dark theme › the shell and the list of mockup 05 hold with the Large catalog loaded (472ms)
  ✓  31 [chromium] › tests/performance/80-composition.perf.spec.ts:118:5 › dark theme › the preview with its file panel (mockups 22 and 35) as built, over generated images (294ms)

Performance summary (milliseconds; frame rows are frame intervals)

```json
{
  "recorded": "2026-12-12T17:13:17.433Z",
  "host": "linux 6.18.44-fc-v1607",
  "cpu": "Intel(R) Xeon(R) Processor",
  "cores": 4,
  "memoryGiB": 15.7,
  "freeMemoryGiB": 14.3,
  "loadBefore": [
    6.33,
    5.38,
    3.29
  ],
  "node": "v22.23.5",
  "note": "Headless Chromium in a container, loopback, fake host with no modelled latency; not the packaged macOS app.",
  "browser": "Chromium 156.0.8078.4 (headless, Playwright)",
  "loadAfter": [
    4.12,
    3.92,
    3.49
  ]
}
```

| measurement | n | warm-up | p50 | p90 | p95 | p99 | max | value | budget | verdict |
|---|---|---|---|---|---|---|---|---|---|---|
| background-open-folder-feedback-large | 120 | 20 | 41.9 | 49.1 | 57.4 | 64.7 | 68.4 |  | NFR-002 p95 <= 100 ms; p99 <= 200 ms (same gates as idle) | pass |
| background-open-folder-result-large | 120 | 20 | 56.2 | 82.2 | 94 | 101.8 | 108.1 |  | NFR-002 p95 <= 100 ms; p99 <= 200 ms (same gates as idle) | pass |
| background-select-feedback-large | 120 | 20 | 21.9 | 23.5 | 30.4 | 31.9 | 32.3 |  | NFR-002 p95 <= 100 ms; p99 <= 200 ms (same gates as idle) | pass |
| cold-first-useful-large | 20 | 0 | 124.9 | 161.1 | 162.5 | 164.8 | 164.8 |  | NFR-002 first useful local viewport <= 3 s | pass |
| cold-first-useful-medium | 20 | 0 | 117.9 | 144.6 | 168.3 | 181.3 | 181.3 |  | NFR-002 first useful local viewport <= 3 s | pass |
| cold-first-useful-small | 20 | 0 | 122.4 | 170.5 | 177.5 | 194.2 | 194.2 |  | NFR-002 first useful local viewport <= 3 s | pass |
| content-height-large | 1 | 0 |  |  |  |  |  | 484000 | UI-S-026: rows are 44 px tall; 11,000 rows (the footer counts them all) | pass |
| content-height-medium | 1 | 0 |  |  |  |  |  | 484000 | UI-S-026: rows are 44 px tall; 11,000 rows (the footer counts them all) | pass |
| control-idle-frames | 596 | 5 | 16.7 |  | 16.7 | 16.8 | 16.8 |  | 60 Hz, frame budget 16.7 ms (NFR-002); missed > 25.05 ms; at most 1% missed; at least 550 frames | pass |
| control-route-round-trip | 200 | 20 | 2.2 | 5.8 | 6.5 | 9.4 | 9.8 |  | reported; the floor under every request in this harness | reported |
| dom-rows-large | 1 | 0 |  |  |  |  |  | 20 | NFR-003 bounded queues and caches: window rows + 2 x overscan of 5 | pass |
| dom-rows-medium | 1 | 0 |  |  |  |  |  | 25 | NFR-003 bounded queues and caches: window rows + 2 x overscan of 5 | pass |
| dom-tree-items-large | 1 | 0 |  |  |  |  |  | 28 | UI-S-035: tree items in the window + 2 x overscan of 5 | pass |
| heap-growth-mixed | 1 | 0 |  |  |  |  |  | 0.043 | NFR-003 post-warm-up non-cache memory growth <= 10% (the 72-hour soak is not run here) | pass |
| pressure-back-result-large | 100 | 20 | 75.9 | 110.9 | 118.1 | 143.2 | 146.4 |  | reported at 4x CPU slowdown; budgets are for the reference machine | reported |
| pressure-open-folder-feedback-large | 100 | 20 | 59.7 | 77.6 | 81.9 | 83.2 | 86.3 |  | reported at 4x CPU slowdown; budgets are for the reference machine | reported |
| pressure-open-folder-result-large | 100 | 20 | 80.8 | 118.1 | 133.1 | 141.6 | 149.4 |  | reported at 4x CPU slowdown; budgets are for the reference machine | reported |
| pressure-select-feedback-large | 100 | 20 | 20.3 | 30.1 | 31.4 | 32.4 | 33 |  | reported at 4x CPU slowdown; budgets are for the reference machine | reported |
| pressure-sort-feedback-large | 100 | 20 | 20.6 | 25.5 | 28.5 | 31.1 | 32.1 |  | reported at 4x CPU slowdown; budgets are for the reference machine | reported |
| pressure-sort-result-large | 100 | 20 | 53.8 | 60.9 | 66.5 | 70.7 | 70.9 |  | reported at 4x CPU slowdown; budgets are for the reference machine | reported |
| preview-cold-large | 20 | 0 | 62.2 | 64.2 | 79.7 | 80.7 | 80.7 |  | UI-S-035 12-megapixel original cold <= 3,000 ms | pass |
| preview-cold-small | 20 | 0 | 63.7 | 80.2 | 80.3 | 80.6 | 80.6 |  | reported: cold behaviour is reported apart from the warm p95 (NFR-002) | reported |
| preview-failure-visible | 20 | 0 | 47.9 | 48.2 | 61.2 | 64.2 | 64.2 |  | UI-S-035 failure visible <= 2,000 ms (never a spinner) | pass |
| preview-large-ack | 120 | 20 | 31.1 | 31.4 | 31.5 | 31.7 | 31.7 |  | NFR-002 acknowledgment p95 <= 100 ms | pass |
| preview-large-image | 120 | 20 | 47.8 | 52.1 | 64.3 | 64.9 | 65 |  | UI-S-035 12-megapixel original warm p95 <= 2,000 ms | pass |
| preview-small-ack | 120 | 20 | 31.1 | 31.4 | 31.5 | 31.8 | 32.2 |  | NFR-002 acknowledgment p95 <= 100 ms | pass |
| preview-small-image | 120 | 20 | 47.9 | 64.6 | 64.8 | 64.9 | 70.5 |  | NFR-002 prepared viewer image paints p95 <= 100 ms | pass |
| preview-text-ack | 120 | 20 | 31.1 | 31.4 | 31.5 | 31.7 | 31.7 |  | NFR-002 acknowledgment p95 <= 100 ms | pass |
| preview-text-image | 120 | 20 | 47.8 | 48.1 | 48.1 | 48.4 | 64.8 |  | NFR-002 prepared view paints p95 <= 100 ms | pass |
| scroll-dom-rows-grid | 1 | 0 |  |  |  |  |  | 70 | NFR-003 bounded window: visible + 2 x overscan of 5 | pass |
| scroll-dom-rows-list | 1 | 0 |  |  |  |  |  | 26 | NFR-003 bounded window: visible + 2 x overscan of 5 | pass |
| scroll-frames-grid | 1904 | 5 | 16.7 |  | 16.7 | 16.8 | 16.8 |  | 60 Hz, frame budget 16.7 ms (NFR-002); missed > 25.05 ms; at most 5% missed; p99 <= 50 ms; stalls > 100 ms <= 0.1%; at least 1500 frames | pass |
| scroll-frames-list | 1904 | 5 | 16.7 |  | 16.7 | 16.8 | 16.8 |  | 60 Hz, frame budget 16.7 ms (NFR-002); missed > 25.05 ms; at most 5% missed; p99 <= 50 ms; stalls > 100 ms <= 0.1%; at least 1500 frames | pass |
| scroller-height-large | 1 | 0 |  |  |  |  |  | 654 | UI-S-025: the list scrolls inside the content area (window 900 px) | pass |
| scroller-height-medium | 1 | 0 |  |  |  |  |  | 654 | UI-S-025: the list scrolls inside the content area (window 900 px) | pass |
| search-completed-results | 120 | 20 | 47.4 | 63.2 | 63.7 | 64.3 | 64.4 |  | NFR-002 indexed metadata search p95 <= 2 s | pass |
| search-live-files | 120 | 20 | 289.6 | 290.4 | 290.7 | 290.9 | 290.9 |  | NFR-002 indexed metadata search p95 <= 2 s | pass |
| search-query-feedback | 120 | 20 | 23 | 23.7 | 24 | 24.3 | 24.4 |  | NFR-002 acknowledgment p95 <= 100 ms; p99 <= 200 ms | pass |
| tree-scroller-height-large | 1 | 0 |  |  |  |  |  | 505 | UI-S-035, UI-S-025: the tree scrolls inside the sidebar (window 900 px) | pass |
| warm-back-feedback-large | 120 | 20 | 38.4 | 40 | 46.8 | 49.3 | 53.7 |  | NFR-002 warm interaction-to-visible-feedback p95 <= 100 ms; p99 <= 200 ms | pass |
| warm-back-result-large | 120 | 20 | 39.7 | 54.8 | 55.4 | 65.8 | 84 |  | FS-3.4 warm browse p95 <= 100 ms; p99 <= 200 ms | pass |
| warm-filter-feedback-large | 120 | 20 | 41 | 47.6 | 47.8 | 49.3 | 49.4 |  | NFR-002 warm interaction-to-visible-feedback p95 <= 100 ms; p99 <= 200 ms | pass |
| warm-filter-result-large | 120 | 20 | 41 | 47.6 | 47.8 | 49.3 | 49.4 |  | FS-3.4 warm browse p95 <= 100 ms; p99 <= 200 ms | pass |
| warm-keyboard-feedback-large | 120 | 20 | 23.9 | 24.4 | 24.5 | 24.6 | 24.6 |  | NFR-002 warm interaction-to-visible-feedback p95 <= 100 ms; p99 <= 200 ms | pass |
| warm-layout-feedback-large | 120 | 20 | 21.8 | 22.9 | 29.4 | 32.7 | 53.9 |  | NFR-002 warm interaction-to-visible-feedback p95 <= 100 ms; p99 <= 200 ms | pass |
| warm-layout-result-large | 120 | 20 | 21.8 | 22.9 | 29.4 | 32.7 | 53.9 |  | FS-3.4 warm browse p95 <= 100 ms; p99 <= 200 ms | pass |
| warm-open-folder-feedback-large | 120 | 20 | 43.1 | 47.6 | 48.4 | 49 | 49 |  | NFR-002 warm interaction-to-visible-feedback p95 <= 100 ms; p99 <= 200 ms | pass |
| warm-open-folder-result-large | 120 | 20 | 53 | 61.1 | 62.5 | 73.2 | 75.5 |  | FS-3.4 warm browse p95 <= 100 ms; p99 <= 200 ms | pass |
| warm-select-feedback-large | 120 | 20 | 22.1 | 23.1 | 23.6 | 32.3 | 33.1 |  | NFR-002 warm interaction-to-visible-feedback p95 <= 100 ms; p99 <= 200 ms | pass |
| warm-sort-feedback-large | 120 | 20 | 21.7 | 29.1 | 30.9 | 32.5 | 32.6 |  | NFR-002 warm interaction-to-visible-feedback p95 <= 100 ms; p99 <= 200 ms | pass |
| warm-sort-result-large | 120 | 20 | 38.5 | 47.1 | 49.2 | 51.8 | 55.9 |  | FS-3.4 warm browse p95 <= 100 ms; p99 <= 200 ms | pass |

  31 passed (10.2m)
exit 0
```

## 6. Found and not changed

- `tests/ui/nav-tree.test.ts`, `tests/ui/nav-tree-live.test.ts`, `tests/ui/drive-shell.test.ts` and the server-backed `tests/e2e/navigation.spec.ts` also hold a folder directly under a library. They hand their fixture to the element without the contract check, so they pass (the server-backed spec was not run here). They still show a state the API cannot produce. This task left them: the change would be larger than a gate preparation, and the server-backed spec cannot be run on this machine.
- With one library, the tree's Folders section lists the library's own folders. The API lists no folder at that level, so against a real host that section shows its empty note. That is a question about [UI-S-017](../srs.md) for the owner, not a test fault, and nothing was changed for it.

## TDD

The failing runs came first: the ImageSquid test and preview run 1 on `main`, and the new unit test of the fixture, which failed before `navigation-api.ts` changed. TDD-ENFORCE: Not applicable to the four flaky tests - only their reads change, and the failing runs above are the proof.

## Mocked Environment Variables

None. The preview and performance suites fake the host in the test process, as they did before. No credential, key or setting was invented.

## Hook

The summary line of `bash scripts/pre-commit.sh` (`Test scope: …`) for the head commit is in the pull request description.
