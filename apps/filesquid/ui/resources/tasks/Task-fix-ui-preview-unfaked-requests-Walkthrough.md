# Task fix-ui-preview-unfaked-requests Walkthrough

## UI-S-013: Playwright proofs against the production build with strict DOM assertions

A fix, not a plan row; no plan box is ticked. Requirements: [UI-S-013](../srs.md) (strict DOM, no console errors), [UI-S-035](../srs.md) (production-build browsing performance) and [UI-S-023](../srs.md) (client event delivery, the route both fakes now answer). Only test code changes; no product code, no budget, no strict-DOM excused line.

## Causes

Each failure was a request from the built page that reached a fake host, or the `vite preview` proxy, with no route behind it. Diagnostic runs (throwaway copies of the specs that logged every response of 400 or more and every console line, deleted afterwards) named each one.

1. **Performance suite, every page:** the Jobs button reads `GET /api/v1/jobs?kind=import&limit=100` at start (UI-1.2). The fake host of the performance suite ([`host.ts`](../../tests/performance/host.ts), UI-F3.1) predates that read, so its catch-all answered 404. The browser logs that 404 as a console error, and the page forwards its own warning ("FileSquid could not read the upload jobs") to `POST /api/v1/client-events` (UI-F2.16), which the catch-all also refused with 404.
2. **Performance suite, Large catalogue:** the Large catalogue's levels are longer than the 50 pages the view loads, so the view warns by design ("FileSquid showed the first 50 pages of a navigation level only"). The page forwards that warning to `POST /api/v1/client-events`, which got the catch-all's 404.
3. **Preview suite, "View in Logs opens…"** ([`provenance-panel.spec.ts`](../../tests/e2e/preview/provenance-panel.spec.ts)): the click opens the Logs view (UI-F2.16), which reads `GET /api/v1/admin/journal?order=desc&names=true&limit=50&file=<id>`, the oldest entry and `GET /api/v1/libraries/recent`. The spec faked none of these, so the preview proxy answered 502. The test ended right after its URL check, so it failed only when the 502 line arrived first.

## Changes

