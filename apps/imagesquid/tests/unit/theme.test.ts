// @vitest-environment node
/**
 * The ImageSquid distribution MUST use the ImageSquid vocabulary (ImageSquid U-05), MUST use
 * the Arkrim role values for primary (IS-S-008) and MUST keep the 8 px spacing scale.
 *
 * That it supplies every label and design token FileSquid requires (UI-S-005, ADR 031) and
 * meets WCAG 2.2 AA in both themes with no contrast exemption (UI-S-015) is checked by
 * `apps/filesquid/ui/tests/unit/distribution-tables.test.ts`, which reads this package's
 * label table and token file. That test runs in the pre-commit hook during the MVP, when the
 * hook runs no ImageSquid suite (owner decision 2026-10-23); this file runs by hand with
 * `npm test`.
 */
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { REQUIRED_LABEL_KEYS, tokenValues } from "@filesquid/ui/theme";
import defaultLabels from "@filesquid/ui/theme/labels.en.json";
import labels from "../../src/theme/labels.en.json";

const tokensCss = readFileSync(new URL("../../src/theme/tokens.css", import.meta.url), "utf8");

/** The internal nouns an ImageSquid owner must never read (ImageSquid U-05). */
const INTERNAL_NOUNS = ["repository", "virtual collection", "virtual exhibit", "collection"];

/** A placeholder as `formatLabel` of `@filesquid/ui` reads it: a name in braces. */
const PLACEHOLDER = /\{[a-zA-Z_]+\}/g;

/**
 * The names of the placeholders in a label, for example `["{collection}", "{folder}"]`.
 *
 * @param template A label from a label table.
 * @returns Each placeholder of the label, with its braces, in order.
 */
function placeholders(template: string): string[] {
  return template.match(PLACEHOLDER) ?? [];
}

/**
 * The wording an owner reads from a label: the label without its placeholders. A placeholder's
 * name is set by `@filesquid/ui`, which replaces it with a value before the label is shown, so
 * the name itself (for example `{collection}`) never reaches the screen.
 *
 * @param template A label from a label table.
 * @returns The label in lower case with every placeholder removed.
 */
function shownWording(template: string): string {
  return template.replace(PLACEHOLDER, "").toLowerCase();
}

/**
 * The internal nouns in the wording an owner reads from a label.
 *
 * @param template A label from a label table.
 * @returns The internal nouns the shown wording contains; empty when it has none.
 */
function internalNounsShown(template: string): string[] {
  const wording = shownWording(template);
  return INTERNAL_NOUNS.filter((noun) => wording.includes(noun));
}

describe("ImageSquid label table", () => {
  it("uses repo, album, gallery and exhibit for the internal nouns", () => {
    expect(labels.repository).toBe("Repo");
    expect(labels.collections).toBe("Albums");
    expect(labels.virtualCollections).toBe("Galleries");
    expect(labels.virtualExhibits).toBe("Exhibits");
    // The search placeholder keeps the screenshot wording of IS-S-004, whose "collections" are
    // ImageSquid's automatic Collections heading, not the internal noun.
    const nounKeys = REQUIRED_LABEL_KEYS.filter(
      (key) => !key.startsWith("api") && key !== "searchPlaceholder",
    );
    const offending = nounKeys
      .map((key) => ({ key, nouns: internalNounsShown(labels[key]) }))
      .filter(({ nouns }) => nouns.length > 0);
    expect(offending).toEqual([]);
  });
  it("refuses an internal noun in the wording, and only a placeholder's name is left out", () => {
    expect(internalNounsShown("Upload into {collection} › {folder}")).toEqual([]);
    expect(internalNounsShown("Upload into this collection")).toEqual(["collection"]);
    expect(internalNounsShown("{collection} in the Repository")).toEqual(["repository"]);
    expect(internalNounsShown("Open the Virtual Collection {name}")).toEqual([
      "virtual collection",
      "collection",
    ]);
    // Braces that formatLabel would not fill are wording, so their text is still checked.
    expect(internalNounsShown("Upload into {the collection}")).toEqual(["collection"]);
    expect(internalNounsShown("Upload into {collection2}")).toEqual(["collection"]);
  });
  it("uses only the placeholders @filesquid/ui fills for the same label", () => {
    // formatLabel fills whatever names its caller passes, and leaves any other placeholder as
    // written. The check assumes that each call site passes the names the default table has
    // for the key, so a placeholder outside them would be shown by its name.
    const unfilled = REQUIRED_LABEL_KEYS.flatMap((key) => {
      const filled = new Set(placeholders(defaultLabels[key]));
      return placeholders(labels[key])
        .filter((name) => !filled.has(name))
        .map((name) => `${key}: ${name}`);
    });
    expect(unfilled).toEqual([]);
  });
  it("carries the screenshot wording (IS-S-004)", () => {
    expect(labels.automaticGalleriesHeading).toBe("Collections");
    expect(labels.searchPlaceholder).toBe("Search photos, collections, dates…");
  });
  it("words navigation and view states without the internal nouns (UI-F2.1a)", () => {
    expect(labels.folders).toBe("Folders");
    expect(labels.navigationPinned).toBe("Pinned");
    for (const template of [
      labels.navigationMoveUp,
      labels.navigationMoveDown,
      labels.navigationPinItem,
    ]) {
      expect(template).toContain("{name}");
    }
    expect(labels.stateRetry).toBe("Try again");
  });
  it("words the theme control", () => {
    expect([labels.theme, labels.themeSystem, labels.themeLight, labels.themeDark]).toEqual([
      "Theme",
      "System",
      "Light",
      "Dark",
    ]);
  });
});

describe("ImageSquid design tokens", () => {
  it("use the Arkrim primary role values (IS-S-008)", () => {
    const { light, dark } = tokenValues(tokensCss);
    expect([light["--fs-primary"], light["--fs-on-primary"]]).toEqual(["#005db6", "#ffffff"]);
    expect([dark["--fs-primary"], dark["--fs-on-primary"]]).toEqual(["#a9c7ff", "#003063"]);
  });
  it("use the 8 px spacing scale of UI-S-024", () => {
    const { light } = tokenValues(tokensCss);
    const scale = [1, 2, 3, 4, 5, 6, 7].map((step) => light[`--fs-space-${step}`]);
    expect(scale).toEqual(["4px", "8px", "16px", "24px", "40px", "64px", "96px"]);
  });
});
