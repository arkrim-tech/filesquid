/**
 * UI-F2.1a: the in-memory navigation source answers as the API's navigation listing does
 * (API-S-021: root repository, one level per call, ancestors, cursor paging, `not_found`,
 * `invalid_request`), and the loader reads whole levels, the start of the tree and the pins
 * through any source, within its bounds.
 */
import { afterEach, describe, expect, it, vi } from "vitest";
import { ApiError } from "../../src/api/client";
import { MemoryNavigationSource, type FixtureNode } from "../../src/navigation/source";
import { readLevel, readNavigation, readPins } from "../../src/navigation/loader";
import {
  MAX_LEVEL_NODES,
  MAX_LIBRARIES,
  MAX_PAGES,
  type NavigationSource,
} from "../../src/navigation/model";
import { BIG_LIBRARY, BigNavigationSource } from "../support/big-navigation";
import * as ui from "../../src/index";

afterEach(() => vi.restoreAllMocks());

const fixture: FixtureNode = {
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
          children: [{ node: "f1", kind: "folder", name: "2025" }],
        },
        { node: "v1", kind: "virtual_collection", name: "Best of 2025" },
      ],
    },
  ],
};

describe("MemoryNavigationSource", () => {
  it("answers the repository at the root level, without ancestors", async () => {
    const page = await new MemoryNavigationSource(fixture).list(null);
    expect(page).toEqual({
      nodes: [
        { node: "r", kind: "repository", name: null, has_children: true, collection_id: null },
      ],
      ancestors: [],
      next_cursor: null,
    });
  });

  it("answers one level of children with the ancestors down to the listed node", async () => {
    const page = await new MemoryNavigationSource(fixture).list("c1");
    expect(page.nodes).toEqual([
      { node: "f1", kind: "folder", name: "2025", has_children: false, collection_id: "c1" },
    ]);
    expect(page.ancestors.map((n) => n.node)).toEqual(["r", "l1", "c1"]);
  });

  it("pages with opaque cursors that carry no offset", async () => {
    const source = new MemoryNavigationSource(fixture);
    const first = await source.list("l1", null, 1);
    expect(first.nodes.map((n) => n.node)).toEqual(["c1"]);
    expect(first.next_cursor).not.toBeNull();
    expect(first.next_cursor).not.toMatch(/^\d+$/);
    expect(first.next_cursor).toMatch(/^[0-9a-f-]{36}$/);
    const second = await source.list("l1", first.next_cursor, 1);
    expect(second.nodes.map((n) => n.node)).toEqual(["v1"]);
    expect(second.next_cursor).toBeNull();
  });

  it("refuses a cursor it did not issue for that parent", async () => {
    const source = new MemoryNavigationSource(fixture);
    const issued = (await source.list("l1", null, 1)).next_cursor;
    for (const cursor of ["1", "", "x!", "00000000-0000-4000-8000-000000000000"]) {
      await expect(source.list("l1", cursor, 1)).rejects.toMatchObject({
        code: "invalid_request",
        status: 400,
      });
    }
    await expect(source.list("c1", issued, 1)).rejects.toMatchObject({ code: "invalid_request" });
    source.replace(fixture);
    await expect(source.list("l1", issued, 1)).rejects.toMatchObject({ code: "invalid_request" });
  });

  it.each([0, 1001, 2.5, Number.NaN, -1])("refuses a limit of %s", async (limit) => {
    const source = new MemoryNavigationSource(fixture);
    await expect(source.list("l1", null, limit)).rejects.toMatchObject({
      code: "invalid_request",
    });
  });

  it("answers not_found for an unknown node", async () => {
    const source = new MemoryNavigationSource(fixture);
    await expect(source.list("nope")).rejects.toMatchObject({ code: "not_found", status: 404 });
  });

  it("rejects with the configured failure, and announces replaced data", async () => {
    const source = new MemoryNavigationSource(fixture);
    const listener = vi.fn();
    const stop = source.subscribe(listener);
    source.failure = new TypeError("offline");
    await expect(source.list(null)).rejects.toBeInstanceOf(TypeError);
    source.failure = undefined;
    source.replace({ ...fixture, name: "Home" });
    expect(listener).toHaveBeenCalledWith({ all: true });
    expect((await source.list(null)).nodes[0]?.name).toBe("Home");
    stop();
    source.emit({ parents: ["l1"] });
    expect(listener).toHaveBeenCalledOnce();
  });
});