- [`host.ts`](../../tests/performance/host.ts): the shell routes answer `GET /api/v1/jobs` with an empty `JobPage` and acknowledge `POST /api/v1/client-events` as the host does (`acknowledged`, `journaled`, `principal`), like the preview suite's Logs fake. The catch-all still answers 404 to anything else and records it.
- [`provenance-panel.spec.ts`](../../tests/e2e/preview/provenance-panel.spec.ts): the test answers the Logs view's journal reads with an empty page and its library read with an empty list before it clicks. It now also asserts that the Logs view settles in its empty state and that its first journal read carries `file=<the file's ID>`.

TDD-ENFORCE: Not applicable - only test fakes change, and the failing tests are the proof. What the runs below show, and no more: causes 1 and 2 each fail one targeted run of an unchanged spec when their route is missing from `host.ts`; cause 3 fails only in a throwaway copy of the spec that waits 2 seconds before its last assertion, and the unchanged spec did not fail in this round's suite run.

## How the runs below were made

Every run on this page was made on 2026-12-11 on the branch with `origin/main` (`ef1e9a8`) merged in, one run at a time under the shared Playwright lock (`flock -w 5400 /dev/shm/filesquid-ui-playwright.lock <command>`), with `--trace off`. They replace the excerpts this walkthrough held before, whose raw files were not kept.

- **Browser.** The pinned Playwright (1.64.1) looks for Chromium build 1248, and this machine holds build 1243 (Chromium 158.0.8127.88). So no run used a suite's configuration file as it is: with it, every test stops at launch ("Executable doesn't exist"). Each run used a throwaway wrapper, `ui-preview-unfaked-requests-<suite>.config.ts` beside the suite's configuration, that imports it and only adds `launchOptions.executablePath` for the installed Chromium. The commands below are the ones that were run and name that wrapper. The wrappers were deleted afterwards and are not part of the change; on a machine that holds build 1248, the same command with `playwright.<suite>.config.ts` needs no wrapper. The wrapper for the performance suite (the preview one differs only in the import):

  ```ts
  import base from "./playwright.performance.config";

  const launchOptions = { executablePath: "/opt/pw-browsers/chromium" };

  export default {
    ...base,
    use: { ...base.use, launchOptions },
    projects: (base.projects ?? []).map((project) => ({
      ...project,
      use: { ...project.use, launchOptions },
    })),
  };
  ```
- **Web-server lines.** Playwright prefixes the output of `vite build` and `vite preview` with `[WebServer]`. In the preview suite nearly all of those lines are the proxy's `ECONNREFUSED 127.0.0.1:8083` report for a request that no fake answers and that strict-dom excuses (there is no host behind the preview server). Each block below is the whole output of its run with only the `[WebServer]` lines removed (`grep -v '^\[WebServer\]'`), and the number removed is stated under the block.
- **Paths.** The checkout's absolute path is written `<checkout>`. Nothing else in a block is edited. `/opt/pw-browsers/chromium` above is where this machine keeps its browser.

## Before: the performance suite without the `host.ts` change

Cause 1. `npx playwright test -c ui-preview-unfaked-requests-performance.config.ts tests/performance/00-control.perf.spec.ts --trace off`, with `host.ts` as it is on `origin/main` and every other file from this branch: 1 passed, 2 failed, on the 404 lines of cause 1.

````text
Running 3 tests using 1 worker

  ✓  1 [chromium] › tests/performance/00-control.perf.spec.ts:27:1 › the browser build is recorded with the machine (7ms)
  ✘  2 [chromium] › tests/performance/00-control.perf.spec.ts:35:1 › control: an idle page keeps 60 Hz, so the machine can judge the app (11.3s)
  ✘  3 [chromium] › tests/performance/00-control.perf.spec.ts:59:1 › control: the route round trip under every request of the harness (953ms)

Performance summary (milliseconds; frame rows are frame intervals)

```json
{
  "recorded": "2026-12-11T05:05:28.446Z",
  "host": "linux 6.18.44-fc-v1523",
  "cpu": "Intel(R) Xeon(R) Processor @ 2.30GHz",
  "cores": 4,
  "memoryGiB": 15.7,
  "freeMemoryGiB": 15,
  "loadBefore": [
    1.31,
    0.48,
    0.18
  ],
  "node": "v22.23.5",
  "note": "Headless Chromium in a container, loopback, fake host with no modelled latency; not the packaged macOS app.",
  "browser": "Chromium 158.0.8127.88 (headless, Playwright)",
  "loadAfter": [
    1.11,
    0.46,
    0.17
  ]
}
```

| measurement | n | warm-up | p50 | p90 | p95 | p99 | max | value | budget | verdict |
|---|---|---|---|---|---|---|---|---|---|---|
| control-idle-frames | 595 | 5 | 16.7 |  | 16.8 | 16.8 | 16.8 |  | 60 Hz, frame budget 16.7 ms (NFR-002); missed > 25.05 ms; at most 1% missed; at least 550 frames | pass |
| control-route-round-trip | 200 | 20 | 2.2 | 2.8 | 3.4 | 5.2 | 5.6 |  | reported; the floor under every request in this harness | reported |



  1) [chromium] › tests/performance/00-control.perf.spec.ts:35:1 › control: an idle page keeps 60 Hz, so the machine can judge the app

    Error: expect(received).toEqual(expected) // deep equality

    - Expected  - 1
    + Received  + 8

    - Array []
    + Array [
    +   "Failed to load resource: the server responded with a status of 404 (Not Found)",
    +   "Failed to load resource: the server responded with a status of 404 (Not Found)",
    +   "Failed to load resource: the server responded with a status of 404 (Not Found)",
    +   "Failed to load resource: the server responded with a status of 404 (Not Found)",
    +   "Failed to load resource: the server responded with a status of 404 (Not Found)",
    +   "Failed to load resource: the server responded with a status of 404 (Not Found)",
    + ]

      54 |   await publish(info, [record]);
      55 |   assertBudgets([record]);
    > 56 |   expect(errors).toEqual([]);
         |                  ^
      57 | });
      58 |
      59 | test("control: the route round trip under every request of the harness", async ({ page }, info) => {
        at <checkout>/apps/filesquid/ui/tests/performance/00-control.perf.spec.ts:56:18

    Error Context: tests/test-results/00-control.perf-control-an-0bcd9-e-machine-can-judge-the-app-chromium/error-context.md

  2) [chromium] › tests/performance/00-control.perf.spec.ts:59:1 › control: the route round trip under every request of the harness

    Error: expect(received).toEqual(expected) // deep equality

    - Expected  - 1
    + Received  + 5

    - Array []
    + Array [
    +   "Failed to load resource: the server responded with a status of 404 (Not Found)",
    +   "Failed to load resource: the server responded with a status of 404 (Not Found)",
    +   "Failed to load resource: the server responded with a status of 404 (Not Found)",
    + ]

      80 |   });
      81 |   await publish(info, [record]);
    > 82 |   expect(session.errors).toEqual([]);
         |                          ^
      83 |   expect(session.host.unserved).toEqual([]);
      84 | });
      85 |
        at <checkout>/apps/filesquid/ui/tests/performance/00-control.perf.spec.ts:82:26

    Error Context: tests/test-results/00-control.perf-control-th-278d0-very-request-of-the-harness-chromium/error-context.md

  2 failed
    [chromium] › tests/performance/00-control.perf.spec.ts:35:1 › control: an idle page keeps 60 Hz, so the machine can judge the app
    [chromium] › tests/performance/00-control.perf.spec.ts:59:1 › control: the route round trip under every request of the harness
  1 passed (22.2s)
````

Web-server lines left out of this block: 6.

Cause 2. `npx playwright test -c ui-preview-unfaked-requests-performance.config.ts tests/performance/40-resources.perf.spec.ts -g "the DOM holds a bounded window" --trace off`, with this branch's `host.ts` less its `client-events` route (the jobs route kept): the Medium catalogue passes and the Large catalogue fails on 404 lines.

````text
Running 2 tests using 1 worker

  ✓  1 [chromium] › tests/performance/40-resources.perf.spec.ts:34:3 › medium: the DOM holds a bounded window with every page loaded (3.7s)
  ✘  2 [chromium] › tests/performance/40-resources.perf.spec.ts:34:3 › large: the DOM holds a bounded window with every page loaded (5.5s)

Performance summary (milliseconds; frame rows are frame intervals)

```json
{
  "recorded": "2026-12-11T05:46:48.780Z",
  "host": "linux 6.18.44-fc-v1523",
  "cpu": "Intel(R) Xeon(R) Processor @ 2.30GHz",
  "cores": 4,
  "memoryGiB": 15.7,
  "freeMemoryGiB": 14.8,
  "loadBefore": [
    0.73,
    0.86,
    1.3
  ],
  "node": "v22.23.5",
  "note": "Headless Chromium in a container, loopback, fake host with no modelled latency; not the packaged macOS app.",
  "loadAfter": [
    0.86,
    0.88,
    1.3
  ]
}
```

| measurement | n | warm-up | p50 | p90 | p95 | p99 | max | value | budget | verdict |
|---|---|---|---|---|---|---|---|---|---|---|
| content-height-large | 1 | 0 |  |  |  |  |  | 484000 | UI-S-026: rows are 44 px tall; 11,000 rows (the footer counts them all) | pass |
| content-height-medium | 1 | 0 |  |  |  |  |  | 484000 | UI-S-026: rows are 44 px tall; 11,000 rows (the footer counts them all) | pass |
| dom-rows-large | 1 | 0 |  |  |  |  |  | 20 | NFR-003 bounded queues and caches: window rows + 2 x overscan of 5 | pass |
| dom-rows-medium | 1 | 0 |  |  |  |  |  | 20 | NFR-003 bounded queues and caches: window rows + 2 x overscan of 5 | pass |
| scroller-height-large | 1 | 0 |  |  |  |  |  | 654 | UI-S-025: the list scrolls inside the content area (window 900 px) | pass |
| scroller-height-medium | 1 | 0 |  |  |  |  |  | 654 | UI-S-025: the list scrolls inside the content area (window 900 px) | pass |



  1) [chromium] › tests/performance/40-resources.perf.spec.ts:34:3 › large: the DOM holds a bounded window with every page loaded

    Error: expect(received).toEqual(expected) // deep equality

    - Expected  - 1
    + Received  + 4

    - Array []
    + Array [
    +   "Failed to load resource: the server responded with a status of 404 (Not Found)",
    +   "Failed to load resource: the server responded with a status of 404 (Not Found)",
    + ]

       95 |     if (id === "large") expect(footer).toContain(limit);
       96 |     else expect(footer).not.toContain(limit);
    >  97 |     expect(session.errors).toEqual([]);
          |                            ^
       98 |     expect(host.unserved).toEqual([]);
       99 |   });
      100 | }
        at <checkout>/apps/filesquid/ui/tests/performance/40-resources.perf.spec.ts:97:28

    Error Context: tests/test-results/40-resources.perf-large-th-7fe3b-ndow-with-every-page-loaded-chromium/error-context.md

  1 failed
    [chromium] › tests/performance/40-resources.perf.spec.ts:34:3 › large: the DOM holds a bounded window with every page loaded
  1 passed (17.7s)
````

Web-server lines left out of this block: 6.

The first round of this fix reported that the whole suite failed 13 of 30 in that state. That run's output was not kept and the whole suite was not run again in that state, so the count is not offered as evidence; the one targeted run above is.

## Before and after: the provenance test

In the whole preview suite the test fails only when the 502 line arrives before the test ends. In this round's run of the suite with the spec as it is on `origin/main` the test passed (287 passed, 2 failed, both in other specs; see [Other failures](#other-failures-in-the-preview-suite)), so that run does not show the fault. A throwaway copy of the spec that waits 2 seconds before the test's last assertion (`await page.waitForTimeout(2000)` before `expect(errors).toEqual([])`, deleted afterwards) shows it every time.

`npx playwright test -c ui-preview-unfaked-requests-preview.config.ts <the copy> -g "View in Logs" --repeat-each=3 --workers=1 --trace off`, the copy made from the spec on `origin/main`: the test fails 3 of 3. (`-g` also matches the two "Panel states" tests, whose titles end in "View in Logs".)

````text
Running 9 tests using 1 worker

  ✓  1 [chromium] › tests/e2e/preview/ui-preview-unfaked-requests-wait.spec.ts:391:5 › light theme › Panel states (25): an error is its own state, with the code, Try again and View in Logs (491ms)
  ✓  2 [chromium] › tests/e2e/preview/ui-preview-unfaked-requests-wait.spec.ts:391:5 › dark theme › Panel states (25): an error is its own state, with the code, Try again and View in Logs (391ms)
  ✘  3 [chromium] › tests/e2e/preview/ui-preview-unfaked-requests-wait.spec.ts:568:1 › View in Logs opens the Logs address filtered to the file and to an operation (2.4s)
  ✓  4 [chromium] › tests/e2e/preview/ui-preview-unfaked-requests-wait.spec.ts:391:5 › light theme › Panel states (25): an error is its own state, with the code, Try again and View in Logs (440ms)
  ✓  5 [chromium] › tests/e2e/preview/ui-preview-unfaked-requests-wait.spec.ts:391:5 › dark theme › Panel states (25): an error is its own state, with the code, Try again and View in Logs (368ms)
  ✘  6 [chromium] › tests/e2e/preview/ui-preview-unfaked-requests-wait.spec.ts:568:1 › View in Logs opens the Logs address filtered to the file and to an operation (2.4s)
  ✓  7 [chromium] › tests/e2e/preview/ui-preview-unfaked-requests-wait.spec.ts:391:5 › light theme › Panel states (25): an error is its own state, with the code, Try again and View in Logs (470ms)
  ✓  8 [chromium] › tests/e2e/preview/ui-preview-unfaked-requests-wait.spec.ts:391:5 › dark theme › Panel states (25): an error is its own state, with the code, Try again and View in Logs (378ms)
  ✘  9 [chromium] › tests/e2e/preview/ui-preview-unfaked-requests-wait.spec.ts:568:1 › View in Logs opens the Logs address filtered to the file and to an operation (2.5s)


  1) [chromium] › tests/e2e/preview/ui-preview-unfaked-requests-wait.spec.ts:568:1 › View in Logs opens the Logs address filtered to the file and to an operation

    Error: expect(received).toEqual(expected) // deep equality

    - Expected  - 1
    + Received  + 3

    - Array []
    + Array [
    +   "Failed to load resource: the server responded with a status of 502 (Bad Gateway)",
    + ]

      582 |   await expect(page).toHaveURL(new RegExp(`#/logs\\?file=${FILE_ID}$`));
      583 |   await page.waitForTimeout(2000);
    > 584 |   expect(errors).toEqual([]);
          |                  ^
      585 | });
      586 |
      587 | test("JSON-LD saves the file's history and announces it; a failure is an alert", async ({
        at <checkout>/apps/filesquid/ui/tests/e2e/preview/ui-preview-unfaked-requests-wait.spec.ts:584:18

    Error Context: tests/test-results/ui-preview-unfaked-request-ed043-he-file-and-to-an-operation-chromium/error-context.md

  2) [chromium] › tests/e2e/preview/ui-preview-unfaked-requests-wait.spec.ts:568:1 › View in Logs opens the Logs address filtered to the file and to an operation

    Error: expect(received).toEqual(expected) // deep equality

    - Expected  - 1
    + Received  + 3

    - Array []
    + Array [
    +   "Failed to load resource: the server responded with a status of 502 (Bad Gateway)",
    + ]

      582 |   await expect(page).toHaveURL(new RegExp(`#/logs\\?file=${FILE_ID}$`));
      583 |   await page.waitForTimeout(2000);
    > 584 |   expect(errors).toEqual([]);
          |                  ^
      585 | });
      586 |
      587 | test("JSON-LD saves the file's history and announces it; a failure is an alert", async ({
        at <checkout>/apps/filesquid/ui/tests/e2e/preview/ui-preview-unfaked-requests-wait.spec.ts:584:18

    Error Context: tests/test-results/ui-preview-unfaked-request-ed043-he-file-and-to-an-operation-chromium-repeat1/error-context.md

  3) [chromium] › tests/e2e/preview/ui-preview-unfaked-requests-wait.spec.ts:568:1 › View in Logs opens the Logs address filtered to the file and to an operation

    Error: expect(received).toEqual(expected) // deep equality

    - Expected  - 1
    + Received  + 3

    - Array []
    + Array [
    +   "Failed to load resource: the server responded with a status of 502 (Bad Gateway)",
    + ]

      582 |   await expect(page).toHaveURL(new RegExp(`#/logs\\?file=${FILE_ID}$`));
      583 |   await page.waitForTimeout(2000);
    > 584 |   expect(errors).toEqual([]);
          |                  ^
      585 | });
      586 |
      587 | test("JSON-LD saves the file's history and announces it; a failure is an alert", async ({
        at <checkout>/apps/filesquid/ui/tests/e2e/preview/ui-preview-unfaked-requests-wait.spec.ts:584:18

    Error Context: tests/test-results/ui-preview-unfaked-request-ed043-he-file-and-to-an-operation-chromium-repeat2/error-context.md

  3 failed
    [chromium] › tests/e2e/preview/ui-preview-unfaked-requests-wait.spec.ts:568:1 › View in Logs opens the Logs address filtered to the file and to an operation
    [chromium] › tests/e2e/preview/ui-preview-unfaked-requests-wait.spec.ts:568:1 › View in Logs opens the Logs address filtered to the file and to an operation
    [chromium] › tests/e2e/preview/ui-preview-unfaked-requests-wait.spec.ts:568:1 › View in Logs opens the Logs address filtered to the file and to an operation
  6 passed (18.5s)
````

Web-server lines left out of this block: 1002.

The same command with the copy made from this branch's spec: 9 passed.

````text
Running 9 tests using 1 worker

  ✓  1 [chromium] › tests/e2e/preview/ui-preview-unfaked-requests-wait.spec.ts:391:5 › light theme › Panel states (25): an error is its own state, with the code, Try again and View in Logs (422ms)
  ✓  2 [chromium] › tests/e2e/preview/ui-preview-unfaked-requests-wait.spec.ts:391:5 › dark theme › Panel states (25): an error is its own state, with the code, Try again and View in Logs (345ms)
  ✓  3 [chromium] › tests/e2e/preview/ui-preview-unfaked-requests-wait.spec.ts:568:1 › View in Logs opens the Logs address filtered to the file and to an operation (2.4s)
  ✓  4 [chromium] › tests/e2e/preview/ui-preview-unfaked-requests-wait.spec.ts:391:5 › light theme › Panel states (25): an error is its own state, with the code, Try again and View in Logs (443ms)
  ✓  5 [chromium] › tests/e2e/preview/ui-preview-unfaked-requests-wait.spec.ts:391:5 › dark theme › Panel states (25): an error is its own state, with the code, Try again and View in Logs (341ms)
  ✓  6 [chromium] › tests/e2e/preview/ui-preview-unfaked-requests-wait.spec.ts:568:1 › View in Logs opens the Logs address filtered to the file and to an operation (2.4s)
  ✓  7 [chromium] › tests/e2e/preview/ui-preview-unfaked-requests-wait.spec.ts:391:5 › light theme › Panel states (25): an error is its own state, with the code, Try again and View in Logs (442ms)
  ✓  8 [chromium] › tests/e2e/preview/ui-preview-unfaked-requests-wait.spec.ts:391:5 › dark theme › Panel states (25): an error is its own state, with the code, Try again and View in Logs (379ms)
  ✓  9 [chromium] › tests/e2e/preview/ui-preview-unfaked-requests-wait.spec.ts:568:1 › View in Logs opens the Logs address filtered to the file and to an operation (2.5s)

  9 passed (18.2s)
````

Web-server lines left out of this block: 708.

## After: the whole preview suite

`npx playwright test -c ui-preview-unfaked-requests-preview.config.ts --trace off`: 287 passed, 2 failed. The provenance test (`provenance-panel.spec.ts:568`) passes, and no test fails on a console line. The two failures are computed-style assertions in tests this fix does not change; see [Other failures](#other-failures-in-the-preview-suite).

````text
Running 289 tests using 2 workers

  ✓    1 [chromium] › tests/e2e/preview/client-events.spec.ts:112:3 › delivery › sends a console warning as one event with a level, the fixed component, a code and an ID, no text (379ms)
  ✓    2 [chromium] › tests/e2e/preview/drive-view.spec.ts:89:5 › light theme › the list (mockup 05, UI-S-026): regions, columns and constants (712ms)
  ✓    4 [chromium] › tests/e2e/preview/drive-view.spec.ts:196:5 › light theme › sorting and folder placement are sent to the API and saved as preferences (288ms)
  ✓    5 [chromium] › tests/e2e/preview/drive-view.spec.ts:221:5 › light theme › the grid (mockup 06): tiles, Sort button and menu (421ms)
  ✓    6 [chromium] › tests/e2e/preview/drive-view.spec.ts:284:5 › light theme › selection (mockup 11): bulk bar, scope and the header checkbox (399ms)
  ✓    7 [chromium] › tests/e2e/preview/drive-view.spec.ts:330:5 › light theme › menus (mockup 10): the New menu and the item menu (392ms)
  ✓    3 [chromium] › tests/e2e/preview/client-events.spec.ts:135:3 › delivery › retries after a 429 no sooner than Retry-After, with the same events, each journaled once (3.1s)
  ✓    8 [chromium] › tests/e2e/preview/drive-view.spec.ts:368:5 › light theme › rename (mockups 14, 44): the dialog, its refusals and the write (1.3s)
  ✓   10 [chromium] › tests/e2e/preview/drive-view.spec.ts:438:5 › light theme › remove (mockup 14): the toast with the version and Undo (487ms)
  ✓   11 [chromium] › tests/e2e/preview/drive-view.spec.ts:471:5 › light theme › move or copy (mockup 13): the dialog, the destination tree and the honest refusal (491ms)
  ✓   12 [chromium] › tests/e2e/preview/drive-view.spec.ts:537:5 › light theme › Download as ZIP (mockup 12): the dialog, no save path, and the caps (389ms)
  ✓   13 [chromium] › tests/e2e/preview/drive-view.spec.ts:89:5 › dark theme › the list (mockup 05, UI-S-026): regions, columns and constants (451ms)
  ✓    9 [chromium] › tests/e2e/preview/client-events.spec.ts:158:5 › delivery › retries after a 401 with backoff from 1 s, never merging events (2.1s)
  ✓   14 [chromium] › tests/e2e/preview/drive-view.spec.ts:196:5 › dark theme › sorting and folder placement are sent to the API and saved as preferences (351ms)
  ✓   16 [chromium] › tests/e2e/preview/drive-view.spec.ts:221:5 › dark theme › the grid (mockup 06): tiles, Sort button and menu (387ms)
  ✓   17 [chromium] › tests/e2e/preview/drive-view.spec.ts:284:5 › dark theme › selection (mockup 11): bulk bar, scope and the header checkbox (371ms)
  ✓   18 [chromium] › tests/e2e/preview/drive-view.spec.ts:330:5 › dark theme › menus (mockup 10): the New menu and the item menu (492ms)
  ✓   15 [chromium] › tests/e2e/preview/client-events.spec.ts:158:5 › delivery › retries after a 403 with backoff from 1 s, never merging events (2.1s)
  ✓   19 [chromium] › tests/e2e/preview/drive-view.spec.ts:368:5 › dark theme › rename (mockups 14, 44): the dialog, its refusals and the write (1.3s)
  ✓   21 [chromium] › tests/e2e/preview/drive-view.spec.ts:438:5 › dark theme › remove (mockup 14): the toast with the version and Undo (441ms)
  ✓   22 [chromium] › tests/e2e/preview/drive-view.spec.ts:471:5 › dark theme › move or copy (mockup 13): the dialog, the destination tree and the honest refusal (488ms)
  ✓   20 [chromium] › tests/e2e/preview/client-events.spec.ts:158:5 › delivery › retries after a 503 with backoff from 1 s, never merging events (2.0s)
  ✓   23 [chromium] › tests/e2e/preview/drive-view.spec.ts:537:5 › dark theme › Download as ZIP (mockup 12): the dialog, no save path, and the caps (442ms)
  ✓   25 [chromium] › tests/e2e/preview/drive-view.spec.ts:573:1 › the loading state (mockup 33): placeholder rows and the footer line (2.0s)
  ✓   24 [chromium] › tests/e2e/preview/client-events.spec.ts:158:5 › delivery › retries after a network failure with backoff from 1 s, never merging events (2.1s)
  ✓   27 [chromium] › tests/e2e/preview/client-events.spec.ts:171:3 › delivery › splits a refused batch into single events, each delivered once as its own entry (336ms)
  ✓   28 [chromium] › tests/e2e/preview/client-events.spec.ts:189:3 › delivery › replaces an event the route refuses on its own with one client_event_refused event (294ms)
  ✓   29 [chromium] › tests/e2e/preview/client-events.spec.ts:242:3 › storage › writes each queued event through to IndexedDB as it is queued, before any page close (302ms)
  ✓   26 [chromium] › tests/e2e/preview/drive-view.spec.ts:593:1 › the storage block (UI-S-025) shows the bytes the open library keeps and the free space (1.1s)
  ✓   31 [chromium] › tests/e2e/preview/drive-view.spec.ts:608:1 › Recent (mockup 15) says the host does not serve it yet; the view stays under the shell (374ms)
  ✓   32 [chromium] › tests/e2e/preview/drive-view.spec.ts:622:1 › the sidebar filter narrows only the current view and is sent to the API (485ms)
  ✓   33 [chromium] › tests/e2e/preview/drive-view.spec.ts:634:1 › a failed view read shows the error state with Try again, which reads again (mockup 56) (336ms)
  ✓   34 [chromium] › tests/e2e/preview/drive-view.spec.ts:660:1 › the Browsing settings (mockup 32) save through the API and come back on a reload (447ms)
  ✓   35 [chromium] › tests/e2e/preview/drive-view.spec.ts:701:1 › the navigation choices on the device move to the API once and the key is removed (UI-S-017) (292ms)
  ✓   36 [chromium] › tests/e2e/preview/drive-view.spec.ts:727:1 › a host with no preference store keeps working and says so in Settings (219ms)
  ✓   37 [chromium] › tests/e2e/preview/file-browser.spec.ts:96:1 › the browser is a defined element and lists display names in the list layout from the label table (224ms)
  ✓   38 [chromium] › tests/e2e/preview/file-browser.spec.ts:140:1 › a file row shows size, type hint, modified date and version (248ms)
  ✓   39 [chromium] › tests/e2e/preview/file-browser.spec.ts:152:1 › computed token values are exact in the browser in light and dark (299ms)
  ✓   40 [chromium] › tests/e2e/preview/file-browser.spec.ts:175:1 › opening a folder updates the breadcrumb and the address, and Back returns (466ms)
  ✓   41 [chromium] › tests/e2e/preview/file-browser.spec.ts:196:1 › an image previews through a content handle that is used only as the media src (384ms)
  ✓   42 [chromium] › tests/e2e/preview/file-browser.spec.ts:231:1 › a handle that fails is replaced once; a second failure shows the error and mints no third (302ms)
  ✓   43 [chromium] › tests/e2e/preview/file-browser.spec.ts:247:1 › a video resumes at the same position and paused state after one new handle (462ms)
  ✓   44 [chromium] › tests/e2e/preview/file-browser.spec.ts:283:1 › audio plays natively and is named by the display name (312ms)
  ✓   45 [chromium] › tests/e2e/preview/file-browser.spec.ts:296:1 › text previews through one ranged read of the first 64 KiB and says it is cut (310ms)
  ✓   46 [chromium] › tests/e2e/preview/file-browser.spec.ts:312:1 › a format it cannot show says so and shows no viewer (320ms)
  ✓   47 [chromium] › tests/e2e/preview/file-browser.spec.ts:342:1 › the viewer steps through files, closes with Escape and returns focus to the row (306ms)
  ✓   48 [chromium] › tests/e2e/preview/file-browser.spec.ts:369:1 › an upload is one PUT of the client's facts that creates the file's own object (260ms)
  ✓   49 [chromium] › tests/e2e/preview/file-browser.spec.ts:403:1 › an upload inside a folder of the collection names that folder (292ms)
  ✓   50 [chromium] › tests/e2e/preview/file-browser.spec.ts:423:1 › where no collection is shown an upload is refused before any dialog or request, in light and dark (346ms)
  ✓   51 [chromium] › tests/e2e/preview/file-browser.spec.ts:472:1 › a rename posts to the renames route, never to moves, and shows the new display name (364ms)
  ✓   52 [chromium] › tests/e2e/preview/file-browser.spec.ts:501:1 › a refused rename shows the label for its reason and keeps the display name (255ms)
  ✓   53 [chromium] › tests/e2e/preview/file-browser.spec.ts:520:1 › writes are single calls: new folder, move, remove and Undo (508ms)
  ✓   54 [chromium] › tests/e2e/preview/file-browser.spec.ts:567:1 › a refused write shows the label for its reason and changes nothing (265ms)
  ✓   55 [chromium] › tests/e2e/preview/file-browser.spec.ts:582:1 › a long folder is virtualised, pages in on demand and stays keyboard reachable (370ms)
  ✓   56 [chromium] › tests/e2e/preview/file-browser.spec.ts:622:1 › the layout does not scroll sideways at 320 px, at 200 % text size, or both, in list and grid (254ms)
  ✓   57 [chromium] › tests/e2e/preview/file-browser.spec.ts:639:1 › motion stops under reduced motion and focus is the 2px --fs-focus-ring ring (262ms)
  ✓   58 [chromium] › tests/e2e/preview/file-browser.spec.ts:666:1 › a failed listing shows the error state with Try again, and retrying loads it (266ms)
  ✓   30 [chromium] › tests/e2e/preview/client-events.spec.ts:253:3 › storage › a full queue spills into IndexedDB and loses nothing (10.0s)
  ✘   59 [chromium] › tests/e2e/preview/file-panel.spec.ts:102:5 › light theme › File info (35): header, tab, filter, count, rows and footer (416ms)
  ✓   60 [chromium] › tests/e2e/preview/client-events.spec.ts:263:3 › storage › events persisted at page close are delivered, oldest first, on the next open (518ms)
  ✓   62 [chromium] › tests/e2e/preview/client-events.spec.ts:313:3 › the one gap › counts the events it could not keep when IndexedDB is unavailable, and sends it at page close (383ms)
  ✓   63 [chromium] › tests/e2e/preview/client-events.spec.ts:338:3 › the one gap › counts them too when IndexedDB refuses a write (339ms)
  ✓   61 [chromium] › tests/e2e/preview/file-panel.spec.ts:224:5 › light theme › Versions (26): Back, count, eyebrow, rows, Current, menu and note (875ms)
  ✓   65 [chromium] › tests/e2e/preview/file-panel.spec.ts:356:5 › light theme › restore (27): the dialog, one call with the label, and the new current version (722ms)
  ✓   64 [chromium] › tests/e2e/preview/first-use.spec.ts:78:5 › light theme › first use (57, UI-S-034): the dialog over the welcome screen, region by region (828ms)
  ✓   67 [chromium] › tests/e2e/preview/first-use.spec.ts:223:5 › light theme › first use creates the library with its name and then its first collection (471ms)
  ✓   66 [chromium] › tests/e2e/preview/file-panel.spec.ts:479:5 › light theme › panel states (25): loading, no match and error keep the header, tabs and filter (719ms)
  ✓   68 [chromium] › tests/e2e/preview/first-use.spec.ts:265:5 › light theme › a failure after the library exists keeps it and offers Try again for the collection (474ms)
  ✓   69 [chromium] › tests/e2e/preview/file-panel.spec.ts:556:5 › light theme › keyboard: the tab, the history button and the dialog keep focus where it belongs (513ms)
  ✓   70 [chromium] › tests/e2e/preview/first-use.spec.ts:294:5 › light theme › Cancel closes the first-use dialog without a request, and Create opens it again (285ms)
  ✓   72 [chromium] › tests/e2e/preview/first-use.spec.ts:309:5 › light theme › recent libraries (01, UI-S-027): name, opened time and free space, and a volume that cannot be read (366ms)
  ✓   71 [chromium] › tests/e2e/preview/file-panel.spec.ts:102:5 › dark theme › File info (35): header, tab, filter, count, rows and footer (566ms)
  ✓   73 [chromium] › tests/e2e/preview/first-use.spec.ts:387:5 › light theme › Open on a recent library that is open now goes to its page; one that is not runs the Open flow (384ms)
  ✓   75 [chromium] › tests/e2e/preview/first-use.spec.ts:404:5 › light theme › the library page (41, 09): the library's name, and Free space from its facts (238ms)
  ✓   76 [chromium] › tests/e2e/preview/first-use.spec.ts:438:5 › light theme › the library page says so when the volume cannot be read, with no figure (193ms)
  ✓   74 [chromium] › tests/e2e/preview/file-panel.spec.ts:224:5 › dark theme › Versions (26): Back, count, eyebrow, rows, Current, menu and note (763ms)
  ✓   77 [chromium] › tests/e2e/preview/first-use.spec.ts:449:5 › light theme › the rebuild job (04, UI-S-027): running, paused, resumed, cancelled (524ms)
  ✓   79 [chromium] › tests/e2e/preview/first-use.spec.ts:546:5 › light theme › the rebuild job finishes over the event channel and shows its report and errors (237ms)
  ✓   78 [chromium] › tests/e2e/preview/file-panel.spec.ts:356:5 › dark theme › restore (27): the dialog, one call with the label, and the new current version (786ms)
  ✓   80 [chromium] › tests/e2e/preview/first-use.spec.ts:618:5 › light theme › a library's own rebuild is followed inside the shell and finishes (374ms)
  ✓   81 [chromium] › tests/e2e/preview/file-panel.spec.ts:479:5 › dark theme › panel states (25): loading, no match and error keep the header, tabs and filter (616ms)
  ✓   83 [chromium] › tests/e2e/preview/file-panel.spec.ts:556:5 › dark theme › keyboard: the tab, the history button and the dialog keep focus where it belongs (501ms)
  ✓   82 [chromium] › tests/e2e/preview/first-use.spec.ts:78:5 › dark theme › first use (57, UI-S-034): the dialog over the welcome screen, region by region (962ms)
  ✓   84 [chromium] › tests/e2e/preview/host-indicator.spec.ts:96:1 › the indicator is a defined custom element in the shell header, named from the label table (205ms)
  ✓   86 [chromium] › tests/e2e/preview/host-indicator.spec.ts:110:1 › the desktop host says only you can read your files, and shows the not-enrolled state (234ms)
  ✓   85 [chromium] › tests/e2e/preview/first-use.spec.ts:223:5 › dark theme › first use creates the library with its name and then its first collection (417ms)
  ✓   87 [chromium] › tests/e2e/preview/host-indicator.spec.ts:124:1 › a server names its operator, who can read the files, and states the at-rest duty (209ms)
  ✓   89 [chromium] › tests/e2e/preview/host-indicator.spec.ts:137:1 › a server without an operator name uses the unnamed-operator label (208ms)
  ✓   88 [chromium] › tests/e2e/preview/first-use.spec.ts:265:5 › dark theme › a failure after the library exists keeps it and offers Try again for the collection (474ms)
  ✓   90 [chromium] › tests/e2e/preview/host-indicator.spec.ts:149:1 › the browser host says files are decrypted only in this browser (235ms)
  ✓   92 [chromium] › tests/e2e/preview/host-indicator.spec.ts:162:1 › enrolled backup and sync are shown apart from the host, as ciphertext only (227ms)
  ✓   91 [chromium] › tests/e2e/preview/first-use.spec.ts:294:5 › dark theme › Cancel closes the first-use dialog without a request, and Create opens it again (364ms)
  ✓   93 [chromium] › tests/e2e/preview/host-indicator.spec.ts:187:1 › a host.change event updates the indicator without a reload or another read (252ms)
  ✓   94 [chromium] › tests/e2e/preview/first-use.spec.ts:309:5 › dark theme › recent libraries (01, UI-S-027): name, opened time and free space, and a volume that cannot be read (360ms)
  ✓   95 [chromium] › tests/e2e/preview/host-indicator.spec.ts:209:1 › events.resync makes the indicator read the descriptor again (246ms)
  ✓   96 [chromium] › tests/e2e/preview/first-use.spec.ts:387:5 › dark theme › Open on a recent library that is open now goes to its page; one that is not runs the Open flow (421ms)
  ✓   98 [chromium] › tests/e2e/preview/first-use.spec.ts:404:5 › dark theme › the library page (41, 09): the library's name, and Free space from its facts (282ms)
  ✓   99 [chromium] › tests/e2e/preview/first-use.spec.ts:438:5 › dark theme › the library page says so when the volume cannot be read, with no figure (198ms)
  ✓   97 [chromium] › tests/e2e/preview/host-indicator.spec.ts:222:1 › loading shows no host until the descriptor arrives (1.0s)
  ✓  100 [chromium] › tests/e2e/preview/first-use.spec.ts:449:5 › dark theme › the rebuild job (04, UI-S-027): running, paused, resumed, cancelled (511ms)
  ✓  101 [chromium] › tests/e2e/preview/host-indicator.spec.ts:234:1 › a failed read shows the error state and never a guessed host, then Retry recovers (305ms)
  ✓  103 [chromium] › tests/e2e/preview/host-indicator.spec.ts:256:1 › the header shows a compact badge with the short host label, not the statement (249ms)
  ✓  102 [chromium] › tests/e2e/preview/first-use.spec.ts:546:5 › dark theme › the rebuild job finishes over the event channel and shows its report and errors (301ms)
  ✓  104 [chromium] › tests/e2e/preview/host-indicator.spec.ts:271:1 › Enter opens the popover with the full statement; Escape closes it and returns focus (345ms)
  ✓  105 [chromium] › tests/e2e/preview/first-use.spec.ts:618:5 › dark theme › a library's own rebuild is followed inside the shell and finishes (387ms)
  ✓  106 [chromium] › tests/e2e/preview/host-indicator.spec.ts:297:1 › Privacy settings opens the Settings page, whose Privacy section has the full statement (455ms)
  ✓  107 [chromium] › tests/e2e/preview/import.spec.ts:128:5 › light theme › destination step (mockup 52): regions, strings and constants, nothing sent before a destination (603ms)
  ✓  109 [chromium] › tests/e2e/preview/import.spec.ts:213:5 › light theme › choosing a folder in the tree enables the start control, which plans with the destination's IDs (453ms)
  ✓  108 [chromium] › tests/e2e/preview/host-indicator.spec.ts:333:1 › computed token values are exact in light and dark (UI-S-024, mockup 40) (729ms)
  ✓  111 [chromium] › tests/e2e/preview/host-indicator.spec.ts:378:1 › the badge is reachable by keyboard and has a visible focus outline (321ms)
  ✓  110 [chromium] › tests/e2e/preview/import.spec.ts:244:5 › light theme › opening from a collection's New menu starts with that collection chosen (423ms)
  ✓  112 [chromium] › tests/e2e/preview/library.spec.ts:61:1 › the start page offers create, open and recover in the active vocabulary (267ms)
  ✓  114 [chromium] › tests/e2e/preview/library.spec.ts:94:1 › (1) create asks for a folder, passes the location ID on and shows the library, with no path (280ms)
  ✓  115 [chromium] › tests/e2e/preview/library.spec.ts:126:1 › (1) open passes the location ID to the open route (244ms)
  ✓  116 [chromium] › tests/e2e/preview/library.spec.ts:140:1 › (1) recover opens the copy, starts its rebuild job expecting the opened revision and repairs nothing (223ms)
  ✓  117 [chromium] › tests/e2e/preview/library.spec.ts:167:1 › (1) copy asks for a destination and passes it as destination_location_id (241ms)
  ✓  118 [chromium] › tests/e2e/preview/library.spec.ts:194:1 › (1) copy of a library the host has not open sends the initial revision for the API to refuse (265ms)
  ✓  113 [chromium] › tests/e2e/preview/import.spec.ts:256:5 › light theme › planning is shown without a percentage, then the review (mockup 18): regions, strings and constants (1.7s)
  ✓  119 [chromium] › tests/e2e/preview/library.spec.ts:214:1 › (1) copy of a library the host does not know reads its facts, sends no copy and says so (305ms)
  ✓  121 [chromium] › tests/e2e/preview/library.spec.ts:230:1 › (2) a cancelled folder choice sends no library request and says nothing changed (286ms)
  ✓  120 [chromium] › tests/e2e/preview/import.spec.ts:348:5 › light theme › Cancel discards the plan and starts nothing; the review comes before any job (501ms)
  ✓  122 [chromium] › tests/e2e/preview/library.spec.ts:244:1 › (3) 503 unavailable is the unavailable state with its reason and a Retry, and the choices stay (377ms)
  ✓  123 [chromium] › tests/e2e/preview/import.spec.ts:367:5 › light theme › Upload starts the job, opens the Jobs panel (mockup 19) and the footer shows the progress (568ms)
  ✓  124 [chromium] › tests/e2e/preview/library.spec.ts:271:1 › (4) confirm sends the consent for exactly the named objects and shows each result (354ms)
  ✓  126 [chromium] › tests/e2e/preview/library.spec.ts:308:1 › (4) cancel and Escape send nothing and return focus to the opener (370ms)
  ✓  125 [chromium] › tests/e2e/preview/import.spec.ts:128:5 › dark theme › destination step (mockup 52): regions, strings and constants, nothing sent before a destination (553ms)
  ✓  127 [chromium] › tests/e2e/preview/library.spec.ts:331:1 › (4) a refused repair says nothing was changed and shows no result (334ms)
  ✓  128 [chromium] › tests/e2e/preview/import.spec.ts:213:5 › dark theme › choosing a folder in the tree enables the start control, which plans with the destination's IDs (535ms)
  ✓  129 [chromium] › tests/e2e/preview/library.spec.ts:346:1 › (5) the Monitor's W010 note links to the library's repair offer (284ms)
  ✓  130 [chromium] › tests/e2e/preview/import.spec.ts:244:5 › dark theme › opening from a collection's New menu starts with that collection chosen (408ms)
  ✓  131 [chromium] › tests/e2e/preview/library.spec.ts:399:1 › colours come from tokens in light and dark (563ms)
  ✓  133 [chromium] › tests/e2e/preview/logs-view.spec.ts:105:5 › light theme › Logs (38): head, filter row and chips match the mockup (377ms)
  ✓  134 [chromium] › tests/e2e/preview/logs-view.spec.ts:166:5 › light theme › Logs (38): the search field and the five chips (277ms)
  ✓  135 [chromium] › tests/e2e/preview/logs-view.spec.ts:207:5 › light theme › Logs (38): the table, its rows, outcome chips, journal-only tags and the selected row (351ms)
  ✓  136 [chromium] › tests/e2e/preview/logs-view.spec.ts:319:5 › light theme › Logs (38): the line under the rows, Load older and the footer (315ms)
  ✓  132 [chromium] › tests/e2e/preview/import.spec.ts:256:5 › dark theme › planning is shown without a percentage, then the review (mockup 18): regions, strings and constants (1.6s)
  ✓  138 [chromium] › tests/e2e/preview/import.spec.ts:348:5 › dark theme › Cancel discards the plan and starts nothing; the review comes before any job (501ms)
  ✓  137 [chromium] › tests/e2e/preview/logs-view.spec.ts:356:5 › light theme › Logs (38): the 360 px detail panel and its rows (617ms)
  ✓  139 [chromium] › tests/e2e/preview/import.spec.ts:367:5 › dark theme › Upload starts the job, opens the Jobs panel (mockup 19) and the footer shows the progress (518ms)
  ✓  140 [chromium] › tests/e2e/preview/logs-view.spec.ts:434:5 › light theme › Download logs (39): the dialog, scope, formats, note, file name and buttons (879ms)
  ✓  141 [chromium] › tests/e2e/preview/import.spec.ts:453:5 › light theme, Jobs panel and refusals › the Jobs panel (mockup 19): button, panel, blocks, chips, bars, controls, files and note (470ms)
  ✓  142 [chromium] › tests/e2e/preview/logs-view.spec.ts:105:5 › dark theme › Logs (38): head, filter row and chips match the mockup (425ms)
  ✓  143 [chromium] › tests/e2e/preview/import.spec.ts:578:5 › light theme, Jobs panel and refusals › Retry puts one failed file back, Retry failed puts the rest back, Pause and Resume go through the job routes (522ms)
  ✓  144 [chromium] › tests/e2e/preview/logs-view.spec.ts:166:5 › dark theme › Logs (38): the search field and the five chips (345ms)
  ✓  145 [chromium] › tests/e2e/preview/import.spec.ts:595:5 › light theme, Jobs panel and refusals › a pending job whose files ended with a failure is waiting for the owner: no bar, Retry failed and Cancel (DE-1.8) (381ms)
  ✓  146 [chromium] › tests/e2e/preview/logs-view.spec.ts:207:5 › dark theme › Logs (38): the table, its rows, outcome chips, journal-only tags and the selected row (453ms)
  ✓  148 [chromium] › tests/e2e/preview/logs-view.spec.ts:319:5 › dark theme › Logs (38): the line under the rows, Load older and the footer (388ms)
  ✓  147 [chromium] › tests/e2e/preview/import.spec.ts:627:5 › light theme, Jobs panel and refusals › refusals (mockup 48): collection_not_found for a 404 of the plan, path_suffix_exhausted for a file, each with Dismiss (698ms)
  ✓  150 [chromium] › tests/e2e/preview/import.spec.ts:667:5 › light theme, Jobs panel and refusals › a host that cannot name the collection yet refuses honestly and sends no plan request (434ms)
  ✓  149 [chromium] › tests/e2e/preview/logs-view.spec.ts:356:5 › dark theme › Logs (38): the 360 px detail panel and its rows (567ms)
  ✓  151 [chromium] › tests/e2e/preview/import.spec.ts:453:5 › dark theme, Jobs panel and refusals › the Jobs panel (mockup 19): button, panel, blocks, chips, bars, controls, files and note (500ms)
  ✓  152 [chromium] › tests/e2e/preview/logs-view.spec.ts:434:5 › dark theme › Download logs (39): the dialog, scope, formats, note, file name and buttons (846ms)
  ✓  153 [chromium] › tests/e2e/preview/import.spec.ts:578:5 › dark theme, Jobs panel and refusals › Retry puts one failed file back, Retry failed puts the rest back, Pause and Resume go through the job routes (482ms)
  ✓  154 [chromium] › tests/e2e/preview/logs-view.spec.ts:547:3 › behaviour › the sidebar shows Logs directly below Settings, current on the Logs view (335ms)
  ✓  155 [chromium] › tests/e2e/preview/import.spec.ts:595:5 › dark theme, Jobs panel and refusals › a pending job whose files ended with a failure is waiting for the owner: no bar, Retry failed and Cancel (DE-1.8) (360ms)
  ✓  156 [chromium] › tests/e2e/preview/logs-view.spec.ts:566:3 › behaviour › lists the journal newest first and says how many are shown (343ms)
  ✓  158 [chromium] › tests/e2e/preview/logs-view.spec.ts:579:3 › behaviour › pages: Load older adds the next page, with the cursor, until the end (367ms)
  ✓  157 [chromium] › tests/e2e/preview/import.spec.ts:627:5 › dark theme, Jobs panel and refusals › refusals (mockup 48): collection_not_found for a 404 of the plan, path_suffix_exhausted for a file, each with Dismiss (745ms)
  ✓  160 [chromium] › tests/e2e/preview/import.spec.ts:667:5 › dark theme, Jobs panel and refusals › a host that cannot name the collection yet refuses honestly and sends no plan request (454ms)
  ✓  161 [chromium] › tests/e2e/preview/import.spec.ts:689:1 › the plan of a smaller upload shows its own counts and disables Upload when nothing is new (368ms)
  ✓  159 [chromium] › tests/e2e/preview/logs-view.spec.ts:593:3 › behaviour › every filter narrows the list: range, library, operation, outcome and level (1.4s)
  ✓  163 [chromium] › tests/e2e/preview/logs-view.spec.ts:631:3 › behaviour › searches by operation, by object ID and by operation ID (404ms)
  ✓  164 [chromium] › tests/e2e/preview/logs-view.spec.ts:663:3 › behaviour › opens filtered from View in Logs: by file and by operation (226ms)
  ✓  162 [chromium] › tests/e2e/preview/metadata-panel.spec.ts:89:5 › light theme › Description (28): tab, filter, count, rows, chips, actions and Add property (1.2s)
  ✓  165 [chromium] › tests/e2e/preview/logs-view.spec.ts:687:3 › behaviour › the detail shows the entry and links View provenance and Show file to the file's panel (417ms)
  ✓  167 [chromium] › tests/e2e/preview/logs-view.spec.ts:709:3 › behaviour › a failed entry and a refusal are journal-only and offer no View provenance (483ms)
  ✓  168 [chromium] › tests/e2e/preview/logs-view.spec.ts:725:3 › behaviour › a live entry is counted and added when the chip is chosen (355ms)
  ✓  169 [chromium] › tests/e2e/preview/logs-view.spec.ts:749:3 › behaviour › downloads the filtered journal as JSON Lines, oldest first, with opaque ids only (337ms)
  ✓  166 [chromium] › tests/e2e/preview/metadata-panel.spec.ts:224:5 › light theme › Add property (29): the dialog, the groups in the add order, one set and the new row (1.6s)
  ✓  170 [chromium] › tests/e2e/preview/logs-view.spec.ts:778:3 › behaviour › downloads a time range as CSV with one header row, though the export took several requests (570ms)
  ✓  171 [chromium] › tests/e2e/preview/metadata-panel.spec.ts:379:5 › light theme › edit and remove (28): one PUT, one POST, the rows and the announcements (811ms)
  ✓  172 [chromium] › tests/e2e/preview/logs-view.spec.ts:813:3 › behaviour › shows a permission state with no entries for a caller who is not the owner (307ms)
  ✓  174 [chromium] › tests/e2e/preview/logs-view.spec.ts:830:3 › behaviour › shows the empty state for an empty journal (319ms)
  ✓  173 [chromium] › tests/e2e/preview/metadata-panel.spec.ts:435:5 › light theme › panel states (25): empty, loading, no match and error keep the header, tabs and filter (801ms)
  ✓  175 [chromium] › tests/e2e/preview/logs-view.spec.ts:838:3 › behaviour › shows no match with Clear filters, and the list returns when they are cleared (554ms)
  ✓  176 [chromium] › tests/e2e/preview/metadata-panel.spec.ts:503:5 › light theme › no match and keyboard: the filter, Escape in the dialog, and the focus ring (602ms)
  ✓  177 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:119:5 › light theme › the shell frame (UI-S-025): sidebar, header, footer, controls and strings (514ms)
  ✓  179 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:203:5 › light theme › the navigation tree as built (55, UI-S-017): eyebrows, 30 px rows, 16 px icons (370ms)
  ✓  180 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:241:5 › light theme › welcome (01, UI-S-027): title, lead, cards, privacy box and footer (469ms)
  ✓  181 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:297:5 › light theme › folder-choice unavailable (03) and the view states treatment (56) (368ms)
  ✓  178 [chromium] › tests/e2e/preview/metadata-panel.spec.ts:89:5 › dark theme › Description (28): tab, filter, count, rows, chips, actions and Add property (1.4s)
  ✓  182 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:332:5 › light theme › library page (41, UI-S-027): facts rows, actions and the W010 note (455ms)
  ✓  184 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:383:5 › light theme › repair consent (42) and results (43): dialog, scrim, chips and the refused box (383ms)
  ✓  185 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:428:5 › light theme › Monitor (31) and its OCFL validation section (54) (389ms)
  ✓  183 [chromium] › tests/e2e/preview/metadata-panel.spec.ts:224:5 › dark theme › Add property (29): the dialog, the groups in the add order, one set and the new row (1.4s)
  ✓  186 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:489:5 › light theme › host popover (40) and Settings (32): 372 px overlay, Appearance and About (357ms)
  ✓  188 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:119:5 › dark theme › the shell frame (UI-S-025): sidebar, header, footer, controls and strings (411ms)
  ✓  187 [chromium] › tests/e2e/preview/metadata-panel.spec.ts:379:5 › dark theme › edit and remove (28): one PUT, one POST, the rows and the announcements (790ms)
  ✓  189 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:203:5 › dark theme › the navigation tree as built (55, UI-S-017): eyebrows, 30 px rows, 16 px icons (388ms)
  ✓  191 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:241:5 › dark theme › welcome (01, UI-S-027): title, lead, cards, privacy box and footer (366ms)
  ✓  190 [chromium] › tests/e2e/preview/metadata-panel.spec.ts:435:5 › dark theme › panel states (25): empty, loading, no match and error keep the header, tabs and filter (759ms)
  ✓  192 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:297:5 › dark theme › folder-choice unavailable (03) and the view states treatment (56) (469ms)
  ✓  193 [chromium] › tests/e2e/preview/metadata-panel.spec.ts:503:5 › dark theme › no match and keyboard: the filter, Escape in the dialog, and the focus ring (637ms)
  ✓  194 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:332:5 › dark theme › library page (41, UI-S-027): facts rows, actions and the W010 note (452ms)
  ✓  195 [chromium] › tests/e2e/preview/monitor-by-role.spec.ts:124:5 › light theme › a caller the admin routes refuse sees no Monitor button and no Logs row (257ms)
  ✓  196 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:383:5 › dark theme › repair consent (42) and results (43): dialog, scrim, chips and the refused box (454ms)
  ✓  198 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:428:5 › dark theme › Monitor (31) and its OCFL validation section (54) (462ms)
  ✓  199 [chromium] › tests/e2e/preview/mockup-fidelity.spec.ts:489:5 › dark theme › host popover (40) and Settings (32): 372 px overlay, Appearance and About (288ms)
  ✓  200 [chromium] › tests/e2e/preview/navigation.spec.ts:65:1 › the live tree fills the shell's navigation slot, worded from the label table (198ms)
  ✓  201 [chromium] › tests/e2e/preview/navigation.spec.ts:86:1 › a level is read page by page through next_cursor until it is null (236ms)
  ✓  202 [chromium] › tests/e2e/preview/navigation.spec.ts:124:1 › a destination opens with a breadcrumb filled from ancestors (403ms)
  ✓  203 [chromium] › tests/e2e/preview/navigation.spec.ts:145:1 › a deep link to a destination shows its breadcrumb after a reload (289ms)
  ✓  204 [chromium] › tests/e2e/preview/navigation.spec.ts:157:1 › navigation.change reads only the named level again, without a reload (244ms)
  ✓  205 [chromium] › tests/e2e/preview/navigation.spec.ts:180:1 › a 503 shows the unavailable state with Retry, never an empty tree (261ms)
  ✓  206 [chromium] › tests/e2e/preview/navigation.spec.ts:197:1 › computed token values of the tree and breadcrumb are exact in light and dark (731ms)
  ✓  207 [chromium] › tests/e2e/preview/ocfl-findings.spec.ts:174:1 › (1) an E023 finding shows with its code beside the degraded health reason (231ms)
  ✓  208 [chromium] › tests/e2e/preview/ocfl-findings.spec.ts:200:1 › (2) the finding disappears after a clean revalidation's health.change, without a reload (386ms)
  ✓  209 [chromium] › tests/e2e/preview/ocfl-findings.spec.ts:220:1 › (3) a W010 warning is listed apart from errors and health stays ok (217ms)
  ✓  210 [chromium] › tests/e2e/preview/ocfl-findings.spec.ts:238:1 › (4) no location is rendered when the API withholds it (238ms)
  ✓  211 [chromium] › tests/e2e/preview/ocfl-findings.spec.ts:250:1 › (5) the last and next run times come from the findings route; Validate now starts a run (309ms)
  ✓  212 [chromium] › tests/e2e/preview/ocfl-findings.spec.ts:289:1 › error and warning codes take their colours from tokens in light and dark (247ms)
  ✓  213 [chromium] › tests/e2e/preview/preview-top-bar.spec.ts:164:5 › light theme › the top bar names the collection, the badge, the file and its place (22, UI-S-031) (381ms)
  ✓  214 [chromium] › tests/e2e/preview/preview-top-bar.spec.ts:216:5 › light theme › previous and next are 40 px round controls at the media's sides (22, UI-S-031) (352ms)
  ✓  197 [chromium] › tests/e2e/preview/monitor-by-role.spec.ts:140:5 › light theme › a direct visit to #/monitor shows stateDenied with no further admin call (6.3s)
  ✓  215 [chromium] › tests/e2e/preview/preview-top-bar.spec.ts:242:5 › light theme › the media is fitted in its 8 px frame and the chip states the scale (22, UI-S-031) (414ms)
  ✓  216 [chromium] › tests/e2e/preview/monitor-by-role.spec.ts:166:5 › light theme › the owner sees the Monitor button and the dashboard as before (405ms)
  ✓  217 [chromium] › tests/e2e/preview/preview-top-bar.spec.ts:278:5 › light theme › while the full-size image loads the chip says so with its progress bar (22, UI-S-031) (444ms)
  ✓  218 [chromium] › tests/e2e/preview/monitor-by-role.spec.ts:124:5 › dark theme › a caller the admin routes refuse sees no Monitor button and no Logs row (261ms)
  ✓  219 [chromium] › tests/e2e/preview/preview-top-bar.spec.ts:164:5 › dark theme › the top bar names the collection, the badge, the file and its place (22, UI-S-031) (600ms)
  ✓  221 [chromium] › tests/e2e/preview/preview-top-bar.spec.ts:216:5 › dark theme › previous and next are 40 px round controls at the media's sides (22, UI-S-031) (323ms)
  ✓  222 [chromium] › tests/e2e/preview/preview-top-bar.spec.ts:242:5 › dark theme › the media is fitted in its 8 px frame and the chip states the scale (22, UI-S-031) (338ms)
  ✓  223 [chromium] › tests/e2e/preview/preview-top-bar.spec.ts:278:5 › dark theme › while the full-size image loads the chip says so with its progress bar (22, UI-S-031) (293ms)
  ✓  224 [chromium] › tests/e2e/preview/preview-top-bar.spec.ts:313:1 › next and previous step through the collection and keep the bar (395ms)
  ✓  225 [chromium] › tests/e2e/preview/preview-top-bar.spec.ts:334:1 › a location that names no collection shows none, never a guessed one (266ms)
  ✓  226 [chromium] › tests/e2e/preview/preview-top-bar.spec.ts:343:1 › content that cannot be read keeps the bar and shows the error within 2,000 ms (322ms)
  ✓  227 [chromium] › tests/e2e/preview/production-build.spec.ts:65:1 › the built page is static, mounts the shell and defines every custom element (167ms)
  ✓  228 [chromium] › tests/e2e/preview/production-build.spec.ts:82:1 › sidebar, header and Settings words come from the active label table (UI-S-025, UI-S-033) (276ms)
  ✓  229 [chromium] › tests/e2e/preview/production-build.spec.ts:126:1 › computed token values are exact in light and dark (UI-S-024, CA-1) (189ms)
  ✓  230 [chromium] › tests/e2e/preview/production-build.spec.ts:148:1 › a refused health call shows the unavailable alert in Settings, About, not a console error (179ms)
  ✓  231 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:127:5 › light theme › File info (35): the import facts rows, the technical group and the footer (284ms)
  ✓  232 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:187:5 › light theme › File info (24): a format with nothing to read says so (257ms)
  ✓  233 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:200:5 › light theme › Provenance (36): the newest activity expanded, the timeline and the footer (594ms)
  ✓  234 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:334:5 › light theme › Panel states (25): loading, no match and error keep the header, tabs and filter (423ms)
  ✓  235 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:391:5 › light theme › Panel states (25): an error is its own state, with the code, Try again and View in Logs (404ms)
  ✓  236 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:417:5 › light theme › Preview (22): the media frame has the 8 px radius token on the raised surface (264ms)
  ✓  237 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:127:5 › dark theme › File info (35): the import facts rows, the technical group and the footer (300ms)
  ✓  238 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:187:5 › dark theme › File info (24): a format with nothing to read says so (283ms)
  ✓  220 [chromium] › tests/e2e/preview/monitor-by-role.spec.ts:140:5 › dark theme › a direct visit to #/monitor shows stateDenied with no further admin call (6.3s)
  ✓  240 [chromium] › tests/e2e/preview/monitor-by-role.spec.ts:166:5 › dark theme › the owner sees the Monitor button and the dashboard as before (356ms)
  ✓  239 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:200:5 › dark theme › Provenance (36): the newest activity expanded, the timeline and the footer (642ms)
  ✓  241 [chromium] › tests/e2e/preview/search.spec.ts:91:5 › light theme › the field (mockup 20): size, border, placeholder and the widening on focus (577ms)
  ✓  242 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:334:5 › dark theme › Panel states (25): loading, no match and error keep the header, tabs and filter (561ms)
  ✓  244 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:391:5 › dark theme › Panel states (25): an error is its own state, with the code, Try again and View in Logs (447ms)
  ✓  245 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:417:5 › dark theme › Preview (22): the media frame has the 8 px radius token on the raised surface (286ms)
  ✓  243 [chromium] › tests/e2e/preview/search.spec.ts:122:5 › light theme › the drop-down (mockup 20): regions, sections and constants (993ms)
  ✓  246 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:436:1 › the tabs are exactly File info, Description and Provenance, with no audit log tab (362ms)
  ✓  248 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:455:1 › the Provenance tab reads only its own routes and mounts without the other panels (364ms)
  ✓  247 [chromium] › tests/e2e/preview/search.spec.ts:293:5 › light theme › the active suggestion row is on the raised surface and named for assistive technology (822ms)
  ✘  249 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:471:1 › keyboard: arrows move across the three tabs and the activities toggle with Enter (379ms)
  ✓  250 [chromium] › tests/e2e/preview/search.spec.ts:312:5 › light theme › Enter shows the results in the Drive list, asked as the chips and text make it (903ms)
  ✓  251 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:503:1 › a reconstructed activity is marked and its agent is shown as unrecorded (529ms)
  ✓  252 [chromium] › tests/e2e/preview/search.spec.ts:382:5 › light theme › an operator the device cannot answer is refused and named (mockup 21) (649ms)
  ✓  253 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:532:1 › in-tab search filters by kind, operation and version, and Clear filter restores (510ms)
  ✓  254 [chromium] › tests/e2e/preview/search.spec.ts:461:5 › light theme › an operator that is not in the grammar is refused as an invalid request (mockup 53) (382ms)
  ✓  255 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:551:1 › copy puts the whole value on the clipboard and announces it (603ms)
  ✓  256 [chromium] › tests/e2e/preview/search.spec.ts:91:5 › dark theme › the field (mockup 20): size, border, placeholder and the widening on focus (576ms)
  ✓  257 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:568:1 › View in Logs opens the Logs address filtered to the file and to an operation (491ms)
  ✓  259 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:599:1 › JSON-LD saves the file's history and announces it; a failure is an alert (635ms)
  ✓  258 [chromium] › tests/e2e/preview/search.spec.ts:122:5 › dark theme › the drop-down (mockup 20): regions, sections and constants (975ms)
  ✓  260 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:629:1 › a record that cannot be read is an alert inside its activity; Try again reads it (510ms)
  ✓  262 [chromium] › tests/e2e/preview/provenance-panel.spec.ts:644:1 › an empty history is its own state (450ms)
  ✓  261 [chromium] › tests/e2e/preview/search.spec.ts:293:5 › dark theme › the active suggestion row is on the raised surface and named for assistive technology (903ms)
  ✓  263 [chromium] › tests/e2e/preview/versions-panel.spec.ts:79:5 › light theme › menu: the current version offers Download and Edit label, with 16 px icons in the icon colour (636ms)
  ✓  264 [chromium] › tests/e2e/preview/search.spec.ts:312:5 › dark theme › Enter shows the results in the Drive list, asked as the chips and text make it (1.0s)
  ✓  265 [chromium] › tests/e2e/preview/versions-panel.spec.ts:111:5 › light theme › menu: a version offers no delete, expiry or thinning (585ms)
  ✓  266 [chromium] › tests/e2e/preview/search.spec.ts:382:5 › dark theme › an operator the device cannot answer is refused and named (mockup 21) (714ms)
  ✓  268 [chromium] › tests/e2e/preview/search.spec.ts:461:5 › dark theme › an operator that is not in the grammar is refused as an invalid request (mockup 53) (428ms)
  ✓  267 [chromium] › tests/e2e/preview/versions-panel.spec.ts:124:5 › light theme › Edit label: the dialog, one call with the head as revision, and the new label in the row (1.1s)
  ✓  269 [chromium] › tests/e2e/preview/search.spec.ts:484:1 › the sidebar filter shows its scope and count as chips and narrows only the current view (442ms)
  ✓  270 [chromium] › tests/e2e/preview/versions-panel.spec.ts:231:5 › light theme › Edit label: an unchanged label sends nothing, and a head moved meanwhile is refused in the dialog (789ms)
  ✓  271 [chromium] › tests/e2e/preview/search.spec.ts:503:1 › Back and Forward bring the search and its chips back, and All files clears the bar (467ms)
  ✓  272 [chromium] › tests/e2e/preview/versions-panel.spec.ts:262:5 › light theme › Download this version: saves that version's file under the display name (568ms)
  ✓  273 [chromium] › tests/e2e/preview/search.spec.ts:528:1 › a file chosen in the drop-down opens as a Drive row does (673ms)
  ✓  275 [chromium] › tests/e2e/preview/search.spec.ts:537:1 › Clear all empties the field and runs no search (655ms)
  ✓  274 [chromium] › tests/e2e/preview/versions-panel.spec.ts:279:5 › light theme › Download this version: a version above the desktop cap is read in ranged 8 MiB reads and saved whole (965ms)
  ✓  276 [chromium] › tests/e2e/preview/search.spec.ts:550:1 › the Location chip limits the search to a collection (551ms)
  ✓  278 [chromium] › tests/e2e/preview/search.spec.ts:566:1 › the live files wait for a pause in typing and a refusal there is not a console error of ours (674ms)
  ✓  277 [chromium] › tests/e2e/preview/versions-panel.spec.ts:301:5 › light theme › Download this version: a version a restore created is read through the ranged path too (1.1s)
  ✓  279 [chromium] › tests/e2e/preview/versions-panel.spec.ts:325:5 › light theme › Download this version: a refused download shows a visible alert and saves nothing (443ms)
  ✓  280 [chromium] › tests/e2e/preview/versions-panel.spec.ts:356:5 › light theme › File info: the history size row follows the size, from the history-size route (321ms)
  ✓  281 [chromium] › tests/e2e/preview/versions-panel.spec.ts:79:5 › dark theme › menu: the current version offers Download and Edit label, with 16 px icons in the icon colour (493ms)
  ✓  282 [chromium] › tests/e2e/preview/versions-panel.spec.ts:111:5 › dark theme › menu: a version offers no delete, expiry or thinning (491ms)
  ✓  283 [chromium] › tests/e2e/preview/versions-panel.spec.ts:124:5 › dark theme › Edit label: the dialog, one call with the head as revision, and the new label in the row (934ms)
  ✓  284 [chromium] › tests/e2e/preview/versions-panel.spec.ts:231:5 › dark theme › Edit label: an unchanged label sends nothing, and a head moved meanwhile is refused in the dialog (656ms)
  ✓  285 [chromium] › tests/e2e/preview/versions-panel.spec.ts:262:5 › dark theme › Download this version: saves that version's file under the display name (432ms)
  ✓  286 [chromium] › tests/e2e/preview/versions-panel.spec.ts:279:5 › dark theme › Download this version: a version above the desktop cap is read in ranged 8 MiB reads and saved whole (801ms)
  ✓  287 [chromium] › tests/e2e/preview/versions-panel.spec.ts:301:5 › dark theme › Download this version: a version a restore created is read through the ranged path too (995ms)
  ✓  288 [chromium] › tests/e2e/preview/versions-panel.spec.ts:325:5 › dark theme › Download this version: a refused download shows a visible alert and saves nothing (490ms)
  ✓  289 [chromium] › tests/e2e/preview/versions-panel.spec.ts:356:5 › dark theme › File info: the history size row follows the size, from the history-size route (350ms)


  1) [chromium] › tests/e2e/preview/file-panel.spec.ts:102:5 › light theme › File info (35): header, tab, filter, count, rows and footer

    Error: expect(received).toMatchObject(expected)

    - Expected  - 1
    + Received  + 1

      Object {
        "background": "rgb(255, 255, 255)",
    -   "borderColour": "rgb(142, 142, 142)",
    +   "borderColour": "rgb(148, 148, 148)",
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
        at <checkout>/apps/filesquid/ui/tests/e2e/preview/file-panel.spec.ts:145:59

    Error Context: tests/test-results/file-panel-light-theme-Fil-1cbfc-ilter-count-rows-and-footer-chromium/error-context.md

  2) [chromium] › tests/e2e/preview/provenance-panel.spec.ts:471:1 › keyboard: arrows move across the three tabs and the activities toggle with Enter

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

      497 |     return { width: css.outlineWidth, style: css.outlineStyle, offset: css.outlineOffset };
      498 |   });
    > 499 |   expect(ring).toEqual({ width: "2px", style: "solid", offset: "2px" });
          |                ^
      500 |   expect(errors).toEqual([]);
      501 | });
      502 |
        at <checkout>/apps/filesquid/ui/tests/e2e/preview/provenance-panel.spec.ts:499:16

    Error Context: tests/test-results/provenance-panel-keyboard--02858-ctivities-toggle-with-Enter-chromium/error-context.md

  2 failed
    [chromium] › tests/e2e/preview/file-panel.spec.ts:102:5 › light theme › File info (35): header, tab, filter, count, rows and footer
    [chromium] › tests/e2e/preview/provenance-panel.spec.ts:471:1 › keyboard: arrows move across the three tabs and the activities toggle with Enter
  287 passed (1.6m)
