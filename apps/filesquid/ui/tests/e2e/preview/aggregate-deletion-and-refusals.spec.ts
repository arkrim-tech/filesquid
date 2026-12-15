/**
 * Production-artifact proof of Task UI-F2.24 (UI-S-029, UI-S-002, API-S-039, ADR 042):
 * runs against `vite build` + `vite preview` at 1440 x 900 in light and dark themes with strict
 * DOM assertions, computed-style checks, and zero console or page errors:
 * 1. Opening a library refused as `library_layout_unsupported` shows the plain-words message,
 *    Create library and Choose another folder actions, and no retry loop.
 * 2. Removing a folder/collection from `<fs-drive-view>` shows the deletion warning dialog
 *    populated from `GET /api/v1/recently-deleted/deletion-preview` (Delete disabled while
 *    loading, file/folder counts, virtual collection list, truncation over 1,000 with total,
 *    Cancel sends no delete, Confirm sends `confirmed: true` with aggregate `expected_revision`).
 * 3. Moving a file sends per-object `expected_revision` and words all four `API-S-039` parent
 *    refusals (`parent_not_found`, `parent_not_allowed`, `parent_cycle`, `parent_too_deep`).
 */
import { expect, test, type Page } from "@playwright/test";
import { COLOURS, look } from "../support/fidelity";
import { LIBRARY_ID, LIBRARY_NODE, NOW, ROWS, serveDrive } from "../support/drive-api";
import { serveNavigation } from "../support/navigation-api";
import {
  activeLabels,
  expectElementsDefined,
  label,
  rgbOf,
  setScheme,
  trackErrors,
} from "../support/strict-dom";

const labels = activeLabels();
const SCHEMES = ["light", "dark"] as const;

async function serveShell(page: Page): Promise<void> {
  await page.route("**/api/v1/health", (route) =>
    route.fulfill({ json: { schema_version: 1, status: "ok", product: "filesquid" } }),
  );
  await page.route("**/api/v1/host", (route) =>
    route.fulfill({
      json: {
        schema_version: 1,
        host_type: "desktop",
        operator_name: null,
        hosted_service: {
          enrolled: false,
          backup_enabled: false,
          sync_enabled: false,
          service_host: null,
        },
      },
    }),
  );
  await page.routeWebSocket(/\/api\/v1\/events$/, () => undefined);
}

test.use({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 2 });

