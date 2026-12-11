// @vitest-environment node
/**
 * The known-gap rule of the performance suite (Task UI-F3.1): a gap exempts only the latency
 * limits its records are known to miss (a percentile or the maximum above its limit). A record
 * that has too few samples, or a record outside the gap, still fails the run. The suite
 * declares no gap now (the navigation tree's closed with Task UI-F3.4), so the gap here is the
 * test's own.
 */
import { readFileSync, readdirSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { partitionFailures, type KnownGap } from "../performance/known-gap";
import type { Measurement } from "../performance/report";

/** A record with the given failures. */
function record(id: string, failures: string[]): Measurement {
  return { id, title: id, budget: "limit", gated: true, warmup: 20, failures, notes: {}, raw: [] };
}

const gap: KnownGap = { ids: ["open-result", "open-feedback"], reason: "a gap for this test" };

/** Most characters one call is read for; a longer call counts as having a second argument. */
const MAX_CALL_CHARS = 10_000;

/**
 * How many arguments one call has: the commas outside every bracket of its argument list, plus
 * one. Good enough for the specs, whose `assertBudgets` calls hold no string with a bracket or
 * a comma.
 *
 * @param source The source text.
 * @param open The index just after the call's opening parenthesis.
 * @returns The number of arguments, or `Infinity` when the call does not close in time.
 */
function argumentCount(source: string, open: number): number {
  let depth = 0;
  let commas = 0;
  let filled = false;
  for (let at = open; at < Math.min(source.length, open + MAX_CALL_CHARS); at += 1) {
    const char = source[at] as string;
    if (char === ")" && depth === 0) return filled ? commas + 1 : 0;
    if ("([{".includes(char)) depth += 1;
    else if (")]}".includes(char)) depth -= 1;
    else if (char === "," && depth === 0) commas += 1;
    if (char.trim() !== "") filled = true;
  }
  return Number.POSITIVE_INFINITY;
}

/**
 * The argument counts of every call of a function in a source text.
 *
 * @param source The source text.
 * @param name The function's name.
 * @returns One count per call, in source order.
 */
function callArities(source: string, name: string): number[] {
  return [...source.matchAll(new RegExp(`\\b${name}\\(`, "g"))].map((match) =>
    argumentCount(source, match.index + match[0].length),
  );
}

describe("partitionFailures", () => {
  it("tolerates a limit a gap record misses and keeps every other failure strict", () => {
    const { strict, tolerated } = partitionFailures(
      [
        record("open-result", [
          "p95 115.8 ms is above the 100 ms limit",
          "max 400 ms is above the 200 ms limit",
        ]),
        record("open-feedback", ["n 20 is below the 100 samples the budget needs"]),
        record("sort-result", ["p95 120 ms is above the 100 ms limit"]),
      ],
      gap,
    );
    expect(tolerated.map((line) => line.split(":")[0])).toEqual(["open-result", "open-result"]);
    expect(strict).toHaveLength(2);
    expect(strict.join("\n")).toContain("open-feedback: n 20 is below");
    expect(strict.join("\n")).toContain("sort-result: p95 120 ms");
  });

  it("has nothing tolerated when no gap record misses a limit", () => {
    const { strict, tolerated } = partitionFailures([record("open-result", [])], gap);
    expect(strict).toEqual([]);
    expect(tolerated).toEqual([]);
  });

  // UI-S-035, Task UI-F3.4: once the tree is virtualised the known gap MUST be removed, so
  // every record of the Large open-folder and back classes is gated strictly.
  it("no performance spec declares a known gap", () => {
    const dir = new URL("../performance/", import.meta.url);
    const specs = readdirSync(dir).filter((name) => name.endsWith(".perf.spec.ts"));
    expect(specs.length).toBeGreaterThan(5);
    for (const name of specs) {
      const source = readFileSync(new URL(name, dir), "utf8");
      expect(source, name).not.toMatch(/treeGap|KnownGap/);
      // `assertBudgets` takes the records alone: a second argument would be a gap.
      for (const arity of callArities(source, "assertBudgets")) expect(arity, name).toBe(1);
    }
    expect(readFileSync(new URL("known-gap.ts", dir), "utf8")).not.toMatch(/treeGap/);
  });

  // A reviewer on PR #185: the guard counts arguments, whatever the first one looks like.
  it("the guard sees a second argument behind any first argument", () => {
    const count = (call: string) => callArities(call, "assertBudgets");
    expect(count("assertBudgets(records);")).toEqual([1]);
    expect(count("assertBudgets(\n  records,\n);")).toEqual([2]);
    expect(count("assertBudgets(records.filter(Boolean), { ids: [a, b], reason });")).toEqual([2]);
    expect(count("assertBudgets(pick(records, [1, 2]));")).toEqual([1]);
    expect(count("assertBudgets(records); assertBudgets(more, gap);")).toEqual([1, 2]);
    expect(count("assertBudgets(records")).toEqual([Number.POSITIVE_INFINITY]);
  });

  it("is all strict without a gap", () => {
    const { strict, tolerated } = partitionFailures(
      [record("open-result", ["p95 115.8 ms is above the 100 ms limit"])],
      undefined,
    );
    expect(strict).toHaveLength(1);
    expect(tolerated).toEqual([]);
  });
});