````

Web-server lines left out of this block: 12624.

### Other failures in the preview suite

The preview suite did not pass in any of this round's five runs, and the failing tests differ from run to run. Each failure is a computed-style assertion (a border colour a few units from its token value, or a focus ring read as empty), none is a console line, and none is in the test this fix changes. The first row is the run without this fix's spec change, so the failures do not come from it.

| Run | Spec under test | Workers | Browser binary | Result | Failed tests |
|---|---|---|---|---|---|
| 1 | `origin/main` | 2 | Chromium 1243 | 287 passed, 2 failed | `file-panel.spec.ts:102` (light), `metadata-panel.spec.ts:89` (light) |
| 2 (the block above) | this branch | 2 | Chromium 1243 | 287 passed, 2 failed | `file-panel.spec.ts:102` (light), `provenance-panel.spec.ts:471` |
| 3 | this branch | 2 | Chromium 1243 headless shell | 288 passed, 1 failed | `file-panel.spec.ts:102` (dark) |
| 4 | this branch | 2 | Chromium 1243 headless shell | 288 passed, 1 failed | `provenance-panel.spec.ts:471` |
| 5 | this branch | 1 | Chromium 1243 | 286 passed, 3 failed | `file-panel.spec.ts:102` (light and dark), `first-use.spec.ts:78` (dark) |

