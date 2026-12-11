/**
 * Bounded resources of the browsing views (Task UI-F3.1, NFR-003, RC-002): the DOM holds a
 * bounded window of rows however many are loaded, paging keeps a stable order and shows every
 * row once, the JS heap does not grow past 10% after warm-up, and the shown limit is honest.
 * NFR-003: "all queues MUST have explicit finite limits/backpressure" and view and query caches
 * "MUST remain bounded"; the virtual window of `<fs-drive-view>` is the UI's bound.
 *
 * - With the largest view the API answers loaded in full (11,000 rows), rows in the DOM stay
 *   within the visible rows plus two overscans of 5, and the scrolling area is no taller than
 *   the window.
 * - The navigation tree likewise (Task UI-F3.4, UI-S-035): with a level of 10,000 nodes shown,
 *   its tree items in the DOM stay within the items in its window plus two overscans of 5, its
 *   scrolling area is no taller than the window, and the level says where it stopped.
 * - Every folder and file row appears once, in the host's sorted order, across all pages (the
 *   list is read back by scrolling it to the end and reading the footer and the DOM).
 * - The Large profile's scope is over the API's caps: the limit chip shows (`complete: false`).
 * - After a warm-up, 600 mixed interactions (open and back, select, sort, layout) leave the
 *   forced-GC heap within 10% of its baseline (NFR-003 post-warm-up growth), with the DOM element
 *   count reported.
 */
import { expect, test, type Page } from "@playwright/test";
import { BUDGETS, VIEWPORT } from "./budgets";
import { folderClass, layoutClass, selectClass, sortClass } from "./browse-classes";
import { BIG_NODE, Catalogue, PROFILES, VIEW_CAPS, type ProfileId } from "./fixtures";
import { SCROLLER, VIEW, devtools, fill, heapAfterGc, openView } from "./harness";
import { assertBudgets, publish, value } from "./report";
import { growth } from "./stats";
import { activeLabels, label } from "../e2e/support/strict-dom";

const labels = activeLabels();

const OVERSCAN = 5;
const ROW_PX = 44;
/** The navigation tree, its scrolling area in the shell's sidebar and its row height (30 px). */
const TREE = "fs-app-shell >> fs-nav-tree";
const TREE_AREA = "fs-app-shell >> .tree";
const TREE_ROW_PX = 30;
const PAGES = Math.ceil(11_000 / VIEW_CAPS.pageSize);

/** The vertical span of a box in client pixels. */
interface Span {
  /** Its top edge. */
  y: number;
  /** Its height. */
  height: number;
}

/**
 * Whether every tree has drawn the rows of the part of it that is in view: the tree draws its
 * window when the scroll event arrives, a frame or more after the scroll position was set, so
 * rows counted before that are those of the window before it. Runs in the page.
 *
 * @param tree - The `<fs-nav-tree>` element.
 * @param view - The scrolling area's box, or null when it has none.
 * @returns True when no part of a tree that is in view lacks its rows.
 */
function windowDrawn(tree: Element, view: Span | null): boolean {
  if (!view) return false;
  const lists = [...(tree.shadowRoot?.querySelectorAll('[role="tree"]') ?? [])];
  return lists.every((list) => {
    const box = list.getBoundingClientRect();
    const top = Math.max(box.top, view.y);
    const bottom = Math.min(box.bottom, view.y + view.height);
    if (bottom <= top) return true;
    const first = list.firstElementChild?.getBoundingClientRect();
    const last = list.lastElementChild?.getBoundingClientRect();
    return first !== undefined && last !== undefined && first.top <= top && last.bottom >= bottom;
  });
}

/**
 * Wait until the tree has drawn its window at the scroll position it has now. I/O: polls the
 * page, for at most Playwright's `expect` timeout.
 *
 * @param page - The page.
 */
async function treeWindowDrawn(page: Page): Promise<void> {
  const area = page.locator("fs-app-shell .tree");
  const tree = page.locator("fs-app-shell fs-nav-tree");
  await expect.poll(async () => tree.evaluate(windowDrawn, await area.boundingBox())).toBe(true);
}