describe("loader", () => {
  it("reads every page of a level", async () => {
    const source = new MemoryNavigationSource(fixture);
    const original = source.list.bind(source);
    const spy = vi
      .spyOn(source, "list")
      .mockImplementation((parent, cursor) => original(parent, cursor, 1));
    const level = await readLevel(source, "l1");
    expect(level.nodes.map((n) => n.node)).toEqual(["c1", "v1"]);
    expect(level.capped).toBe(false);
    expect(spy).toHaveBeenCalledTimes(2);
  });

  it("stops after MAX_PAGES pages and says so", async () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => undefined);
    const endless: NavigationSource = {
      list: async () => ({ nodes: [], ancestors: [], next_cursor: "more" }),
    };
    const spy = vi.spyOn(endless, "list");
    const level = await readLevel(endless, null);
    expect(spy).toHaveBeenCalledTimes(MAX_PAGES);
    expect(warn).toHaveBeenCalledOnce();
    expect(level.capped).toBe(true);
  });

  // A reviewer on PR #185: the long-level fixture refuses what the API refuses.
  it("the long-level fixture refuses a limit or a cursor the API would refuse", async () => {
    const source = new BigNavigationSource({ total: 450 });
    const refused = { status: 400, code: "invalid_request" };
    for (const limit of [0, -1, 1.5, 1001, Number.NaN]) {
      await expect(source.list(BIG_LIBRARY, null, limit)).rejects.toMatchObject(refused);
    }
    for (const cursor of ["", "abc", "-200", "1.5", "0", "450", "9000", "0200"]) {
      await expect(source.list(BIG_LIBRARY, cursor)).rejects.toMatchObject(refused);
    }
    await expect(source.list(null, "1")).rejects.toMatchObject(refused);
    const first = await source.list(BIG_LIBRARY, null, 1000);
    expect(first.nodes).toHaveLength(450);
    expect(first.next_cursor).toBeNull();
    const second = await source.list(BIG_LIBRARY, "200");
    expect(second.nodes[0]?.node).toBe("c-201");
    expect(second.next_cursor).toBe("400");
  });

  // A reviewer on PR #185: the level cap is a bound of the package, exported like the others.
  it("exports the level cap from the package beside the other navigation bounds", () => {
    expect(ui.MAX_LEVEL_NODES).toBe(MAX_LEVEL_NODES);
    expect(ui.MAX_PAGES).toBe(MAX_PAGES);
  });

  // UI-S-017: a level shows at most its first 10,000 nodes, 50 pages of 200, and says so.
  it("shows the first 10,000 nodes of a longer level, in 50 pages of 200, and says so", async () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => undefined);
    const source = new BigNavigationSource({ total: 10_050 });
    const level = await readLevel(source, BIG_LIBRARY);
    expect(MAX_LEVEL_NODES).toBe(10_000);
    expect(MAX_PAGES * 200).toBe(MAX_LEVEL_NODES);
    expect(level.nodes).toHaveLength(10_000);
    expect(level.nodes.at(-1)?.node).toBe("c-10000");
    expect(level.capped).toBe(true);
    expect(source.calls).toHaveLength(50);
    expect(warn).toHaveBeenCalledOnce();
    expect(String(warn.mock.calls[0]?.[0])).toContain("first 50 pages of a navigation level");
  });

  it("reads a level of exactly 10,000 nodes whole, without a cap", async () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => undefined);
    const level = await readLevel(new BigNavigationSource({ total: 10_000 }), BIG_LIBRARY);
    expect(level.nodes).toHaveLength(10_000);
    expect(level.capped).toBe(false);
    expect(warn).not.toHaveBeenCalled();
  });

  it("stops at 10,000 nodes when a source answers larger pages", async () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => undefined);
    const source = new BigNavigationSource({ total: 12_500, pageSize: 1000 });
    const level = await readLevel(source, BIG_LIBRARY);
    expect(level.nodes).toHaveLength(10_000);
    expect(level.capped).toBe(true);
    expect(source.calls).toHaveLength(10);
    expect(warn).toHaveBeenCalledOnce();
    expect(String(warn.mock.calls[0]?.[0])).toContain("first 10000 nodes of a navigation level");
  });

  it("reads the repository, its libraries and each library's children", async () => {
    const data = await readNavigation(new MemoryNavigationSource(fixture));
    expect(data.repository?.node).toBe("r");
    expect(data.libraries.map((n) => n.name)).toEqual(["Family"]);
    expect(data.children.get("l1")?.map((n) => n.kind)).toEqual([
      "collection",
      "virtual_collection",
    ]);
    expect([...data.capped]).toEqual([]);
  });

  it("names the libraries whose level stopped at the cap", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    const data = await readNavigation(new BigNavigationSource({ total: 10_050 }));
    expect(data.children.get(BIG_LIBRARY)).toHaveLength(10_000);
    expect([...data.capped]).toEqual([BIG_LIBRARY]);
  });

  it("keeps the libraries that load when one library's read fails", async () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => undefined);
    const two: FixtureNode = {
      ...fixture,
      children: [...(fixture.children ?? []), { node: "l2", kind: "library", name: "Archive" }],
    };
    const source = new MemoryNavigationSource(two);
    const original = source.list.bind(source);
    vi.spyOn(source, "list").mockImplementation((parent, cursor, limit) =>
      parent === "l2" ? Promise.reject(new TypeError("offline")) : original(parent, cursor, limit),
    );
    const data = await readNavigation(source);
    expect(data.libraries.map((n) => n.node)).toEqual(["l1", "l2"]);
    expect(data.children.get("l1")?.length).toBe(2);
    expect(data.children.has("l2")).toBe(false);
    expect(warn).toHaveBeenCalledOnce();
  });

  it("reads the children of at most MAX_LIBRARIES libraries, and says so", async () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => undefined);
    const many: FixtureNode = {
      node: "r",
      kind: "repository",
      name: null,
      children: Array.from({ length: MAX_LIBRARIES + 3 }, (_, i) => ({
        node: `l${i}`,
        kind: "library" as const,
        name: `Library ${i}`,
      })),
    };
    const source = new MemoryNavigationSource(many);
    const spy = vi.spyOn(source, "list");
    const data = await readNavigation(source);
    expect(data.libraries).toHaveLength(MAX_LIBRARIES);
    expect(spy).toHaveBeenCalledTimes(2 + MAX_LIBRARIES);
    expect(warn).toHaveBeenCalledOnce();
  });

  it("answers no libraries for an empty root level", async () => {
    const empty: NavigationSource = {
      list: async () => ({ nodes: [], ancestors: [], next_cursor: null }),
    };
    expect(await readNavigation(empty)).toEqual({
      libraries: [],
      children: new Map(),
      capped: new Set(),
    });
  });

  it("reads pins by their ancestors, marks not_found ones and logs other failures", async () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => undefined);
    const source = new MemoryNavigationSource(fixture);
    const original = source.list.bind(source);
    vi.spyOn(source, "list").mockImplementation((parent, cursor, limit) =>
      parent === "boom"
        ? Promise.reject(new ApiError(500, "/api/v1/navigation"))
        : original(parent, cursor, limit),
    );
    const pins = await readPins(source, [
      { node: "f1", kind: "folder" },
      { node: "gone", kind: "collection" },
      { node: "boom", kind: "folder" },
    ]);
    expect(pins).toEqual([
      {
        pin: { node: "f1", kind: "folder" },
        node: {
          node: "f1",
          kind: "folder",
          name: "2025",
          has_children: false,
          collection_id: "c1",
        },
      },
      { pin: { node: "gone", kind: "collection" }, node: null },
    ]);
    expect(warn).toHaveBeenCalledOnce();
  });
});