`file-panel.spec.ts` and `metadata-panel.spec.ts` run alone passed 20 of 20 with either binary. The cause was not investigated further: these tests are outside this fix, and the runs used a browser build older than the one the pinned Playwright expects. They are reported to the owner, not fixed here.

## After: the whole performance suite

`npx playwright test -c ui-preview-unfaked-requests-performance.config.ts --trace off` (the tests `npm run test:perf` runs, without its `pretest:perf` clean-up of earlier results), all 30 tests, both `70-load` background-work tests included: 27 passed, 3 failed. No test fails on a console line or an unserved request any more (the output holds no 404 line), which is what this fix is for. The three failures have other causes, described under the block.

````text
Running 30 tests using 1 worker

  ✓   1 [chromium] › tests/performance/00-control.perf.spec.ts:27:1 › the browser build is recorded with the machine (5ms)
  ✓   2 [chromium] › tests/performance/00-control.perf.spec.ts:35:1 › control: an idle page keeps 60 Hz, so the machine can judge the app (10.8s)
  ✓   3 [chromium] › tests/performance/00-control.perf.spec.ts:59:1 › control: the route round trip under every request of the harness (953ms)
  ✓   4 [chromium] › tests/performance/10-cold-start.perf.spec.ts:29:3 › first useful folder view, small catalog, cold (NFR-002 <= 3 s) (5.2s)
  ✓   5 [chromium] › tests/performance/10-cold-start.perf.spec.ts:29:3 › first useful folder view, medium catalog, cold (NFR-002 <= 3 s) (4.9s)
  ✓   6 [chromium] › tests/performance/10-cold-start.perf.spec.ts:29:3 › first useful folder view, large catalog, cold (NFR-002 <= 3 s) (4.9s)
  ✓   7 [chromium] › tests/performance/10-cold-start.perf.spec.ts:91:1 › a traced cold load of the Large catalog is recorded as evidence (375ms)
  ✓   8 [chromium] › tests/performance/20-browse.perf.spec.ts:70:3 › warm browse, Large catalog › selecting a row and moving with the keyboard (29.1s)
  ✓   9 [chromium] › tests/performance/20-browse.perf.spec.ts:85:3 › warm browse, Large catalog › sorting and switching the layout (31.6s)
  ✘  10 [chromium] › tests/performance/20-browse.perf.spec.ts:104:3 › warm browse, Large catalog › opening folders and going back (cache miss every time) (47.1s)
  ✓  11 [chromium] › tests/performance/20-browse.perf.spec.ts:133:3 › warm browse, Large catalog › narrowing with the sidebar filter (21.6s)
  ✓  12 [chromium] › tests/performance/30-scroll.perf.spec.ts:31:3 › list: frames while scrolling stay inside the 60 Hz limits (35.4s)
  ✓  13 [chromium] › tests/performance/30-scroll.perf.spec.ts:31:3 › grid: frames while scrolling stay inside the 60 Hz limits (35.5s)
  ✓  14 [chromium] › tests/performance/40-resources.perf.spec.ts:34:3 › medium: the DOM holds a bounded window with every page loaded (3.6s)
  ✓  15 [chromium] › tests/performance/40-resources.perf.spec.ts:34:3 › large: the DOM holds a bounded window with every page loaded (3.8s)
  ✓  16 [chromium] › tests/performance/40-resources.perf.spec.ts:102:1 › heap growth after warm-up stays within 10% over 600 mixed interactions (1.5m)
  ✓  17 [chromium] › tests/performance/50-preview.perf.spec.ts:149:1 › a prepared display-size image paints at p95 <= 100 ms, over every image of the folder (24.1s)
  ✓  18 [chromium] › tests/performance/50-preview.perf.spec.ts:177:1 › a 12-megapixel original: first useful equals final, within 2 s warm (21.7s)
  ✓  19 [chromium] › tests/performance/50-preview.perf.spec.ts:205:1 › text reads one ranged request of at most 64 KiB, painted at p95 <= 100 ms (21.3s)
  ✓  20 [chromium] › tests/performance/50-preview.perf.spec.ts:255:3 › cold: the first small preview after load, in a new context (20) (6.4s)
  ✓  21 [chromium] › tests/performance/50-preview.perf.spec.ts:255:3 › cold: the first large preview after load, in a new context (20) (6.0s)
  ✓  22 [chromium] › tests/performance/50-preview.perf.spec.ts:320:1 › content that cannot be read shows the error state within 2 s, never a spinner (3.3s)
  ✓  23 [chromium] › tests/performance/60-search.perf.spec.ts:26:1 › search: query feedback, live files and completed results over 120 measured queries (3.0m)
  ✘  24 [chromium] › tests/performance/70-load.perf.spec.ts:46:1 › background work: select and open-folder keep their budgets while events stream in (5.8m)
  ✘  25 [chromium] › tests/performance/70-load.perf.spec.ts:87:1 › background work: opening folders under the same stream (1.9m)
  ✓  26 [chromium] › tests/performance/70-load.perf.spec.ts:128:1 › resource pressure: select, sort and open-folder at 4x CPU slowdown are reported (2.9m)
  ✓  27 [chromium] › tests/performance/80-composition.perf.spec.ts:43:5 › light theme › the shell and the list of mockup 05 hold with the Large catalog loaded (1.4s)
  ✓  28 [chromium] › tests/performance/80-composition.perf.spec.ts:118:5 › light theme › the preview with its file panel (mockups 22 and 35) as built, over generated images (3.4s)
  ✓  29 [chromium] › tests/performance/80-composition.perf.spec.ts:43:5 › dark theme › the shell and the list of mockup 05 hold with the Large catalog loaded (1.3s)
  ✓  30 [chromium] › tests/performance/80-composition.perf.spec.ts:118:5 › dark theme › the preview with its file panel (mockups 22 and 35) as built, over generated images (398ms)

