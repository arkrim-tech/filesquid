/**
 * A fake of the navigation listing for the production-build Playwright tests (UI-F2.1b part
 * 2): the page is the real built UI, `GET /api/v1/navigation` is answered here from a
 * `MemoryNavigationSource`, which answers as the API does (API-S-021: repository at the root,
 * one level per call, `ancestors`, opaque cursors, `not_found`). It records each call's node,
 * cursor and limit, can page in small pages to exercise cursor paging, and can answer 503
 * `unavailable` as the desktop host does until it installs the navigation service.
 */
import type { Page } from "@playwright/test";
import { ApiError } from "../../../src/api/client";
import type { NavigationChange } from "../../../src/navigation/model";
import { MemoryNavigationSource, type FixtureNode } from "../../../src/navigation/source";

/**
 * One library with two collections (one holding folders) and a virtual collection. A folder is
 * listed only inside a collection (API-S-021), so the library's own level holds none.
 */
export const FAMILY: FixtureNode = {
  node: "r",
  kind: "repository",
  name: null,
  children: [
    {
      node: "l1",
      kind: "library",
      name: "Family",
      children: [
        {
          node: "c1",
          kind: "collection",
          name: "Photos",
          children: [
            { node: "f1", kind: "folder", name: "2025" },
            { node: "f2", kind: "folder", name: "Archive" },
          ],
        },
        { node: "c2", kind: "collection", name: "Hobbies" },
        { node: "v1", kind: "virtual_collection", name: "Best of 2025" },
      ],
    },
  ],
};

/** Most nodes of a fixture tree the check walks: what `MemoryNavigationSource` indexes. */
const MAX_FIXTURE_NODES = 10_000;

/**
 * The folders of a fixture tree that are in no collection. The API lists a folder only inside
 * a collection and gives it that collection's ID (API-S-021); the built UI refuses an answer
 * in which a folder carries none, and then shows an empty tree. Pure.
 *
 * @param root - The repository node and everything below it.
 * @returns The handles of the folders with no collection above them, in the order found.
 */
export function foldersOutsideCollections(root: FixtureNode): string[] {
  const stray: string[] = [];
  const stack = [{ item: root, inCollection: false }];
  for (let guard = 0; guard < MAX_FIXTURE_NODES && stack.length > 0; guard += 1) {
    const { item, inCollection } = stack.pop() as { item: FixtureNode; inCollection: boolean };
    if (item.kind === "folder" && !inCollection) stray.push(item.node);
    const below = inCollection || item.kind === "collection";
    const children = [...(item.children ?? [])].reverse();
    stack.push(...children.map((child) => ({ item: child, inCollection: below })));
  }
  return stray;
}

/**
 * Refuse a fixture tree the API could not list, when a test sets it up, so the test stops with
 * the reason and not later with an empty tree.
 *
 * @param root - The repository node and everything below it.
 * @throws Error naming the folders that are in no collection.
 */
export function checkNavigationFixture(root: FixtureNode): void {
  const stray = foldersOutsideCollections(root);
  if (stray.length === 0) return;
  throw new Error(
    `navigation fixture: folder(s) ${stray.join(", ")} are in no collection. ` +
      "The API lists a folder only inside a collection (API-S-021), and the built UI refuses " +
      "the answer of a level that holds any other folder.",
  );
}

/**
 * The memory source of the fake, which holds only a tree the API could list: the tree it starts
 * with and every tree a test replaces it with pass {@link checkNavigationFixture} first.
 */
export class CheckedNavigationSource extends MemoryNavigationSource {
  /**
   * @param root - The repository node and everything below it.
   * @throws Error when `root` holds a folder outside a collection.
   */
  constructor(root: FixtureNode) {
    checkNavigationFixture(root);
    super(root);
  }

  /**
   * Replace the whole tree and announce the change, after checking the new tree. A refused
   * tree changes nothing and announces nothing.
   *
   * @param root - The new repository node.
   * @param change - What to announce: everything (the default), or the parents that changed.
   * @throws Error when `root` holds a folder outside a collection.
   */
  override replace(root: FixtureNode, change?: NavigationChange): void {
    checkNavigationFixture(root);
    super.replace(root, change);
  }
}

