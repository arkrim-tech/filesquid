# Task UI-F3.6 Walkthrough

## UI-S-013: UI tests run against production artifacts (`vite build` plus `vite preview`) with strict DOM assertions: custom elements defined, labels from the active label table, computed token values in light and dark, no console errors

Task UI-F3.6, "MVP gate preparation: the UI suites pass on Linux" ([plan row](../plan.md)), prepares the MVP gate, global [Task FS-3.9](../../../../../resources/implementation-plan.md#task-fs-3.9). The gate has no human tester in this run, so every UI verification command that runs on Linux has to pass on `main`. Requirements: [UI-S-013](../srs.md) (above), [UI-S-035](../srs.md) (production-build browsing performance), [UI-S-017](../srs.md) (the navigation tree in sections by kind), [UI-S-005](../srs.md) (label tables) and [API-S-021](../../../crates/api/resources/srs.md) (the navigation listing the fixtures stand in for).

Covered by the preview suite (`playwright.preview.config.ts`, the 295 tests under `tests/e2e/preview/`, section 4) and by `tests/unit/e2e-navigation-fixture.test.ts`, which keeps the suite's navigation fixture inside the contract. Feature: [`production_test_suite_UI-S-013.feature`](../../tests/features/production_test_suite_UI-S-013.feature).

Only test code changes. No product code, no requirement, no budget, no expected value and no strict-DOM excused line changes. No test is skipped, no retry is added and no assertion is removed.

## What ran and what did not

Every run on this page was made on 2026-12-12 in a Linux container (4 cores, Node 22.23.5), on a branch cut from `origin/main` at `b09b20f`, one Playwright run at a time under the shared lock (`flock -w 5400 /dev/shm/filesquid-ui-playwright.lock <command>`), with `--trace off` and `FILESQUID_E2E=1`.

| Command | Where | Before the fixes | After the fixes |
|---|---|---|---|
| `npm test` (Vitest) | `apps/filesquid/ui` | 2,976 passed, 1 skipped, 130 files | 2,981 passed, 1 skipped, 131 files |
| `npm run build` (`tsc --noEmit`, `vite build`) | `apps/filesquid/ui` | passed | passed |
| `npm run lint` (ESLint) and `npx prettier --check .` | `apps/filesquid/ui` | passed | passed |
| `npm test` (Vitest) | `apps/imagesquid` | 1 failed, 31 passed, 1 skipped | 34 passed, 1 skipped |
| Preview suite, `playwright.preview.config.ts` | `apps/filesquid/ui` | run 1: 13 failed, 282 passed | run 2: 295 passed; run 3: 1 failed, 294 passed; run 4: 295 passed; run 5: 1 failed, 294 passed; run 6: 295 passed; run 7: 295 passed |
| Performance suite, `playwright.performance.config.ts` | `apps/filesquid/ui` | not run before the fixes | 31 passed |
| `npm run test:e2e` | `apps/filesquid/ui` | **not run** | **not run** |

- The skipped Vitest test in each package is the existing `it.skipIf` of `tests/unit/test-scripts.test.ts`, which does not run as the root user. This task did not add it.
- **`npm run test:e2e` was not run, and neither was the server-backed suite** (`playwright.config.ts`). `tests/support/run-e2e.mjs` runs the server-backed suite first, and that suite's web server command is `npm run build && cd .. && cargo run -q -p filesquid-server`: it builds `filesquid-server` with Cargo. This machine builds no Rust in this task and holds no built `filesquid-server`, so the command was not started. Its other two suites are the preview and performance suites above, which were run by themselves. This is a gap for the gate report: the server-backed suite has to run on a machine that builds Rust.
- Preview runs 2 and 3 ran with the navigation fixture fixed (cause A below) and before the four flaky tests were fixed. Run 4 ran with those fixes. Run 5, made after the first review round, failed in a fifth test of the same kind; run 6 ran with that fixed too. Run 7, made after the second review round narrowed the polls, is the last run. **The preview suite is not proven stable**: it passed in four of the six runs made after cause A was fixed, each failing run led to a fix, and only run 7 ran the tests as they are in this change. Task UI-F2.23 keeps the sweep of every one-shot style read and its ten runs in a row.
- **No coverage report.** No coverage tool is approved by an ADR for these packages ([ADR 017](../../../../../resources/architecture/017-test-runners-and-reporting.md) names the runners and the reporters, and no coverage tool), so none was run and no coverage figure is claimed.
- **Raw output.** The blocks below are the captured output of the runs, with two kinds of line left out and nothing reworded: the `[WebServer]` lines of the preview server (the proxy's `ECONNREFUSED` notes for requests the fakes do not answer; 28,439 lines in run 1 and 23,402 in run 4), and, for the preview runs other than the last, the lines of passing tests. The last preview run (run 7) and the performance run keep every test line.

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

All three passed on `main` with no change. The runs below are the final ones, with the changes of this task (one more test file, five more tests).

`npm test`:

```text

 Test Files  131 passed (131)
      Tests  2981 passed | 1 skipped (2982)
   Start at  17:40:18
   Duration  35.81s (transform 3.79s, setup 2.58s, import 15.18s, tests 39.96s, environment 36.85s)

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

- `tests/e2e/support/navigation-api.ts`: `FAMILY` no longer holds the folder under the library. Its collections, the two folders inside `Photos` and the virtual collection stay. The fake now holds its tree in a `CheckedNavigationSource`, which refuses a tree with a folder outside a collection (`checkNavigationFixture`), naming the folder and API-S-021, both when a test sets the fake up and when a test replaces the served tree (`api.source.replace`). Such a fixture stops with the reason and not with an empty tree. The check on `replace` was added after the first review round, test first.
- `tests/e2e/preview/navigation.spec.ts`: the `navigation.change` test renamed the removed folder. It now renames the collection `Hobbies` on the same level and also asserts that the old name is gone. Its assertions on the calls (only the level `l1` is read again) and on the page not reloading are unchanged.
- `tests/unit/e2e-navigation-fixture.test.ts` (new, written first): the check names the folders outside a collection and only those; `serveNavigation`'s check refuses such a tree; a replaced tree is refused the same way, changes nothing and announces nothing; every level of `FAMILY` passes the UI's own `parseNavigationPage`; `FAMILY` still holds what the specs use.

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

The test of the check on `replace`, before `CheckedNavigationSource` existed and after:

```text
     ✓ names the folders that are in no collection, and only those 2ms
     ✓ refuses a tree with a folder outside a collection, naming the folder and the rule 1ms
     ✓ serves by default a tree whose every level passes the UI's contract check 1ms
     ✓ still holds a collection with folders, a second collection and a virtual collection 0ms
⎯⎯⎯⎯⎯⎯⎯ Failed Tests 1 ⎯⎯⎯⎯⎯⎯⎯
 FAIL  tests/unit/e2e-navigation-fixture.test.ts > the navigation fixture of the Playwright suites (API-S-021) > refuses the same tree when a test replaces the served one, and keeps the old tree
TypeError: CheckedNavigationSource is not a constructor
      Tests  1 failed | 4 passed (5)
```

```text
 ✓ tests/unit/e2e-navigation-fixture.test.ts (5 tests) 10ms
      Tests  5 passed (5)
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

### Flaky tests (4 in runs 1 to 3): each failed in one run and passed in the others

| Test | Failed in | What it read | Cause | Fix |
|---|---|---|---|---|
| `metadata-panel.spec.ts`, light theme, "Description (28): …" | run 1 | the filter's border colour, `rgb(143, 143, 143)` for `rgb(142, 142, 142)` | A colour read once while it was still inside the 150 ms start-up transition (`--fs-motion-duration`): the kind of read Task UI-F2.23 describes. | The reads of this test on an element that declares a transition of the property read are polled with a stated timeout of 5 s (`expect.poll`), the fix the owner named for that row: the selected tab's edge, the other tab's colour and the filter's border colour. Expected values unchanged. |
| `provenance-panel.spec.ts`, "keyboard: arrows move across the three tabs …" | run 1 | the focus ring of a toggle, all three values empty | The record of `v3` arrives after the toggle is collapsed and the panel draws its list again, then puts focus back on the same activity's toggle. The test read the ring once from the element the list had just replaced; a detached element has no computed style. | The ring is polled, with a stated timeout of 5 s, on the toggle that is in the list, and focus and `aria-expanded` are asserted again after it. Expected ring unchanged. |
| `navigation-tree-window.spec.ts`, "the tree holds only its window of a 10,000-node level …" | run 1 | item 29 of the drawn window, which no longer existed (30 s timeout) | The test counted the drawn items and then read each place with its own call. The window was drawn again between the count and a read, and then held fewer items. | One read of every drawn item (`evaluateAll`), so all come from the same window; each item's level, set size and position are then asserted as before, and the window bound is asserted on that read too. |
| `logs-view.spec.ts`, "every filter narrows the list …" | run 3 | the last journal query, with no `operation` | The test read the fake's list of queries right after the click returned, before the page's request for the new filter had reached the fake. | Each of the test's six query reads is polled, with a stated timeout of 5 s. Expected values and the row counts after them unchanged. |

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

### Run 5, after the first review round: 1 failed, 294 passed

A fifth test of the same kind as the first row of the table failed: `file-panel.spec.ts`, dark theme, "File info (35): …", read the filter's border colour once as `rgb(116, 116, 116)` for `rgb(117, 117, 117)`.

```text
Running 295 tests using 2 workers

  ✘   64 [chromium] › tests/e2e/preview/file-panel.spec.ts:102:5 › dark theme › File info (35): header, tab, filter, count, rows and footer (423ms)

  1) [chromium] › tests/e2e/preview/file-panel.spec.ts:102:5 › dark theme › File info (35): header, tab, filter, count, rows and footer

    Error: expect(received).toMatchObject(expected)

    - Expected  - 1
    + Received  + 1

      Object {
        "background": "rgb(28, 28, 28)",
    -   "borderColour": "rgb(117, 117, 117)",
    +   "borderColour": "rgb(116, 116, 116)",
        "borderWidth": "1px",
        "radius": "6px",
        "size": "13px",
      }

      143 |       });
      144 |       expect(await endEdge(tab)).toEqual({ width: "2px", colour: rgbOf(c.primary) });
    > 145 |       expect(await look(details.locator("input.filter"))).toMatchObject({
          |                                                           ^
      146 |         size: "13px",
      147 |         borderWidth: await renderedBorder(page, "1.5px"),
      148 |         borderColour: rgbOf(c.control),
        at apps/filesquid/ui/tests/e2e/preview/file-panel.spec.ts:145:59

    Error Context: tests/test-results/file-panel-dark-theme-File-6a3c9-ilter-count-rows-and-footer-chromium/error-context.md

  1 failed
    [chromium] › tests/e2e/preview/file-panel.spec.ts:102:5 › dark theme › File info (35): header, tab, filter, count, rows and footer
  294 passed (1.5m)
exit 1
```

**Fix.** The same value had now failed in two panels: the border colour of an input. An `.input` (`src/components/control-style.ts`) and the search bar's `.frame` (`src/components/fs-search-bar.ts`) declare `transition: border-color var(--fs-motion-duration)`, and that transition can still run when a test reads the look right after the page starts. So the suite's one-shot reads of that border colour on those two kinds of element are polled, each with a stated timeout of 5 s: the filter of `file-panel.spec.ts`, the search field of `logs-view.spec.ts`, and the search frame in `mockup-fidelity.spec.ts` and `search.spec.ts`. Expected values unchanged. The first round also polled three reads of elements that declare no transition (the checkbox of `drive-view.spec.ts`, the location box of `first-use.spec.ts` and the radio buttons of `import.spec.ts`, a suite that runs with reduced motion); the second review round pointed that out, and those reads are back as they are on `main`. The other one-shot style reads of the suite stay with Task UI-F2.23.

### Run 6, with the fixes of the first round: 295 passed

```text
Running 295 tests using 2 workers

  295 passed (1.4m)
exit 0
```

### Run 7, the tests as they are in this change: 295 passed

Every line of the run except the `[WebServer]` lines:

```text
Running 295 tests using 2 workers

  ✓    1 [chromium] › tests/e2e/preview/client-events.spec.ts:112:3 › delivery › sends a console warning as one event with a level, the fixed component, a code and an ID, no text (357ms)
  ✓    2 [chromium] › tests/e2e/preview/drive-view.spec.ts:89:5 › light theme › the list (mockup 05, UI-S-026): regions, columns and constants (688ms)
  ✓    4 [chromium] › tests/e2e/preview/drive-view.spec.ts:196:5 › light theme › sorting and folder placement are sent to the API and saved as preferences (316ms)
  ✓    5 [chromium] › tests/e2e/preview/drive-view.spec.ts:221:5 › light theme › the grid (mockup 06): tiles, Sort button and menu (372ms)
  ✓    6 [chromium] › tests/e2e/preview/drive-view.spec.ts:284:5 › light theme › selection (mockup 11): bulk bar, scope and the header checkbox (373ms)
  ✓    7 [chromium] › tests/e2e/preview/drive-view.spec.ts:330:5 › light theme › menus (mockup 10): the New menu and the item menu (392ms)
  ✓    3 [chromium] › tests/e2e/preview/client-events.spec.ts:135:3 › delivery › retries after a 429 no sooner than Retry-After, with the same events, each journaled once (3.1s)
  ✓    8 [chromium] › tests/e2e/preview/drive-view.spec.ts:368:5 › light theme › rename (mockups 14, 44): the dialog, its refusals and the write (1.3s)
  ✓   10 [chromium] › tests/e2e/preview/drive-view.spec.ts:438:5 › light theme › remove (mockup 14): the toast with the version and Undo (498ms)
  ✓   11 [chromium] › tests/e2e/preview/drive-view.spec.ts:471:5 › light theme › move or copy (mockup 13): the dialog, the destination tree and the honest refusal (456ms)
  ✓   12 [chromium] › tests/e2e/preview/drive-view.spec.ts:537:5 › light theme › Download as ZIP (mockup 12): the dialog, no save path, and the caps (358ms)
  ✓   13 [chromium] › tests/e2e/preview/drive-view.spec.ts:89:5 › dark theme › the list (mockup 05, UI-S-026): regions, columns and constants (438ms)
  ✓    9 [chromium] › tests/e2e/preview/client-events.spec.ts:158:5 › delivery › retries after a 401 with backoff from 1 s, never merging events (2.0s)
  ✓   14 [chromium] › tests/e2e/preview/drive-view.spec.ts:196:5 › dark theme › sorting and folder placement are sent to the API and saved as preferences (360ms)
  ✓   16 [chromium] › tests/e2e/preview/drive-view.spec.ts:221:5 › dark theme › the grid (mockup 06): tiles, Sort button and menu (403ms)
  ✓   17 [chromium] › tests/e2e/preview/drive-view.spec.ts:284:5 › dark theme › selection (mockup 11): bulk bar, scope and the header checkbox (369ms)
  ✓   18 [chromium] › tests/e2e/preview/drive-view.spec.ts:330:5 › dark theme › menus (mockup 10): the New menu and the item menu (376ms)
  ✓   15 [chromium] › tests/e2e/preview/client-events.spec.ts:158:5 › delivery › retries after a 403 with backoff from 1 s, never merging events (2.0s)
  ✓   19 [chromium] › tests/e2e/preview/drive-view.spec.ts:368:5 › dark theme › rename (mockups 14, 44): the dialog, its refusals and the write (1.2s)
  ✓   21 [chromium] › tests/e2e/preview/drive-view.spec.ts:438:5 › dark theme › remove (mockup 14): the toast with the version and Undo (446ms)
  ✓   22 [chromium] › tests/e2e/preview/drive-view.spec.ts:471:5 › dark theme › move or copy (mockup 13): the dialog, the destination tree and the honest refusal (475ms)
  ✓   23 [chromium] › tests/e2e/preview/drive-view.spec.ts:537:5 › dark theme › Download as ZIP (mockup 12): the dialog, no save path, and the caps (372ms)
  ✓   20 [chromium] › tests/e2e/preview/client-events.spec.ts:158:5 › delivery › retries after a 503 with backoff from 1 s, never merging events (2.0s)
  ✓   24 [chromium] › tests/e2e/preview/drive-view.spec.ts:573:1 › the loading state (mockup 33): placeholder rows and the footer line (2.0s)
  ✓   25 [chromium] › tests/e2e/preview/client-events.spec.ts:158:5 › delivery › retries after a network failure with backoff from 1 s, never merging events (2.0s)
  ✓   27 [chromium] › tests/e2e/preview/client-events.spec.ts:171:3 › delivery › splits a refused batch into single events, each delivered once as its own entry (273ms)
  ✓   28 [chromium] › tests/e2e/preview/client-events.spec.ts:189:3 › delivery › replaces an event the route refuses on its own with one client_event_refused event (244ms)
  ✓   26 [chromium] › tests/e2e/preview/drive-view.spec.ts:593:1 › the storage block (UI-S-025) shows the bytes the open library keeps and the free space (973ms)
  ✓   29 [chromium] › tests/e2e/preview/client-events.spec.ts:242:3 › storage › writes each queued event through to IndexedDB as it is queued, before any page close (262ms)
  ✓   30 [chromium] › tests/e2e/preview/drive-view.spec.ts:608:1 › Recent (mockup 15) says the host does not serve it yet; the view stays under the shell (198ms)
  ✓   32 [chromium] › tests/e2e/preview/drive-view.spec.ts:622:1 › the sidebar filter narrows only the current view and is sent to the API (380ms)
  ✓   33 [chromium] › tests/e2e/preview/drive-view.spec.ts:634:1 › a failed view read shows the error state with Try again, which reads again (mockup 56) (393ms)
  ✓   34 [chromium] › tests/e2e/preview/drive-view.spec.ts:660:1 › the Browsing settings (mockup 32) save through the API and come back on a reload (456ms)
  ✓   35 [chromium] › tests/e2e/preview/drive-view.spec.ts:701:1 › the navigation choices on the device move to the API once and the key is removed (UI-S-017) (242ms)
  ✓   36 [chromium] › tests/e2e/preview/drive-view.spec.ts:727:1 › a host with no preference store keeps working and says so in Settings (175ms)
  ✓   37 [chromium] › tests/e2e/preview/file-browser.spec.ts:96:1 › the browser is a defined element and lists display names in the list layout from the label table (183ms)
  ✓   38 [chromium] › tests/e2e/preview/file-browser.spec.ts:140:1 › a file row shows size, type hint, modified date and version (183ms)
  ✓   39 [chromium] › tests/e2e/preview/file-browser.spec.ts:152:1 › computed token values are exact in the browser in light and dark (268ms)
  ✓   40 [chromium] › tests/e2e/preview/file-browser.spec.ts:175:1 › opening a folder updates the breadcrumb and the address, and Back returns (354ms)
  ✓   41 [chromium] › tests/e2e/preview/file-browser.spec.ts:196:1 › an image previews through a content handle that is used only as the media src (328ms)
  ✓   42 [chromium] › tests/e2e/preview/file-browser.spec.ts:231:1 › a handle that fails is replaced once; a second failure shows the error and mints no third (261ms)
  ✓   43 [chromium] › tests/e2e/preview/file-browser.spec.ts:247:1 › a video resumes at the same position and paused state after one new handle (442ms)
  ✓   44 [chromium] › tests/e2e/preview/file-browser.spec.ts:283:1 › audio plays natively and is named by the display name (270ms)
  ✓   45 [chromium] › tests/e2e/preview/file-browser.spec.ts:296:1 › text previews through one ranged read of the first 64 KiB and says it is cut (247ms)
  ✓   46 [chromium] › tests/e2e/preview/file-browser.spec.ts:312:1 › a format it cannot show says so and shows no viewer (278ms)
  ✓   47 [chromium] › tests/e2e/preview/file-browser.spec.ts:342:1 › the viewer steps through files, closes with Escape and returns focus to the row (270ms)
  ✓   48 [chromium] › tests/e2e/preview/file-browser.spec.ts:369:1 › an upload is one PUT of the client's facts that creates the file's own object (228ms)
  ✓   49 [chromium] › tests/e2e/preview/file-browser.spec.ts:403:1 › an upload inside a folder of the collection names that folder (208ms)
  ✓   50 [chromium] › tests/e2e/preview/file-browser.spec.ts:423:1 › where no collection is shown an upload is refused before any dialog or request, in light and dark (338ms)
  ✓   51 [chromium] › tests/e2e/preview/file-browser.spec.ts:472:1 › a rename posts to the renames route, never to moves, and shows the new display name (305ms)
  ✓   52 [chromium] › tests/e2e/preview/file-browser.spec.ts:501:1 › a refused rename shows the label for its reason and keeps the display name (236ms)
  ✓   53 [chromium] › tests/e2e/preview/file-browser.spec.ts:520:1 › writes are single calls: new folder, move, remove and Undo (492ms)
  ✓   54 [chromium] › tests/e2e/preview/file-browser.spec.ts:567:1 › a refused write shows the label for its reason and changes nothing (230ms)
  ✓   55 [chromium] › tests/e2e/preview/file-browser.spec.ts:582:1 › a long folder is virtualised, pages in on demand and stays keyboard reachable (358ms)
  ✓   56 [chromium] › tests/e2e/preview/file-browser.spec.ts:622:1 › the layout does not scroll sideways at 320 px, at 200 % text size, or both, in list and grid (221ms)
  ✓   57 [chromium] › tests/e2e/preview/file-browser.spec.ts:639:1 › motion stops under reduced motion and focus is the 2px --fs-focus-ring ring (207ms)
  ✓   58 [chromium] › tests/e2e/preview/file-browser.spec.ts:666:1 › a failed listing shows the error state with Try again, and retrying loads it (241ms)
  ✓   59 [chromium] › tests/e2e/preview/file-panel.spec.ts:102:5 › light theme › File info (35): header, tab, filter, count, rows and footer (502ms)
  ✓   60 [chromium] › tests/e2e/preview/file-panel.spec.ts:227:5 › light theme › Versions (26): Back, count, eyebrow, rows, Current, menu and note (647ms)
  ✓   61 [chromium] › tests/e2e/preview/file-panel.spec.ts:359:5 › light theme › restore (27): the dialog, one call with the label, and the new current version (698ms)
  ✓   62 [chromium] › tests/e2e/preview/file-panel.spec.ts:482:5 › light theme › panel states (25): loading, no match and error keep the header, tabs and filter (449ms)
  ✓   63 [chromium] › tests/e2e/preview/file-panel.spec.ts:559:5 › light theme › keyboard: the tab, the history button and the dialog keep focus where it belongs (414ms)
  ✓   64 [chromium] › tests/e2e/preview/file-panel.spec.ts:102:5 › dark theme › File info (35): header, tab, filter, count, rows and footer (560ms)
  ✓   31 [chromium] › tests/e2e/preview/client-events.spec.ts:253:3 › storage › a full queue spills into IndexedDB and loses nothing (11.8s)
  ✓   65 [chromium] › tests/e2e/preview/file-panel.spec.ts:227:5 › dark theme › Versions (26): Back, count, eyebrow, rows, Current, menu and note (605ms)
  ✓   66 [chromium] › tests/e2e/preview/client-events.spec.ts:263:3 › storage › events persisted at page close are delivered, oldest first, on the next open (459ms)
  ✓   68 [chromium] › tests/e2e/preview/client-events.spec.ts:313:3 › the one gap › counts the events it could not keep when IndexedDB is unavailable, and sends it at page close (288ms)
  ✓   67 [chromium] › tests/e2e/preview/file-panel.spec.ts:359:5 › dark theme › restore (27): the dialog, one call with the label, and the new current version (722ms)
  ✓   69 [chromium] › tests/e2e/preview/client-events.spec.ts:338:3 › the one gap › counts them too when IndexedDB refuses a write (249ms)
  ✓   70 [chromium] › tests/e2e/preview/file-panel.spec.ts:482:5 › dark theme › panel states (25): loading, no match and error keep the header, tabs and filter (506ms)
  ✓   72 [chromium] › tests/e2e/preview/file-panel.spec.ts:559:5 › dark theme › keyboard: the tab, the history button and the dialog keep focus where it belongs (396ms)
  ✓   71 [chromium] › tests/e2e/preview/first-use.spec.ts:78:5 › light theme › first use (57, UI-S-034): the dialog over the welcome screen, region by region (853ms)
  ✓   73 [chromium] › tests/e2e/preview/host-indicator.spec.ts:96:1 › the indicator is a defined custom element in the shell header, named from the label table (149ms)
  ✓   75 [chromium] › tests/e2e/preview/host-indicator.spec.ts:110:1 › the desktop host says only you can read your files, and shows the not-enrolled state (179ms)
  ✓   74 [chromium] › tests/e2e/preview/first-use.spec.ts:223:5 › light theme › first use creates the library with its name and then its first collection (374ms)
  ✓   76 [chromium] › tests/e2e/preview/host-indicator.spec.ts:124:1 › a server names its operator, who can read the files, and states the at-rest duty (160ms)
  ✓   78 [chromium] › tests/e2e/preview/host-indicator.spec.ts:137:1 › a server without an operator name uses the unnamed-operator label (157ms)
  ✓   79 [chromium] › tests/e2e/preview/host-indicator.spec.ts:149:1 › the browser host says files are decrypted only in this browser (187ms)
  ✓   77 [chromium] › tests/e2e/preview/first-use.spec.ts:265:5 › light theme › a failure after the library exists keeps it and offers Try again for the collection (407ms)
  ✓   80 [chromium] › tests/e2e/preview/host-indicator.spec.ts:162:1 › enrolled backup and sync are shown apart from the host, as ciphertext only (193ms)
  ✓   81 [chromium] › tests/e2e/preview/first-use.spec.ts:294:5 › light theme › Cancel closes the first-use dialog without a request, and Create opens it again (266ms)
  ✓   82 [chromium] › tests/e2e/preview/host-indicator.spec.ts:187:1 › a host.change event updates the indicator without a reload or another read (182ms)
  ✓   84 [chromium] › tests/e2e/preview/host-indicator.spec.ts:209:1 › events.resync makes the indicator read the descriptor again (217ms)
  ✓   83 [chromium] › tests/e2e/preview/first-use.spec.ts:309:5 › light theme › recent libraries (01, UI-S-027): name, opened time and free space, and a volume that cannot be read (354ms)
  ✓   86 [chromium] › tests/e2e/preview/first-use.spec.ts:387:5 › light theme › Open on a recent library that is open now goes to its page; one that is not runs the Open flow (318ms)
  ✓   87 [chromium] › tests/e2e/preview/first-use.spec.ts:404:5 › light theme › the library page (41, 09): the library's name, and Free space from its facts (175ms)
  ✓   88 [chromium] › tests/e2e/preview/first-use.spec.ts:438:5 › light theme › the library page says so when the volume cannot be read, with no figure (126ms)
  ✓   85 [chromium] › tests/e2e/preview/host-indicator.spec.ts:222:1 › loading shows no host until the descriptor arrives (956ms)
  ✓   89 [chromium] › tests/e2e/preview/first-use.spec.ts:449:5 › light theme › the rebuild job (04, UI-S-027): running, paused, resumed, cancelled (480ms)
  ✓   90 [chromium] › tests/e2e/preview/host-indicator.spec.ts:234:1 › a failed read shows the error state and never a guessed host, then Retry recovers (271ms)
  ✓   91 [chromium] › tests/e2e/preview/first-use.spec.ts:546:5 › light theme › the rebuild job finishes over the event channel and shows its report and errors (266ms)
  ✓   92 [chromium] › tests/e2e/preview/host-indicator.spec.ts:256:1 › the header shows a compact badge with the short host label, not the statement (199ms)
  ✓   94 [chromium] › tests/e2e/preview/host-indicator.spec.ts:271:1 › Enter opens the popover with the full statement; Escape closes it and returns focus (206ms)
  ✓   93 [chromium] › tests/e2e/preview/first-use.spec.ts:618:5 › light theme › a library's own rebuild is followed inside the shell and finishes (298ms)
  ✓   95 [chromium] › tests/e2e/preview/host-indicator.spec.ts:297:1 › Privacy settings opens the Settings page, whose Privacy section has the full statement (380ms)
  ✓   96 [chromium] › tests/e2e/preview/first-use.spec.ts:78:5 › dark theme › first use (57, UI-S-034): the dialog over the welcome screen, region by region (879ms)
  ✓   97 [chromium] › tests/e2e/preview/host-indicator.spec.ts:333:1 › computed token values are exact in light and dark (UI-S-024, mockup 40) (649ms)
  ✓   99 [chromium] › tests/e2e/preview/host-indicator.spec.ts:378:1 › the badge is reachable by keyboard and has a visible focus outline (284ms)
  ✓   98 [chromium] › tests/e2e/preview/first-use.spec.ts:223:5 › dark theme › first use creates the library with its name and then its first collection (397ms)
  ✓  100 [chromium] › tests/e2e/preview/import.spec.ts:128:5 › light theme › destination step (mockup 52): regions, strings and constants, nothing sent before a destination (439ms)
  ✓  101 [chromium] › tests/e2e/preview/first-use.spec.ts:265:5 › dark theme › a failure after the library exists keeps it and offers Try again for the collection (418ms)
  ✓  103 [chromium] › tests/e2e/preview/first-use.spec.ts:294:5 › dark theme › Cancel closes the first-use dialog without a request, and Create opens it again (288ms)
  ✓  102 [chromium] › tests/e2e/preview/import.spec.ts:213:5 › light theme › choosing a folder in the tree enables the start control, which plans with the destination's IDs (465ms)
  ✓  104 [chromium] › tests/e2e/preview/first-use.spec.ts:309:5 › dark theme › recent libraries (01, UI-S-027): name, opened time and free space, and a volume that cannot be read (270ms)
  ✓  105 [chromium] › tests/e2e/preview/import.spec.ts:244:5 › light theme › opening from a collection's New menu starts with that collection chosen (332ms)
  ✓  106 [chromium] › tests/e2e/preview/first-use.spec.ts:387:5 › dark theme › Open on a recent library that is open now goes to its page; one that is not runs the Open flow (309ms)
  ✓  108 [chromium] › tests/e2e/preview/first-use.spec.ts:404:5 › dark theme › the library page (41, 09): the library's name, and Free space from its facts (241ms)
  ✓  109 [chromium] › tests/e2e/preview/first-use.spec.ts:438:5 › dark theme › the library page says so when the volume cannot be read, with no figure (144ms)
  ✓  110 [chromium] › tests/e2e/preview/first-use.spec.ts:449:5 › dark theme › the rebuild job (04, UI-S-027): running, paused, resumed, cancelled (484ms)
  ✓  111 [chromium] › tests/e2e/preview/first-use.spec.ts:546:5 › dark theme › the rebuild job finishes over the event channel and shows its report and errors (203ms)
  ✓  112 [chromium] › tests/e2e/preview/first-use.spec.ts:618:5 › dark theme › a library's own rebuild is followed inside the shell and finishes (226ms)
  ✓  107 [chromium] › tests/e2e/preview/import.spec.ts:256:5 › light theme › planning is shown without a percentage, then the review (mockup 18): regions, strings and constants (1.6s)
  ✓  113 [chromium] › tests/e2e/preview/library.spec.ts:61:1 › the start page offers create, open and recover in the active vocabulary (196ms)
  ✓  115 [chromium] › tests/e2e/preview/library.spec.ts:94:1 › (1) create asks for a folder, passes the location ID on and shows the library, with no path (234ms)
  ✓  114 [chromium] › tests/e2e/preview/import.spec.ts:348:5 › light theme › Cancel discards the plan and starts nothing; the review comes before any job (436ms)
  ✓  116 [chromium] › tests/e2e/preview/library.spec.ts:126:1 › (1) open passes the location ID to the open route (245ms)
  ✓  118 [chromium] › tests/e2e/preview/library.spec.ts:140:1 › (1) recover opens the copy, starts its rebuild job expecting the opened revision and repairs nothing (244ms)
  ✓  117 [chromium] › tests/e2e/preview/import.spec.ts:367:5 › light theme › Upload starts the job, opens the Jobs panel (mockup 19) and the footer shows the progress (477ms)
  ✓  119 [chromium] › tests/e2e/preview/library.spec.ts:167:1 › (1) copy asks for a destination and passes it as destination_location_id (221ms)
  ✓  121 [chromium] › tests/e2e/preview/library.spec.ts:194:1 › (1) copy of a library the host has not open sends the initial revision for the API to refuse (228ms)
  ✓  120 [chromium] › tests/e2e/preview/import.spec.ts:128:5 › dark theme › destination step (mockup 52): regions, strings and constants, nothing sent before a destination (431ms)
  ✓  122 [chromium] › tests/e2e/preview/library.spec.ts:214:1 › (1) copy of a library the host does not know reads its facts, sends no copy and says so (236ms)
  ✓  124 [chromium] › tests/e2e/preview/library.spec.ts:230:1 › (2) a cancelled folder choice sends no library request and says nothing changed (245ms)
  ✓  123 [chromium] › tests/e2e/preview/import.spec.ts:213:5 › dark theme › choosing a folder in the tree enables the start control, which plans with the destination's IDs (467ms)
  ✓  125 [chromium] › tests/e2e/preview/library.spec.ts:244:1 › (3) 503 unavailable is the unavailable state with its reason and a Retry, and the choices stay (322ms)
  ✓  126 [chromium] › tests/e2e/preview/import.spec.ts:244:5 › dark theme › opening from a collection's New menu starts with that collection chosen (352ms)
  ✓  127 [chromium] › tests/e2e/preview/library.spec.ts:271:1 › (4) confirm sends the consent for exactly the named objects and shows each result (269ms)
  ✓  129 [chromium] › tests/e2e/preview/library.spec.ts:308:1 › (4) cancel and Escape send nothing and return focus to the opener (289ms)
  ✓  130 [chromium] › tests/e2e/preview/library.spec.ts:331:1 › (4) a refused repair says nothing was changed and shows no result (253ms)
  ✓  131 [chromium] › tests/e2e/preview/library.spec.ts:346:1 › (5) the Monitor's W010 note links to the library's repair offer (198ms)
  ✓  132 [chromium] › tests/e2e/preview/library.spec.ts:399:1 › colours come from tokens in light and dark (434ms)
  ✓  128 [chromium] › tests/e2e/preview/import.spec.ts:256:5 › dark theme › planning is shown without a percentage, then the review (mockup 18): regions, strings and constants (1.5s)
  ✓  133 [chromium] › tests/e2e/preview/logs-view.spec.ts:105:5 › light theme › Logs (38): head, filter row and chips match the mockup (341ms)
  ✓  134 [chromium] › tests/e2e/preview/import.spec.ts:348:5 › dark theme › Cancel discards the plan and starts nothing; the review comes before any job (401ms)
  ✓  135 [chromium] › tests/e2e/preview/logs-view.spec.ts:166:5 › light theme › Logs (38): the search field and the five chips (322ms)
  ✓  136 [chromium] › tests/e2e/preview/import.spec.ts:367:5 › dark theme › Upload starts the job, opens the Jobs panel (mockup 19) and the footer shows the progress (439ms)
  ✓  137 [chromium] › tests/e2e/preview/logs-view.spec.ts:210:5 › light theme › Logs (38): the table, its rows, outcome chips, journal-only tags and the selected row (430ms)
  ✓  139 [chromium] › tests/e2e/preview/logs-view.spec.ts:322:5 › light theme › Logs (38): the line under the rows, Load older and the footer (288ms)
  ✓  138 [chromium] › tests/e2e/preview/import.spec.ts:453:5 › light theme, Jobs panel and refusals › the Jobs panel (mockup 19): button, panel, blocks, chips, bars, controls, files and note (455ms)
  ✓  140 [chromium] › tests/e2e/preview/logs-view.spec.ts:359:5 › light theme › Logs (38): the 360 px detail panel and its rows (445ms)
  ✓  141 [chromium] › tests/e2e/preview/import.spec.ts:578:5 › light theme, Jobs panel and refusals › Retry puts one failed file back, Retry failed puts the rest back, Pause and Resume go through the job routes (465ms)
  ✓  143 [chromium] › tests/e2e/preview/import.spec.ts:595:5 › light theme, Jobs panel and refusals › a pending job whose files ended with a failure is waiting for the owner: no bar, Retry failed and Cancel (DE-1.8) (311ms)
  ✓  142 [chromium] › tests/e2e/preview/logs-view.spec.ts:437:5 › light theme › Download logs (39): the dialog, scope, formats, note, file name and buttons (790ms)
  ✓  144 [chromium] › tests/e2e/preview/import.spec.ts:627:5 › light theme, Jobs panel and refusals › refusals (mockup 48): collection_not_found for a 404 of the plan, path_suffix_exhausted for a file, each with Dismiss (492ms)
  ✓  145 [chromium] › tests/e2e/preview/logs-view.spec.ts:105:5 › dark theme › Logs (38): head, filter row and chips match the mockup (336ms)
  ✓  146 [chromium] › tests/e2e/preview/import.spec.ts:667:5 › light theme, Jobs panel and refusals › a host that cannot name the collection yet refuses honestly and sends no plan request (365ms)
  ✓  147 [chromium] › tests/e2e/preview/logs-view.spec.ts:166:5 › dark theme › Logs (38): the search field and the five chips (312ms)
  ✓  148 [chromium] › tests/e2e/preview/import.spec.ts:453:5 › dark theme, Jobs panel and refusals › the Jobs panel (mockup 19): button, panel, blocks, chips, bars, controls, files and note (396ms)
  ✓  149 [chromium] › tests/e2e/preview/logs-view.spec.ts:210:5 › dark theme › Logs (38): the table, its rows, outcome chips, journal-only tags and the selected row (409ms)
  ✓  151 [chromium] › tests/e2e/preview/logs-view.spec.ts:322:5 › dark theme › Logs (38): the line under the rows, Load older and the footer (259ms)
  ✓  150 [chromium] › tests/e2e/preview/import.spec.ts:578:5 › dark theme, Jobs panel and refusals › Retry puts one failed file back, Retry failed puts the rest back, Pause and Resume go through the job routes (486ms)
  ✓  153 [chromium] › tests/e2e/preview/import.spec.ts:595:5 › dark theme, Jobs panel and refusals › a pending job whose files ended with a failure is waiting for the owner: no bar, Retry failed and Cancel (DE-1.8) (308ms)
  ✓  152 [chromium] › tests/e2e/preview/logs-view.spec.ts:359:5 › dark theme › Logs (38): the 360 px detail panel and its rows (494ms)
  ✓  154 [chromium] › tests/e2e/preview/import.spec.ts:627:5 › dark theme, Jobs panel and refusals › refusals (mockup 48): collection_not_found for a 404 of the plan, path_suffix_exhausted for a file, each with Dismiss (546ms)
  ✓  156 [chromium] › tests/e2e/preview/import.spec.ts:667:5 › dark theme, Jobs panel and refusals › a host that cannot name the collection yet refuses honestly and sends no plan request (318ms)
  ✓  155 [chromium] › tests/e2e/preview/logs-view.spec.ts:437:5 › dark theme › Download logs (39): the dialog, scope, formats, note, file name and buttons (804ms)
  ✓  158 [chromium] › tests/e2e/preview/logs-view.spec.ts:550:3 › behaviour › the sidebar shows Logs directly below Settings, current on the Logs view (206ms)
  ✓  157 [chromium] › tests/e2e/preview/import.spec.ts:689:1 › the plan of a smaller upload shows its own counts and disables Upload when nothing is new (354ms)
  ✓  159 [chromium] › tests/e2e/preview/logs-view.spec.ts:569:3 › behaviour › lists the journal newest first and says how many are shown (228ms)
  ✓  161 [chromium] › tests/e2e/preview/logs-view.spec.ts:582:3 › behaviour › pages: Load older adds the next page, with the cursor, until the end (299ms)
  ✓  160 [chromium] › tests/e2e/preview/metadata-panel.spec.ts:89:5 › light theme › Description (28): tab, filter, count, rows, chips, actions and Add property (1.1s)
  ✓  162 [chromium] › tests/e2e/preview/logs-view.spec.ts:596:3 › behaviour › every filter narrows the list: range, library, operation, outcome and level (1.3s)
  ✓  164 [chromium] › tests/e2e/preview/logs-view.spec.ts:639:3 › behaviour › searches by operation, by object ID and by operation ID (296ms)
  ✓  163 [chromium] › tests/e2e/preview/metadata-panel.spec.ts:232:5 › light theme › Add property (29): the dialog, the groups in the add order, one set and the new row (1.1s)
  ✓  165 [chromium] › tests/e2e/preview/logs-view.spec.ts:671:3 › behaviour › opens filtered from View in Logs: by file and by operation (205ms)
  ✓  167 [chromium] › tests/e2e/preview/logs-view.spec.ts:695:3 › behaviour › the detail shows the entry and links View provenance and Show file to the file's panel (306ms)
  ✓  166 [chromium] › tests/e2e/preview/metadata-panel.spec.ts:387:5 › light theme › edit and remove (28): one PUT, one POST, the rows and the announcements (680ms)
  ✓  168 [chromium] › tests/e2e/preview/logs-view.spec.ts:717:3 › behaviour › a failed entry and a refusal are journal-only and offer no View provenance (290ms)
  ✓  170 [chromium] › tests/e2e/preview/logs-view.spec.ts:733:3 › behaviour › a live entry is counted and added when the chip is chosen (266ms)
  ✓  171 [chromium] › tests/e2e/preview/logs-view.spec.ts:757:3 › behaviour › downloads the filtered journal as JSON Lines, oldest first, with opaque ids only (297ms)
  ✓  169 [chromium] › tests/e2e/preview/metadata-panel.spec.ts:443:5 › light theme › panel states (25): empty, loading, no match and error keep the header, tabs and filter (651ms)
  ✓  172 [chromium] › tests/e2e/preview/logs-view.spec.ts:786:3 › behaviour › downloads a time range as CSV with one header row, though the export took several requests (379ms)
  ✓  173 [chromium] › tests/e2e/preview/metadata-panel.spec.ts:511:5 › light theme › no match and keyboard: the filter, Escape in the dialog, and the focus ring (476ms)
  ✓  174 [chromium] › tests/e2e/preview/logs-view.spec.ts:821:3 › behaviour › shows a permission state with no entries for a caller who is not the owner (209ms)
  ✓  176 [chromium] › tests/e2e/preview/logs-view.spec.ts:838:3 › behaviour › shows the empty state for an empty journal (196ms)
  ✓  177 [chromium] › tests/e2e/preview/logs-view.spec.ts:846:3 › behaviour › shows no match with Clear filters, and the list returns when they are cleared (505ms)
  ✓  178 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:119:5 › light theme › the shell frame (UI-S-025): sidebar, header, footer, controls and strings (302ms)
  ✓  179 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:206:5 › light theme › the navigation tree as built (55, UI-S-017): eyebrows, 30 px rows, 16 px icons (207ms)
  ✓  175 [chromium] › tests/e2e/preview/metadata-panel.spec.ts:89:5 › dark theme › Description (28): tab, filter, count, rows, chips, actions and Add property (1.3s)
  ✓  180 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:244:5 › light theme › welcome (01, UI-S-027): title, lead, cards, privacy box and footer (336ms)
  ✓  182 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:300:5 › light theme › folder-choice unavailable (03) and the view states treatment (56) (290ms)
  ✓  183 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:335:5 › light theme › library page (41, UI-S-027): facts rows, actions and the W010 note (322ms)
  ✓  181 [chromium] › tests/e2e/preview/metadata-panel.spec.ts:232:5 › dark theme › Add property (29): the dialog, the groups in the add order, one set and the new row (1.2s)
  ✓  184 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:386:5 › light theme › repair consent (42) and results (43): dialog, scrim, chips and the refused box (305ms)
  ✓  186 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:431:5 › light theme › Monitor (31) and its OCFL validation section (54) (337ms)
  ✓  187 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:492:5 › light theme › host popover (40) and Settings (32): 372 px overlay, Appearance and About (269ms)
  ✓  185 [chromium] › tests/e2e/preview/metadata-panel.spec.ts:387:5 › dark theme › edit and remove (28): one PUT, one POST, the rows and the announcements (662ms)
  ✓  188 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:119:5 › dark theme › the shell frame (UI-S-025): sidebar, header, footer, controls and strings (385ms)
  ✓  190 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:206:5 › dark theme › the navigation tree as built (55, UI-S-017): eyebrows, 30 px rows, 16 px icons (273ms)
  ✓  189 [chromium] › tests/e2e/preview/metadata-panel.spec.ts:443:5 › dark theme › panel states (25): empty, loading, no match and error keep the header, tabs and filter (674ms)
  ✓  191 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:244:5 › dark theme › welcome (01, UI-S-027): title, lead, cards, privacy box and footer (300ms)
  ✓  192 [chromium] › tests/e2e/preview/metadata-panel.spec.ts:511:5 › dark theme › no match and keyboard: the filter, Escape in the dialog, and the focus ring (440ms)
  ✓  193 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:300:5 › dark theme › folder-choice unavailable (03) and the view states treatment (56) (342ms)
  ✓  194 [chromium] › tests/e2e/preview/monitor-by-role.spec.ts:124:5 › light theme › a caller the admin routes refuse sees no Monitor button and no Logs row (186ms)
  ✓  195 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:335:5 › dark theme › library page (41, UI-S-027): facts rows, actions and the W010 note (359ms)
  ✓  197 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:386:5 › dark theme › repair consent (42) and results (43): dialog, scrim, chips and the refused box (290ms)
  ✓  198 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:431:5 › dark theme › Monitor (31) and its OCFL validation section (54) (230ms)
  ✓  199 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:492:5 › dark theme › host popover (40) and Settings (32): 372 px overlay, Appearance and About (213ms)
  ✓  200 [chromium] › tests/e2e/preview/navigation-tree-window.spec.ts:165:1 › the tree holds only its window of a 10,000-node level, counted over the whole level (466ms)
  ✓  201 [chromium] › tests/e2e/preview/navigation-tree-window.spec.ts:204:1 › a capped level says so on screen under its last node, from the label table (398ms)
  ✓  202 [chromium] › tests/e2e/preview/navigation-tree-window.spec.ts:227:1 › End reaches the last of 10,000 nodes and Home the first, with one Tab stop (583ms)
  ✓  203 [chromium] › tests/e2e/preview/navigation-tree-window.spec.ts:252:1 › a pin beyond the cap opens by its handle and survives a reload (904ms)
  ✓  204 [chromium] › tests/e2e/preview/navigation-tree-window.spec.ts:270:3 › rows keep the look of mockup 55 in light (513ms)
  ✓  205 [chromium] › tests/e2e/preview/navigation-tree-window.spec.ts:270:3 › rows keep the look of mockup 55 in dark (397ms)
  ✓  206 [chromium] › tests/e2e/preview/navigation.spec.ts:65:1 › the live tree fills the shell's navigation slot, worded from the label table (125ms)
  ✓  207 [chromium] › tests/e2e/preview/navigation.spec.ts:86:1 › a level is read page by page through next_cursor until it is null (148ms)
  ✓  208 [chromium] › tests/e2e/preview/navigation.spec.ts:124:1 › a destination opens with a breadcrumb filled from ancestors (281ms)
  ✓  209 [chromium] › tests/e2e/preview/navigation.spec.ts:145:1 › a deep link to a destination shows its breadcrumb after a reload (211ms)
  ✓  210 [chromium] › tests/e2e/preview/navigation.spec.ts:157:1 › navigation.change reads only the named level again, without a reload (176ms)
  ✓  211 [chromium] › tests/e2e/preview/navigation.spec.ts:181:1 › a 503 shows the unavailable state with Retry, never an empty tree (182ms)
  ✓  212 [chromium] › tests/e2e/preview/navigation.spec.ts:198:1 › computed token values of the tree and breadcrumb are exact in light and dark (639ms)
  ✓  196 [chromium] › tests/e2e/preview/monitor-by-role.spec.ts:140:5 › light theme › a direct visit to #/monitor shows stateDenied with no further admin call (6.2s)
  ✓  213 [chromium] › tests/e2e/preview/ocfl-findings.spec.ts:174:1 › (1) an E023 finding shows with its code beside the degraded health reason (220ms)
  ✓  214 [chromium] › tests/e2e/preview/monitor-by-role.spec.ts:166:5 › light theme › the owner sees the Monitor button and the dashboard as before (283ms)
  ✓  216 [chromium] › tests/e2e/preview/monitor-by-role.spec.ts:124:5 › dark theme › a caller the admin routes refuse sees no Monitor button and no Logs row (174ms)
  ✓  215 [chromium] › tests/e2e/preview/ocfl-findings.spec.ts:200:1 › (2) the finding disappears after a clean revalidation's health.change, without a reload (329ms)
  ✓  218 [chromium] › tests/e2e/preview/ocfl-findings.spec.ts:220:1 › (3) a W010 warning is listed apart from errors and health stays ok (201ms)
  ✓  219 [chromium] › tests/e2e/preview/ocfl-findings.spec.ts:238:1 › (4) no location is rendered when the API withholds it (175ms)
  ✓  220 [chromium] › tests/e2e/preview/ocfl-findings.spec.ts:250:1 › (5) the last and next run times come from the findings route; Validate now starts a run (224ms)
  ✓  221 [chromium] › tests/e2e/preview/ocfl-findings.spec.ts:289:1 › error and warning codes take their colours from tokens in light and dark (156ms)
  ✓  222 [chromium] › tests/e2e/preview/preview-top-bar.spec.ts:164:5 › light theme › the top bar names the collection, the badge, the file and its place (22, UI-S-031) (310ms)
  ✓  223 [chromium] › tests/e2e/preview/preview-top-bar.spec.ts:216:5 › light theme › previous and next are 40 px round controls at the media's sides (22, UI-S-031) (245ms)
  ✓  224 [chromium] › tests/e2e/preview/preview-top-bar.spec.ts:242:5 › light theme › the media is fitted in its 8 px frame and the chip states the scale (22, UI-S-031) (275ms)
  ✓  225 [chromium] › tests/e2e/preview/preview-top-bar.spec.ts:278:5 › light theme › while the full-size image loads the chip says so with its progress bar (22, UI-S-031) (268ms)
  ✓  226 [chromium] › tests/e2e/preview/preview-top-bar.spec.ts:164:5 › dark theme › the top bar names the collection, the badge, the file and its place (22, UI-S-031) (331ms)
  ✓  227 [chromium] › tests/e2e/preview/preview-top-bar.spec.ts:216:5 › dark theme › previous and next are 40 px round controls at the media's sides (22, UI-S-031) (235ms)
  ✓  228 [chromium] › tests/e2e/preview/preview-top-bar.spec.ts:242:5 › dark theme › the media is fitted in its 8 px frame and the chip states the scale (22, UI-S-031) (253ms)
  ✓  229 [chromium] › tests/e2e/preview/preview-top-bar.spec.ts:278:5 › dark theme › while the full-size image loads the chip says so with its progress bar (22, UI-S-031) (273ms)
  ✓  230 [chromium] › tests/e2e/preview/preview-top-bar.spec.ts:313:1 › next and previous step through the collection and keep the bar (333ms)
  ✓  231 [chromium] › tests/e2e/preview/preview-top-bar.spec.ts:334:1 › a location that names no collection shows none, never a guessed one (228ms)
  ✓  232 [chromium] › tests/e2e/preview/preview-top-bar.spec.ts:343:1 › content that cannot be read keeps the bar and shows the error within 2,000 ms (221ms)
  ✓  233 [chromium] › tests/e2e/preview/production-build.spec.ts:65:1 › the built page is static, mounts the shell and defines every custom element (145ms)
  ✓  234 [chromium] › tests/e2e/preview/production-build.spec.ts:82:1 › sidebar, header and Settings words come from the active label table (UI-S-025, UI-S-033) (198ms)
  ✓  235 [chromium] › tests/e2e/preview/production-build.spec.ts:126:1 › computed token values are exact in light and dark (UI-S-024, CA-1) (143ms)
  ✓  236 [chromium] › tests/e2e/preview/production-build.spec.ts:148:1 › a refused health call shows the unavailable alert in Settings, About, not a console error (123ms)
  ✓  237 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:127:5 › light theme › File info (35): the import facts rows, the technical group and the footer (272ms)
  ✓  238 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:187:5 › light theme › File info (24): a format with nothing to read says so (215ms)
  ✓  239 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:200:5 › light theme › Provenance (36): the newest activity expanded, the timeline and the footer (761ms)
  ✓  240 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:334:5 › light theme › Panel states (25): loading, no match and error keep the header, tabs and filter (376ms)
  ✓  217 [chromium] › tests/e2e/preview/monitor-by-role.spec.ts:140:5 › dark theme › a direct visit to #/monitor shows stateDenied with no further admin call (6.2s)
  ✓  242 [chromium] › tests/e2e/preview/monitor-by-role.spec.ts:166:5 › dark theme › the owner sees the Monitor button and the dashboard as before (267ms)
  ✓  241 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:391:5 › light theme › Panel states (25): an error is its own state, with the code, Try again and View in Logs (417ms)
  ✓  244 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:417:5 › light theme › Preview (22): the media frame has the 8 px radius token on the raised surface (299ms)
  ✓  243 [chromium] › tests/e2e/preview/search.spec.ts:91:5 › light theme › the field (mockup 20): size, border, placeholder and the widening on focus (460ms)
  ✓  245 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:127:5 › dark theme › File info (35): the import facts rows, the technical group and the footer (358ms)
  ✓  247 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:187:5 › dark theme › File info (24): a format with nothing to read says so (293ms)
  ✓  246 [chromium] › tests/e2e/preview/search.spec.ts:125:5 › light theme › the drop-down (mockup 20): regions, sections and constants (849ms)
  ✓  248 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:200:5 › dark theme › Provenance (36): the newest activity expanded, the timeline and the footer (610ms)
  ✓  249 [chromium] › tests/e2e/preview/search.spec.ts:296:5 › light theme › the active suggestion row is on the raised surface and named for assistive technology (724ms)
  ✓  250 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:334:5 › dark theme › Panel states (25): loading, no match and error keep the header, tabs and filter (440ms)
  ✓  252 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:391:5 › dark theme › Panel states (25): an error is its own state, with the code, Try again and View in Logs (362ms)
  ✓  253 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:417:5 › dark theme › Preview (22): the media frame has the 8 px radius token on the raised surface (266ms)
  ✓  251 [chromium] › tests/e2e/preview/search.spec.ts:315:5 › light theme › Enter shows the results in the Drive list, asked as the chips and text make it (828ms)
  ✓  254 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:436:1 › the tabs are exactly File info, Description and Provenance, with no audit log tab (255ms)
  ✓  256 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:455:1 › the Provenance tab reads only its own routes and mounts without the other panels (343ms)
  ✓  255 [chromium] › tests/e2e/preview/search.spec.ts:385:5 › light theme › an operator the device cannot answer is refused and named (mockup 21) (537ms)
  ✓  257 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:471:1 › keyboard: arrows move across the three tabs and the activities toggle with Enter (391ms)
  ✓  258 [chromium] › tests/e2e/preview/search.spec.ts:464:5 › light theme › an operator that is not in the grammar is refused as an invalid request (mockup 53) (349ms)
  ✓  259 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:511:1 › a reconstructed activity is marked and its agent is shown as unrecorded (399ms)
  ✓  260 [chromium] › tests/e2e/preview/search.spec.ts:91:5 › dark theme › the field (mockup 20): size, border, placeholder and the widening on focus (495ms)
  ✓  261 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:540:1 › in-tab search filters by kind, operation and version, and Clear filter restores (371ms)
  ✓  263 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:559:1 › copy puts the whole value on the clipboard and announces it (405ms)
  ✓  262 [chromium] › tests/e2e/preview/search.spec.ts:125:5 › dark theme › the drop-down (mockup 20): regions, sections and constants (869ms)
  ✓  264 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:576:1 › View in Logs opens the Logs address filtered to the file and to an operation (410ms)
  ✓  265 [chromium] › tests/e2e/preview/search.spec.ts:296:5 › dark theme › the active suggestion row is on the raised surface and named for assistive technology (688ms)
  ✓  266 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:607:1 › JSON-LD saves the file's history and announces it; a failure is an alert (495ms)
  ✓  268 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:637:1 › a record that cannot be read is an alert inside its activity; Try again reads it (400ms)
  ✓  269 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:652:1 › an empty history is its own state (302ms)
  ✓  267 [chromium] › tests/e2e/preview/search.spec.ts:315:5 › dark theme › Enter shows the results in the Drive list, asked as the chips and text make it (820ms)
  ✓  270 [chromium] › tests/e2e/preview/versions-panel.spec.ts:79:5 › light theme › menu: the current version offers Download and Edit label, with 16 px icons in the icon colour (488ms)
  ✓  271 [chromium] › tests/e2e/preview/search.spec.ts:385:5 › dark theme › an operator the device cannot answer is refused and named (mockup 21) (484ms)
  ✓  273 [chromium] › tests/e2e/preview/search.spec.ts:464:5 › dark theme › an operator that is not in the grammar is refused as an invalid request (mockup 53) (304ms)
  ✓  272 [chromium] › tests/e2e/preview/versions-panel.spec.ts:111:5 › light theme › menu: a version offers no delete, expiry or thinning (449ms)
  ✓  274 [chromium] › tests/e2e/preview/search.spec.ts:487:1 › the sidebar filter shows its scope and count as chips and narrows only the current view (339ms)
  ✓  276 [chromium] › tests/e2e/preview/search.spec.ts:506:1 › Back and Forward bring the search and its chips back, and All files clears the bar (315ms)
  ✓  275 [chromium] › tests/e2e/preview/versions-panel.spec.ts:124:5 › light theme › Edit label: the dialog, one call with the head as revision, and the new label in the row (835ms)
  ✓  277 [chromium] › tests/e2e/preview/search.spec.ts:531:1 › a file chosen in the drop-down opens as a Drive row does (459ms)
  ✓  278 [chromium] › tests/e2e/preview/versions-panel.spec.ts:231:5 › light theme › Edit label: an unchanged label sends nothing, and a head moved meanwhile is refused in the dialog (608ms)
  ✓  279 [chromium] › tests/e2e/preview/search.spec.ts:540:1 › Clear all empties the field and runs no search (542ms)
  ✓  280 [chromium] › tests/e2e/preview/versions-panel.spec.ts:262:5 › light theme › Download this version: saves that version's file under the display name (376ms)
  ✓  281 [chromium] › tests/e2e/preview/search.spec.ts:553:1 › the Location chip limits the search to a collection (422ms)
  ✓  282 [chromium] › tests/e2e/preview/versions-panel.spec.ts:279:5 › light theme › Download this version: a version above the desktop cap is read in ranged 8 MiB reads and saved whole (779ms)
  ✓  283 [chromium] › tests/e2e/preview/search.spec.ts:569:1 › the live files wait for a pause in typing and a refusal there is not a console error of ours (618ms)
  ✓  284 [chromium] › tests/e2e/preview/versions-panel.spec.ts:301:5 › light theme › Download this version: a version a restore created is read through the ranged path too (817ms)
  ✓  285 [chromium] › tests/e2e/preview/versions-panel.spec.ts:325:5 › light theme › Download this version: a refused download shows a visible alert and saves nothing (374ms)
  ✓  286 [chromium] › tests/e2e/preview/versions-panel.spec.ts:356:5 › light theme › File info: the history size row follows the size, from the history-size route (219ms)
  ✓  287 [chromium] › tests/e2e/preview/versions-panel.spec.ts:79:5 › dark theme › menu: the current version offers Download and Edit label, with 16 px icons in the icon colour (406ms)
  ✓  288 [chromium] › tests/e2e/preview/versions-panel.spec.ts:111:5 › dark theme › menu: a version offers no delete, expiry or thinning (360ms)
  ✓  289 [chromium] › tests/e2e/preview/versions-panel.spec.ts:124:5 › dark theme › Edit label: the dialog, one call with the head as revision, and the new label in the row (705ms)
  ✓  290 [chromium] › tests/e2e/preview/versions-panel.spec.ts:231:5 › dark theme › Edit label: an unchanged label sends nothing, and a head moved meanwhile is refused in the dialog (527ms)
  ✓  291 [chromium] › tests/e2e/preview/versions-panel.spec.ts:262:5 › dark theme › Download this version: saves that version's file under the display name (354ms)
  ✓  292 [chromium] › tests/e2e/preview/versions-panel.spec.ts:279:5 › dark theme › Download this version: a version above the desktop cap is read in ranged 8 MiB reads and saved whole (672ms)
  ✓  293 [chromium] › tests/e2e/preview/versions-panel.spec.ts:301:5 › dark theme › Download this version: a version a restore created is read through the ranged path too (802ms)
  ✓  294 [chromium] › tests/e2e/preview/versions-panel.spec.ts:325:5 › dark theme › Download this version: a refused download shows a visible alert and saves nothing (382ms)
  ✓  295 [chromium] › tests/e2e/preview/versions-panel.spec.ts:356:5 › dark theme › File info: the history size row follows the size, from the history-size route (220ms)

  295 passed (1.5m)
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

The failing runs came first: the ImageSquid test and preview run 1 on `main`, and the new unit test of the fixture, which failed before `navigation-api.ts` changed. The test of the check on `replace` also failed before its code existed. TDD-ENFORCE: Not applicable to the flaky tests - only their reads change, and the failing runs above are the proof.

## Mocked Environment Variables

None. The preview and performance suites fake the host in the test process, as they did before. No credential, key or setting was invented.

## Hook

`bash scripts/pre-commit.sh` passed on each pushed head with the summary line below (the time differs from run to run). The run on the head commit of the pull request is quoted in the pull request description under "Hook".

```text
✅ All Pre-Commit Hooks Passed! Test scope: npm:apps/filesquid/ui
```

The requirements this task touches follow, each with its full title and the tests that cover it. UI-S-013 is the first section of this page.

## UI-S-035: Production-build browsing performance (Task UI-F3.1)

Covered by the performance suite (`playwright.performance.config.ts`, the 31 tests under `tests/performance/`, section 5), unchanged by this task, and by the virtualised-tree tests of `tests/e2e/preview/navigation-tree-window.spec.ts`. Feature: [`production_build_browsing_performance_NFR-002.feature`](../../tests/features/production_build_browsing_performance_NFR-002.feature).

## UI-S-017: The navigation tree MUST show its nodes in sections by kind (Pinned, Collections, Virtual collections, Folders), with the one Recently deleted entry of UI-S-002 as its final row

Covered by `tests/e2e/preview/navigation.spec.ts`, the "navigation tree as built" tests of `tests/e2e/preview/mockup-fidelity.spec.ts` and the sidebar test of `tests/e2e/preview/production-build.spec.ts`, which failed on `main` and pass with the fixture fixed. Feature: [`navigation_preferences_UI-S-017.feature`](../../tests/features/navigation_preferences_UI-S-017.feature).

## UI-S-005: A distribution's label table MUST define every key of the default table, and its token file every default token; a unit test MUST fail otherwise

Covered by `tests/unit/distribution-tables.test.ts` (in `npm test` here, unchanged) and by `tests/unit/theme.test.ts` in `apps/imagesquid` (section 3), which also carries ImageSquid's own vocabulary requirement (ImageSquid U-05, IS-S-004).

## API-S-021: Navigation listing

`GET /api/v1/navigation` lists one level of the navigation tree; a folder is listed only inside a collection and carries that collection's ID. The UI's side of it is covered by `tests/unit/navigation-contract.test.ts` (unchanged) and by `tests/unit/e2e-navigation-fixture.test.ts` (new), which holds the Playwright fixture to it.