for (const scheme of SCHEMES) {
  const c = COLOURS[scheme];

  test.describe(`${scheme} theme`, () => {
    test.beforeEach(async ({ page }) => setScheme(page, scheme));

    test("unsupported-layout refusal on open-library surface (library_layout_unsupported)", async ({
      page,
    }) => {
      const errors = trackErrors(
        page,
        (text, url) => /status of 409/.test(text) && url.includes("/api/v1/libraries/openings"),
      );
      await serveShell(page);
      await serveNavigation(page);
      await page.route("**/api/v1/libraries/recent", (route) =>
        route.fulfill({
          json: {
            libraries: [
              {
                library_id: LIBRARY_ID,
                name: "Existing",
                last_opened_at: "2026-10-15T12:00:00Z",
                free_bytes: 10_000_000,
                free_bytes_reason: null,
                open: true,
              },
            ],
          },
        }),
      );
      const choices: { purpose: string }[] = [];
      let openAttempts = 0;
      await page.route("**/api/v1/libraries/location-choices", async (route) => {
        const body = route.request().postDataJSON() as { purpose: string };
        choices.push(body);
        if (choices.length === 1) {
          await route.fulfill({ json: { outcome: "chosen", location_id: "loc-dev-old" } });
        } else {
          await route.fulfill({ json: { outcome: "cancelled" } });
        }
      });
      await page.route("**/api/v1/libraries/openings", async (route) => {
        openAttempts += 1;
        await route.fulfill({
          status: 409,
          json: {
            operation_id: "op-open-1",
            kind: "conflict",
            error: null,
            code: "conflict",
            message: "Development build layout",
            retryable: false,
            sub_code: "library_layout_unsupported",
          },
        });
      });

      await page.goto("/#/library");
      await expectElementsDefined(page, ["fs-library-start"]);
      const start = page.locator("fs-library-start");
      await start.locator('button[data-action="open"]').click();

      const alert = start.locator('p.alert[role="alert"]');
      await expect(alert).toHaveText(label(labels, "libraryLayoutUnsupported"));
      expect(await look(alert)).toMatchObject({
        borderColour: rgbOf(c.error),
      });
      const createBtn = start.locator('button[data-action="create-library"]');
      const chooseBtn = start.locator('button[data-action="choose-another-folder"]');
      await expect(createBtn).toHaveText(label(labels, "libraryCreate"));
      await expect(chooseBtn).toHaveText(label(labels, "libraryChooseAnotherFolder"));
      await expect(start.locator("fs-states")).toBeHidden();
      expect(openAttempts).toBe(1);

      await chooseBtn.click();
      await expect(start.locator("p.status")).toHaveText(label(labels, "libraryCancelled"));
      expect(choices).toEqual([{ purpose: "open" }, { purpose: "open" }]);
      expect(openAttempts).toBe(1);
      expect(errors).toEqual([]);
    });

    test("deletion warning dialog on built remove control: preview, truncation over 1,000, failure recovery, Cancel and confirmed delete", async ({
      page,
    }) => {
      const errors = trackErrors(
        page,
        (text, url) =>
          /status of 500/.test(text) && url.includes("/api/v1/recently-deleted/deletion-preview"),
      );
      await page.clock.setFixedTime(NOW);
      await serveShell(page);
      await serveNavigation(page);
      const driveApi = await serveDrive(page);
      driveApi.source.replace(
        LIBRARY_NODE,
        "all",
        ROWS.map((row) =>
          row.key === "c-contracts" ? { ...row, aggregateId: "col-contracts-uuid" } : row,
        ),
      );
      await page.route("**/api/v1/files/listing*", async (route) => {
        const url = new URL(route.request().url());
        if (url.searchParams.get("object_id") === "urn:uuid:col-contracts-uuid") {
          await route.fulfill({
            json: {
              library_id: LIBRARY_ID,
              object_id: "urn:uuid:col-contracts-uuid",
              version: "v7",
              prefix: "",
              entries: [],
              next_cursor: null,
            },
          });
          return;
        }
        await route.fallback();
      });

      let releasePreview!: () => void;
      const previewGate = new Promise<void>((resolve) => {
        releasePreview = resolve;
      });
      let previewCalls = 0;
      await page.route("**/api/v1/recently-deleted/deletion-preview*", async (route) => {
        previewCalls += 1;
        if (previewCalls === 1) await previewGate;
        if (previewCalls === 2) {
          await route.fulfill({
            status: 500,
            json: { code: "internal", message: "Preview failed", retryable: true },
          });
          return;
        }
        await route.fulfill({
          json: {
            library_id: LIBRARY_ID,
            aggregate_id: "col-contracts-uuid",
            file_count: 14,
            aggregate_count: 3,
            other_aggregates: [
              { aggregate_id: "vc-1", title: "Annual Audit", kind: "virtual-collection" },
              { aggregate_id: "vc-2", title: "Board Pack", kind: "virtual-collection" },
            ],
            other_aggregates_total: 1250,
          },
        });
      });

      const deletedCommands: Record<string, unknown>[] = [];
      await page.route("**/api/v1/recently-deleted/commands", async (route) => {
        const body = route.request().postDataJSON() as Record<string, unknown>;
        deletedCommands.push(body);
        const envelope = body.envelope as { operation_id: string };
        await route.fulfill({
          json: {
            operation_id: envelope.operation_id,
            kind: "committed",
            error: null,
            result: { library_id: LIBRARY_ID, revision: "v4" },
          },
        });
      });

      await page.goto(`/#/navigation/${LIBRARY_NODE}`);
      await expectElementsDefined(page, ["fs-drive-view", "fs-navigation-view"]);
      const view = page.locator("fs-navigation-view fs-drive-view");
      await expect(view).toHaveAttribute("data-state", "ready");

      const contractsRow = view
        .locator(".row")
        .filter({ has: page.locator('.name:text-is("Contracts")') });
      await contractsRow.hover();
      await contractsRow.locator("button.actions").click();
      await view.getByRole("menuitem", { name: label(labels, "fileRemove") }).click();

      const dialog = view.locator('[role="dialog"]');
      await expect(dialog).toBeVisible();
      const confirmBtn = dialog.locator("button.confirm-delete");
      await expect(confirmBtn).toBeDisabled();
      await expect(dialog).toContainText(label(labels, "fileDeletePreviewLoading"));

      releasePreview();
      await expect(confirmBtn).toBeEnabled();
      await expect(dialog).toContainText("14 files");
      await expect(dialog).toContainText("3 folders");
      await expect(dialog).toContainText("Annual Audit");
      await expect(dialog).toContainText("Board Pack");
      await expect(dialog).toContainText("1,000");
      await expect(dialog).toContainText("1,250");

      // Cancel sends no delete request.
      await dialog.locator("button.cancel").click();
      await expect(dialog).toHaveCount(0);
      expect(deletedCommands).toEqual([]);

      // Open again: second preview fails with 500 -> Delete stays disabled, Try again recovers, then confirm delete.
      await contractsRow.hover();
      await contractsRow.locator("button.actions").click();
      await view.getByRole("menuitem", { name: label(labels, "fileRemove") }).click();
      await expect(dialog.locator(".form-error")).toHaveText(
        label(labels, "fileDeletePreviewFailed"),
      );
      await expect(dialog.locator("button.confirm-delete")).toBeDisabled();
      await dialog.locator("button.retry-preview").click();
      await expect(dialog.locator("button.confirm-delete")).toBeEnabled();
      await dialog.locator("button.confirm-delete").click();
      await expect(dialog).toHaveCount(0);

      expect(deletedCommands).toHaveLength(1);
      expect(deletedCommands[0]).toMatchObject({
        envelope: {
          schema_version: 1,
          scope: `library:${LIBRARY_ID}`,
          expected_revision: "v7",
        },
        input: {
          command: "delete_collection",
          library_id: LIBRARY_ID,
          collection_id: "col-contracts-uuid",
          confirmed: true,
        },
      });
      expect(errors).toEqual([]);
    });

    test("move dialog words all four API-S-039 parent refusals and sends per-object expected_revision", async ({
      page,
    }) => {
      const errors = trackErrors(
        page,
        (text, url) => /status of 400/.test(text) && url.includes("/api/v1/files/moves"),
      );
      await page.clock.setFixedTime(NOW);
      await serveShell(page);
      await serveNavigation(page);
      await serveDrive(page);

      await page.route("**/api/v1/navigation/destination*", (route) =>
        route.fulfill({
          json: {
            library_id: LIBRARY_ID,
            collection_id: "col-photos-uuid",
            folder: null,
          },
        }),
      );

      const refusals = [
        ["parent_not_found", "fileMoveParentNotFound"],
        ["parent_not_allowed", "fileMoveParentNotAllowed"],
        ["parent_cycle", "fileMoveParentCycle"],
        ["parent_too_deep", "fileMoveParentTooDeep"],
      ] as const;
      const moveRequests: Record<string, unknown>[] = [];
      let index = 0;
      await page.route("**/api/v1/files/moves", async (route) => {
        moveRequests.push(route.request().postDataJSON() as Record<string, unknown>);
        const current = refusals[index] ?? refusals[0];
        index += 1;
        await route.fulfill({
          status: 400,
          json: {
            code: "invalid_request",
            message: "Refused",
            retryable: false,
            sub_code: current[0],
          },
        });
      });

      await page.goto(`/#/navigation/${LIBRARY_NODE}`);
      await expectElementsDefined(page, ["fs-drive-view"]);
      const view = page.locator("fs-navigation-view fs-drive-view");
      await expect(view).toHaveAttribute("data-state", "ready");

      const pdfRow = view
        .locator(".row")
        .filter({ has: page.locator('.name:text-is("harbour-masterplan-v7.pdf")') });
      await pdfRow.hover();
      await pdfRow.locator("button.actions").click();
      await view.getByRole("menuitem", { name: label(labels, "fileMoveOrCopyItem") }).click();

      const move = view.locator('[role="dialog"]');
      await expect(move).toBeVisible();
      const tree = move.locator("fs-destination-picker");
      await tree.getByRole("treeitem", { name: /Photos/ }).click();
      const start = move.locator("button.start");
      await expect(start).toBeEnabled();

      for (const [, labelKey] of refusals) {
        await start.click();
        await expect(move.locator(".form-error")).toHaveText(label(labels, labelKey));
      }

      expect(moveRequests).toHaveLength(4);
      expect(moveRequests[0]).toMatchObject({
        envelope: {
          schema_version: 1,
          scope: `library:${LIBRARY_ID}`,
          expected_revision: "v4",
        },
        input: {
          library_id: LIBRARY_ID,
          file_id: "f1",
          collection_id: "col-photos-uuid",
        },
      });
      expect(errors).toEqual([]);
    });
  });
}