for (const id of ["medium", "large"] as ProfileId[]) {
  test(`${id}: the DOM holds a bounded window with every page loaded`, async ({ page }, info) => {
    const catalogue = new Catalogue(PROFILES[id]);
    const session = await openView(page, catalogue);
    const { probe, host } = session;
    let heights = { clientHeight: 0, scrollHeight: 0 };
    for (let guard = 0; guard < PAGES * 4 && (host.calls.get("view") ?? 0) < PAGES; guard += 1) {
      heights = await probe.scrollToEnd(SCROLLER);
      await page.waitForTimeout(50);
    }
    await page.waitForTimeout(300);
    heights = await probe.scrollToEnd(SCROLLER);
    const rows = await probe.rowCount(`${VIEW} >> .row`);
    const bound = Math.ceil(VIEWPORT.height / ROW_PX) + 2 * OVERSCAN + 2;
    const footer = await page.locator('fs-app-shell [slot="summary"]').innerText();
    const records = [
      value({
        id: `dom-rows-${id}`,
        title: `Rows in the DOM with 11,000 rows loaded, ${id} catalog`,
        budget: "NFR-003 bounded queues and caches: window rows + 2 x overscan of 5",
        value: rows,
        max: bound,
        notes: {
          scrollerClientHeightPx: heights.clientHeight,
          contentHeightPx: heights.scrollHeight,
          viewPagesRead: host.calls.get("view") ?? 0,
        },
      }),
      value({
        id: `scroller-height-${id}`,
        title: `Height of the scrolling area, ${id} catalog (never taller than the window)`,
        budget: "UI-S-025: the list scrolls inside the content area (window 900 px)",
        value: heights.clientHeight,
        max: 900,
      }),
      value({
        id: `content-height-${id}`,
        title: `Content height of the list with every row loaded, ${id} catalog`,
        budget: "UI-S-026: rows are 44 px tall; 11,000 rows (the footer counts them all)",
        value: heights.scrollHeight,
        max: 11_000 * ROW_PX + ROW_PX,
        notes: { footer },
      }),
    ];
    await publish(info, records);
    assertBudgets(records);
    expect(heights.scrollHeight).toBeGreaterThanOrEqual(11_000 * ROW_PX);
    // Stable paging: the page asked for each next page by the cursor of the one before it, once
    // each, from the start to the end of the 11,000 rows (the catalogue's own unit tests prove
    // that a page's rows are the next ones, none twice).
    const offsets = host.viewRequests
      .filter((request) => request.node === BIG_NODE)
      .map((request) => Number(request.cursor?.split("~")[0] ?? 0));
    expect(offsets).toEqual(Array.from({ length: PAGES }, (_, i) => i * VIEW_CAPS.pageSize));
    // Every folder and file row of the scope is counted once, across all pages (stable paging).
    expect(footer).toContain(
      fill(label(labels, "fileSummary"), { folders: "1000", files: "10000", size: "" }).split(
        " · Loaded",
      )[0] as string,
    );
    // The Large scope is over the API's caps, so the limit is said; the others are whole.
    const limit = fill(label(labels, "fileLimitReached"), { count: "11000" });
    if (id === "large") expect(footer).toContain(limit);
    else expect(footer).not.toContain(limit);
    expect(session.errors).toEqual([]);
    expect(host.unserved).toEqual([]);
  });
}

