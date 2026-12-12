// @vitest-environment node
/**
 * The navigation fixture of the production-build Playwright suites (Task UI-F3.6, API-S-021):
 * the built UI refuses a navigation answer in which a folder names no collection, and then
 * shows an empty tree. So the fixture the suites serve by default MUST hold only what the API
 * can list, every page the fake answers from it MUST pass the UI's own contract check, and the
 * fake MUST refuse a tree with a folder outside a collection when a test sets it up.
 */
import { describe, expect, it } from "vitest";
import { parseNavigationPage } from "../../src/navigation/contract";
import { MemoryNavigationSource, type FixtureNode } from "../../src/navigation/source";
import {
  CheckedNavigationSource,
  FAMILY,
  checkNavigationFixture,
  foldersOutsideCollections,
} from "../e2e/support/navigation-api";

/** A tree with one folder in a collection and one directly under the library. */
const STRAY: FixtureNode = {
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
            {
              node: "f1",
              kind: "folder",
              name: "2025",
              children: [{ node: "f2", kind: "folder", name: "May" }],
            },
          ],
        },
        { node: "f9", kind: "folder", name: "inbox" },
      ],
    },
  ],
};

/** Every node of a tree that has children, the root included, from the root down. */
function parents(root: FixtureNode): FixtureNode[] {
  const found: FixtureNode[] = [];
  const stack = [root];
  for (let guard = 0; guard < 1_000 && stack.length > 0; guard += 1) {
    const item = stack.pop() as FixtureNode;
    if ((item.children ?? []).length > 0) found.push(item);
    stack.push(...(item.children ?? []));
  }
  return found;
}

describe("the navigation fixture of the Playwright suites (API-S-021)", () => {
  it("names the folders that are in no collection, and only those", () => {
    expect(foldersOutsideCollections(STRAY)).toEqual(["f9"]);
    expect(foldersOutsideCollections(FAMILY)).toEqual([]);
  });

  it("refuses a tree with a folder outside a collection, naming the folder and the rule", () => {
    expect(() => checkNavigationFixture(STRAY)).toThrow(/f9.*API-S-021/);
    expect(() => checkNavigationFixture(FAMILY)).not.toThrow();
  });

  it("refuses the same tree when a test replaces the served one, and keeps the old tree", async () => {
    const source = new CheckedNavigationSource(FAMILY);
    const changes: unknown[] = [];
    source.subscribe((change) => changes.push(change));
    expect(() => source.replace(STRAY)).toThrow(/f9.*API-S-021/);
    expect(changes).toEqual([]);
    expect((await source.list("l1")).nodes.map((node) => node.node)).toEqual(["c1", "c2", "v1"]);
    source.replace({ ...FAMILY, name: "Home" }, { parents: ["r"] });
    expect(changes).toEqual([{ parents: ["r"] }]);
    expect((await source.list(null)).nodes[0]?.name).toBe("Home");
    expect(() => new CheckedNavigationSource(STRAY)).toThrow(/f9.*API-S-021/);
  });

  it("serves by default a tree whose every level passes the UI's contract check", async () => {
    const source = new MemoryNavigationSource(FAMILY);
    expect(parseNavigationPage(await source.list(null))).toBeDefined();
    const levels = parents(FAMILY);
    expect(levels.length).toBeGreaterThan(2);
    for (const parent of levels) {
      const page = await source.list(parent.node);
      expect(parseNavigationPage(page), `the level of ${parent.node}`).toBeDefined();
    }
  });

  it("still holds a collection with folders, a second collection and a virtual collection", () => {
    const library = FAMILY.children?.[0];
    const kinds = (library?.children ?? []).map((child) => child.kind);
    expect(kinds).toEqual(["collection", "collection", "virtual_collection"]);
    const folders = (library?.children?.[0]?.children ?? []).map((child) => child.kind);
    expect(folders).toEqual(["folder", "folder"]);
  });
});