/** One listing call as the page sent it. */
export interface NavigationCall {
  /** The `node` parameter, or null for the repository level. */
  readonly node: string | null;
  /** The `cursor` parameter, or null for a first page. */
  readonly cursor: string | null;
  /** The `limit` parameter, or null when the page left it to the default. */
  readonly limit: string | null;
}

/** What the fake saw and how to steer it. */
export interface NavigationApi {
  /** The tree the fake serves; `replace` it to change the tree, which is checked like the first. */
  readonly source: CheckedNavigationSource;
  /** Every listing call, in order. */
  readonly calls: NavigationCall[];
  /** Answer 503 `unavailable` while true. */
  unavailable: boolean;
}

/** The route the fake answers, used in its refusals. */
const ROUTE = "/api/v1/navigation";

/** Query parameters the route accepts; any other one is `invalid_request`, as the API answers. */
const PARAMETERS = new Set(["node", "cursor", "limit"]);

/** A `limit` as the API's typed query parser reads it: plain decimal digits, no sign or exponent. */
const DECIMAL = /^[0-9]+$/;

/**
 * Refuse what the real route refuses before it reads anything: another method (405), an
 * unknown or repeated parameter, an empty node or cursor, or a limit that is not plain decimal
 * digits (400 `invalid_request`). The range of `limit` and the cursor's validity are checked by
 * the memory source, as the API does.
 *
 * @param method - The request method.
 * @param query - The request's query parameters.
 * @throws ApiError with the API's status and code for a request the route refuses.
 */
function checkRequest(method: string, query: URLSearchParams): void {
  if (method !== "GET") throw new ApiError(405, ROUTE, { code: "method_not_allowed" });
  const keys = [...query.keys()];
  const repeated = new Set(keys).size !== keys.length;
  const unknown = keys.some((key) => !PARAMETERS.has(key));
  const empty = query.get("node") === "" || query.get("cursor") === "";
  const limit = query.get("limit");
  const badLimit = limit !== null && !DECIMAL.test(limit);
  if (repeated || unknown || empty || badLimit) {
    throw new ApiError(400, ROUTE, { code: "invalid_request" });
  }
}

/**
 * Answer `GET /api/v1/navigation` from a fixture tree.
 *
 * @param page - The page under test.
 * @param root - The tree to serve (default {@link FAMILY}).
 * @param pageSize - Page size used when the page sends no `limit` (default 200, the API's).
 * @returns What the fake saw, and the switch for the 503 answer.
 * @throws Error when `root` holds a folder outside a collection ({@link CheckedNavigationSource}).
 */
export async function serveNavigation(
  page: Page,
  root: FixtureNode = FAMILY,
  pageSize = 200,
): Promise<NavigationApi> {
  const api: NavigationApi = {
    source: new CheckedNavigationSource(root),
    calls: [],
    unavailable: false,
  };
  await page.route(/\/api\/v1\/navigation(\?|$)/, async (route) => {
    const query = new URL(route.request().url()).searchParams;
    const call = {
      node: query.get("node"),
      cursor: query.get("cursor"),
      limit: query.get("limit"),
    };
    api.calls.push(call);
    if (api.unavailable) {
      const body = { code: "unavailable", message: "not installed", retryable: true };
      await route.fulfill({ status: 503, json: body });
      return;
    }
    try {
      checkRequest(route.request().method(), query);
      const limit = call.limit === null ? pageSize : Number(call.limit);
      await route.fulfill({ json: await api.source.list(call.node, call.cursor, limit) });
    } catch (error) {
      const status = error instanceof ApiError ? error.status : 500;
      const code = error instanceof ApiError ? (error.code ?? "internal") : "internal";
      await route.fulfill({ status, json: { code, message: "refused", retryable: false } });
    }
  });
  return api;
}