test("large: the navigation tree holds a bounded window of its 10,000 nodes", async ({
  page,
}, info) => {
  // Task UI-F3.4, UI-S-035: the tree holds at most the tree items in its window plus two
  // overscans of 5, however many nodes its open levels hold, and its scrolling area is never
  // taller than the window. The Large library lists 50,000 collections; the level shows 10,000.
  const session = await openView(page, new Catalogue(PROFILES.large));
  const { probe } = session;
  const items = `${TREE} >> [role='treeitem']`;
  await expect(page.locator("fs-nav-tree [role='treeitem']").first()).toBeVisible();
  const counts: number[] = [];
  let heights = { clientHeight: 0, scrollHeight: 0 };
  for (const top of [0, 15, 4_000, 150_000, 299_000]) {
    await probe.scrollTo(TREE_AREA, top);
    await treeWindowDrawn(page);
    counts.push(await probe.rowCount(items));
  }
  heights = await probe.scrollToEnd(TREE_AREA);
  await treeWindowDrawn(page);
  counts.push(await probe.rowCount(items));
  // The rows in view, one more for a row cut by an edge, and the two overscans.
  const bound = Math.ceil(heights.clientHeight / TREE_ROW_PX) + 1 + 2 * OVERSCAN;
  const records = [
    value({
      id: "dom-tree-items-large",
      title: "Tree items in the DOM with a level of 10,000 nodes shown, large catalog",
      budget: "UI-S-035: tree items in the window + 2 x overscan of 5",
      value: Math.max(...counts),
      max: bound,
      notes: {
        atEachScrollPosition: counts.join(", "),
        scrollerClientHeightPx: heights.clientHeight,
        contentHeightPx: heights.scrollHeight,
        domElements: await probe.domCount(),
      },
    }),
    value({
      id: "tree-scroller-height-large",
      title: "Height of the tree's scrolling area, large catalog (never taller than the window)",
      budget: "UI-S-035, UI-S-025: the tree scrolls inside the sidebar (window 900 px)",
      value: heights.clientHeight,
      max: VIEWPORT.height,
    }),
  ];
  await publish(info, records);
  assertBudgets(records);
  expect(Math.min(...counts)).toBeGreaterThan(heights.clientHeight / TREE_ROW_PX / 2);
  // All 10,000 rows are there to scroll through (30 px each), and the level says where it stopped.
  expect(heights.scrollHeight).toBeGreaterThanOrEqual(10_000 * TREE_ROW_PX);
  await expect(page.locator("fs-nav-tree li.limit")).toHaveText(
    fill(label(labels, "navigationLevelLimit"), { count: "10,000" }),
  );
  await expect(page.locator("fs-nav-tree [role='treeitem']").last()).toHaveAttribute(
    "aria-setsize",
    "10000",
  );
  expect(session.errors).toEqual([]);
  expect(session.host.unserved).toEqual([]);
});

test("heap growth after warm-up stays within 10% over 600 mixed interactions", async ({
  page,
}, info) => {
  // The default preferences (name ascending, folders on top) on the big view, so the mix can
  // open folders and go back as well as select, sort and switch the layout.
  const catalogue = new Catalogue(PROFILES.medium);
  const session = await openView(page, catalogue);
  const cdp = await devtools(page);
  // The declared mix: four equal parts of BUDGETS.samples.mixed interactions. Opening a folder
  // and going back are two interactions, so a part of folder steps is half as many pairs.
  const part = BUDGETS.samples.mixed / 4;
  const mix = async (size: number) => {
    await selectClass(session, { warmup: 0, count: size });
    await sortClass(session, { warmup: 0, count: size }, "on_top");
    await layoutClass(session, { warmup: 0, count: size });
    await folderClass(session, { warmup: 0, count: Math.ceil(size / 2) });
  };
  // Warm-up: the same mix, smaller and thrown away, so allocation caches and lazy structures exist.
  // 42 is a multiple of the sort cycle (3) and even, so every class ends where the next one
  // starts: sorted by name, in the list, nothing ticked.
  await mix(42);
  const baseline = await heapAfterGc(cdp);
  const domBefore = await session.probe.domCount();
  await mix(part);
  const after = await heapAfterGc(cdp);
  const domAfter = await session.probe.domCount();
  const records = [
    value({
      id: "heap-growth-mixed",
      title: "JS heap growth after warm-up, forced garbage collection, 600 mixed interactions",
      budget:
        "NFR-003 post-warm-up non-cache memory growth <= 10% (the 72-hour soak is not run here)",
      value: Math.round(growth(baseline, after) * 1000) / 1000,
      max: BUDGETS.heapGrowthMax,
      notes: {
        baselineMiB: Math.round(baseline / 1048576),
        afterMiB: Math.round(after / 1048576),
        domElementsBefore: domBefore,
        domElementsAfter: domAfter,
      },
    }),
  ];
  await publish(info, records);
  assertBudgets(records);
  expect(session.errors).toEqual([]);
  expect(session.host.unserved).toEqual([]);
});