Performance summary (milliseconds; frame rows are frame intervals)

```json
{
  "recorded": "2026-12-11T05:17:18.352Z",
  "host": "linux 6.18.44-fc-v1523",
  "cpu": "Intel(R) Xeon(R) Processor @ 2.30GHz",
  "cores": 4,
  "memoryGiB": 15.7,
  "freeMemoryGiB": 14.9,
  "loadBefore": [
    1.96,
    2.86,
    1.85
  ],
  "node": "v22.23.5",
  "note": "Headless Chromium in a container, loopback, fake host with no modelled latency; not the packaged macOS app.",
  "browser": "Chromium 158.0.8127.88 (headless, Playwright)",
  "loadAfter": [
    2.6,
    1.86,
    1.64
  ]
}
```

| measurement | n | warm-up | p50 | p90 | p95 | p99 | max | value | budget | verdict |
|---|---|---|---|---|---|---|---|---|---|---|
| cold-first-useful-large | 20 | 0 | 136.1 | 153.1 | 163.9 | 172.4 | 172.4 |  | NFR-002 first useful local viewport <= 3 s | pass |
| cold-first-useful-medium | 20 | 0 | 137.1 | 150 | 154.9 | 156.3 | 156.3 |  | NFR-002 first useful local viewport <= 3 s | pass |
| cold-first-useful-small | 20 | 0 | 148 | 162 | 164 | 190.3 | 190.3 |  | NFR-002 first useful local viewport <= 3 s | pass |
| content-height-large | 1 | 0 |  |  |  |  |  | 484000 | UI-S-026: rows are 44 px tall; 11,000 rows (the footer counts them all) | pass |
| content-height-medium | 1 | 0 |  |  |  |  |  | 484000 | UI-S-026: rows are 44 px tall; 11,000 rows (the footer counts them all) | pass |
| control-idle-frames | 595 | 5 | 16.7 |  | 16.7 | 16.8 | 16.8 |  | 60 Hz, frame budget 16.7 ms (NFR-002); missed > 25.05 ms; at most 1% missed; at least 550 frames | pass |
| control-route-round-trip | 200 | 20 | 2.4 | 3.4 | 4.2 | 6.2 | 8 |  | reported; the floor under every request in this harness | reported |
| dom-rows-large | 1 | 0 |  |  |  |  |  | 20 | NFR-003 bounded queues and caches: window rows + 2 x overscan of 5 | pass |
| dom-rows-medium | 1 | 0 |  |  |  |  |  | 20 | NFR-003 bounded queues and caches: window rows + 2 x overscan of 5 | pass |
| heap-growth-mixed | 1 | 0 |  |  |  |  |  | 0.038 | NFR-003 post-warm-up non-cache memory growth <= 10% (the 72-hour soak is not run here) | pass |
| pressure-back-result-large | 100 | 20 | 426.2 | 493.2 | 498.4 | 557.8 | 568.8 |  | reported at 4x CPU slowdown; budgets are for the reference machine | reported |
| pressure-open-folder-feedback-large | 100 | 20 | 282.3 | 329.6 | 348.2 | 438.4 | 474.6 |  | reported at 4x CPU slowdown; budgets are for the reference machine | reported |
| pressure-open-folder-result-large | 100 | 20 | 419.1 | 494.9 | 530.7 | 571.8 | 608 |  | reported at 4x CPU slowdown; budgets are for the reference machine | reported |
| pressure-select-feedback-large | 100 | 20 | 18.8 | 32.4 | 32.7 | 33 | 47.6 |  | reported at 4x CPU slowdown; budgets are for the reference machine | reported |
| pressure-sort-feedback-large | 100 | 20 | 59.4 | 73.5 | 82.1 | 99.3 | 104.2 |  | reported at 4x CPU slowdown; budgets are for the reference machine | reported |
| pressure-sort-result-large | 100 | 20 | 112.2 | 131.3 | 132.6 | 149.7 | 154.2 |  | reported at 4x CPU slowdown; budgets are for the reference machine | reported |
| preview-cold-large | 20 | 0 | 47.3 | 63.6 | 63.8 | 113.4 | 113.4 |  | UI-S-035 12-megapixel original cold <= 3,000 ms | pass |
| preview-cold-small | 20 | 0 | 63.1 | 63.5 | 63.7 | 79.7 | 79.7 |  | reported: cold behaviour is reported apart from the warm p95 (NFR-002) | reported |
| preview-failure-visible | 20 | 0 | 47.1 | 47.4 | 47.5 | 47.6 | 47.6 |  | UI-S-035 failure visible <= 2,000 ms (never a spinner) | pass |
| preview-large-ack | 120 | 20 | 30.6 | 31 | 31 | 31.1 | 31.3 |  | NFR-002 acknowledgment p95 <= 100 ms | pass |
| preview-large-image | 120 | 20 | 47.3 | 47.7 | 63.4 | 64.2 | 64.3 |  | UI-S-035 12-megapixel original warm p95 <= 2,000 ms | pass |
| preview-small-ack | 120 | 20 | 30.5 | 30.9 | 31 | 31.1 | 31.2 |  | NFR-002 acknowledgment p95 <= 100 ms | pass |
| preview-small-image | 120 | 20 | 47.3 | 47.8 | 61.6 | 64 | 64.2 |  | NFR-002 prepared viewer image paints p95 <= 100 ms | pass |
| preview-text-ack | 120 | 20 | 30.5 | 30.8 | 30.8 | 31 | 32.8 |  | NFR-002 acknowledgment p95 <= 100 ms | pass |
| preview-text-image | 120 | 20 | 47.2 | 47.4 | 47.5 | 47.6 | 49.5 |  | NFR-002 prepared view paints p95 <= 100 ms | pass |
| scroll-dom-rows-grid | 1 | 0 |  |  |  |  |  | 70 | NFR-003 bounded window: visible + 2 x overscan of 5 | pass |
| scroll-dom-rows-list | 1 | 0 |  |  |  |  |  | 26 | NFR-003 bounded window: visible + 2 x overscan of 5 | pass |
| scroll-frames-grid | 1900 | 5 | 16.7 |  | 16.7 | 16.8 | 50.1 |  | 60 Hz, frame budget 16.7 ms (NFR-002); missed > 25.05 ms; at most 5% missed; p99 <= 50 ms; stalls > 100 ms <= 0.1%; at least 1500 frames | pass |
| scroll-frames-list | 1901 | 5 | 16.7 |  | 16.7 | 16.8 | 66.7 |  | 60 Hz, frame budget 16.7 ms (NFR-002); missed > 25.05 ms; at most 5% missed; p99 <= 50 ms; stalls > 100 ms <= 0.1%; at least 1500 frames | pass |
| scroller-height-large | 1 | 0 |  |  |  |  |  | 654 | UI-S-025: the list scrolls inside the content area (window 900 px) | pass |
| scroller-height-medium | 1 | 0 |  |  |  |  |  | 654 | UI-S-025: the list scrolls inside the content area (window 900 px) | pass |
| search-completed-results | 120 | 20 | 79.7 | 95.2 | 96.3 | 145.5 | 195 |  | NFR-002 indexed metadata search p95 <= 2 s | pass |
| search-live-files | 120 | 20 | 288.4 | 289.2 | 289.3 | 289.5 | 289.8 |  | NFR-002 indexed metadata search p95 <= 2 s | pass |
| search-query-feedback | 120 | 20 | 21.8 | 22.6 | 22.7 | 23.2 | 31.7 |  | NFR-002 acknowledgment p95 <= 100 ms; p99 <= 200 ms | pass |
| warm-back-feedback-large | 120 | 20 | 54.6 | 55.7 | 63.1 | 70.6 | 70.8 |  | NFR-002 warm interaction-to-visible-feedback p95 <= 100 ms; p99 <= 200 ms | pass |
| warm-back-result-large | 120 | 20 | 70.5 | 71.8 | 72 | 81.4 | 87.2 |  | FS-3.4 warm browse p95 <= 100 ms; p99 <= 200 ms | pass |
| warm-filter-feedback-large | 120 | 20 | 37.3 | 47.9 | 50.4 | 57.4 | 82.7 |  | NFR-002 warm interaction-to-visible-feedback p95 <= 100 ms; p99 <= 200 ms | pass |
| warm-filter-result-large | 120 | 20 | 37.3 | 47.9 | 50.4 | 57.4 | 82.7 |  | FS-3.4 warm browse p95 <= 100 ms; p99 <= 200 ms | pass |
| warm-keyboard-feedback-large | 120 | 20 | 22.4 | 23 | 23.2 | 23.5 | 23.5 |  | NFR-002 warm interaction-to-visible-feedback p95 <= 100 ms; p99 <= 200 ms | pass |
| warm-layout-feedback-large | 120 | 20 | 20.3 | 21.7 | 22.7 | 35.9 | 53.7 |  | NFR-002 warm interaction-to-visible-feedback p95 <= 100 ms; p99 <= 200 ms | pass |
| warm-layout-result-large | 120 | 20 | 20.3 | 21.7 | 22.7 | 35.9 | 53.7 |  | FS-3.4 warm browse p95 <= 100 ms; p99 <= 200 ms | pass |
| warm-open-folder-feedback-large | 120 | 20 | 59.9 | 61.1 | 62 | 77.1 | 78.8 |  | NFR-002 warm interaction-to-visible-feedback p95 <= 100 ms; p99 <= 200 ms | pass |
| warm-open-folder-result-large | 120 | 20 | 75.1 | 77.2 | 77.4 | 78.2 | 78.8 |  | FS-3.4 warm browse p95 <= 100 ms; p99 <= 200 ms | pass |
| warm-select-feedback-large | 120 | 20 | 20.2 | 21.1 | 21.4 | 33.1 | 33.2 |  | NFR-002 warm interaction-to-visible-feedback p95 <= 100 ms; p99 <= 200 ms | pass |
| warm-sort-feedback-large | 120 | 20 | 21.4 | 22.3 | 22.6 | 31.1 | 31.3 |  | NFR-002 warm interaction-to-visible-feedback p95 <= 100 ms; p99 <= 200 ms | pass |
| warm-sort-result-large | 120 | 20 | 38.2 | 39.4 | 51.8 | 53.8 | 64.4 |  | FS-3.4 warm browse p95 <= 100 ms; p99 <= 200 ms | pass |



  1) [chromium] › tests/performance/20-browse.perf.spec.ts:104:3 › warm browse, Large catalog › opening folders and going back (cache miss every time)

    Error: the known gap is closed, remove it: Large catalog: the 10,000-node navigation tree keeps opening folders above the 100 ms gate

    expect(received).toBeGreaterThan(expected)

    Expected: > 0
    Received:   0

       at report.ts:234

      232 |     .info()
      233 |     .annotations.push({ type: "known-gap", description: `${gap.reason}: ${tolerated.join("; ")}` });
    > 234 |   expect(tolerated.length, `the known gap is closed, remove it: ${gap.reason}`).toBeGreaterThan(0);
          |                                                                                 ^
      235 | }
      236 |
      237 | export { treeGap, type KnownGap } from "./known-gap";
        at assertBudgets (<checkout>/apps/filesquid/ui/tests/performance/report.ts:234:81)
        at <checkout>/apps/filesquid/ui/tests/performance/20-browse.perf.spec.ts:122:5

    Error Context: tests/test-results/20-browse.perf-warm-browse-b6112-back-cache-miss-every-time--chromium/error-context.md

  2) [chromium] › tests/performance/70-load.perf.spec.ts:46:1 › background work: select and open-folder keep their budgets while events stream in

    Error: sample 69 never reached its predicate within 5000 ms

       at harness.ts:153

      151 |     const result = await probe.measure(spec, () => loop.trigger(i));
      152 |     if (result.timedOut || result.readyMs === null) {
    > 153 |       throw new Error(`sample ${i} never reached its predicate within ${spec.timeoutMs} ms`);
          |             ^
      154 |     }
      155 |     if (i >= loop.warmup) {
      156 |       ack.push(result.ackMs ?? result.readyMs);
        at runSamples (<checkout>/apps/filesquid/ui/tests/performance/harness.ts:153:13)
        at selectClass (<checkout>/apps/filesquid/ui/tests/performance/browse-classes.ts:86:18)
        at <checkout>/apps/filesquid/ui/tests/performance/70-load.perf.spec.ts:67:20

    Error Context: tests/test-results/70-load.perf-background-wo-f2de6-gets-while-events-stream-in-chromium/error-context.md

  3) [chromium] › tests/performance/70-load.perf.spec.ts:87:1 › background work: opening folders under the same stream

    Error: sample 27 never reached its predicate within 20000 ms

       at harness.ts:153

      151 |     const result = await probe.measure(spec, () => loop.trigger(i));
      152 |     if (result.timedOut || result.readyMs === null) {
    > 153 |       throw new Error(`sample ${i} never reached its predicate within ${spec.timeoutMs} ms`);
          |             ^
      154 |     }
      155 |     if (i >= loop.warmup) {
      156 |       ack.push(result.ackMs ?? result.readyMs);
        at runSamples (<checkout>/apps/filesquid/ui/tests/performance/harness.ts:153:13)
        at folderClass (<checkout>/apps/filesquid/ui/tests/performance/browse-classes.ts:250:18)
        at <checkout>/apps/filesquid/ui/tests/performance/70-load.perf.spec.ts:97:21

    Error Context: tests/test-results/70-load.perf-background-wo-554b8-lders-under-the-same-stream-chromium/error-context.md

  3 failed
    [chromium] › tests/performance/20-browse.perf.spec.ts:104:3 › warm browse, Large catalog › opening folders and going back (cache miss every time)
    [chromium] › tests/performance/70-load.perf.spec.ts:46:1 › background work: select and open-folder keep their budgets while events stream in
    [chromium] › tests/performance/70-load.perf.spec.ts:87:1 › background work: opening folders under the same stream
  27 passed (20.7m)
````

Web-server lines left out of this block: 33.

The three failures are not caused by unfaked requests and are left alone by this fix:

1. `20-browse.perf.spec.ts:104` (opening folders and going back): every measured budget held in this run, so the suite's own check that the declared known gap (the navigation tree on the Large catalogue) is still open failed with "the known gap is closed, remove it". Whether the gap is closed is Task UI-F3.4's decision ([UI-S-035](../srs.md)), on the declared hardware, not on this machine and its older browser build.
2. `70-load.perf.spec.ts:46` and `70-load.perf.spec.ts:87` (background work): a sample never reached its predicate within its timeout (5,000 ms and 20,000 ms). The first round of this fix saw the same two failures and counted about 3,000 `GET /api/v1/navigation` reads in the first 15 seconds of the first one: each `navigation.change` event (5 a second) makes the tree re-read the Large level, up to 50 pages. That diagnostic run's output was not kept. The navigation tree's cost on the Large catalogue is also Task UI-F3.4's area.

## Coverage

No coverage report was collected. The runs above are Playwright suites against the production build, which produce none, and the hook writes no coverage report yet: that is plan row [Task FS-2.11: Coverage reports in the hook (Release A)](../../../../../resources/implementation-plan.md#task-fs-2.11), which is open.

## Pre-commit hook

`bash scripts/pre-commit.sh` on the content of the head commit, run before this line was written in (the run repeated with the line in place gave the same scope):

```text
✅ All Pre-Commit Hooks Passed! Test scope: npm:apps/filesquid/ui (71s)
```

## Suites run and not run

- Run: the preview suite (`playwright.preview.config.ts`) and the performance suite (`playwright.performance.config.ts`), one run at a time under the shared Playwright lock. The pre-commit hook runs Vitest, lint and typecheck.
- Not run: the server-backed suite (`playwright.config.ts`), which needs a `filesquid-server` build that this machine does not make.
