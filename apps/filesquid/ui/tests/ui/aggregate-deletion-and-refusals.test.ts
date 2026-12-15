// @vitest-environment jsdom
/**
 * UI tests for Task UI-F2.24 (UI-S-029, UI-S-002, API-S-039, ADR 042):
 * - `<fs-library-start>` unsupported-layout refusal (`library_layout_unsupported`)
 * - `<fs-drive-view>` aggregate deletion confirmation dialog (preview loading, counts,
 *   virtual collection list, truncation at 1,000, preview error, Cancel, confirmed delete)
 * - `<fs-drive-view>` move dialog wording all four `API-S-039` parent refusals
 */
import { afterEach, describe, expect, it, vi } from "vitest";
import { ApiError } from "../../src/api/client";
import { defineElements } from "../../src/index";
import type { FsDriveView } from "../../src/components/fs-drive-view";
import type { FsLibraryStart } from "../../src/components/fs-library-start";
import type { AggregateDeletionSource, DeletionPreview } from "../../src/drive/deletion-source";
import { MemoryViewSource } from "../../src/drive/memory-source";
import type { DriveRow } from "../../src/drive/model";
import type { DestinationLookup } from "../../src/imports/directory";
import { LibraryRegistry } from "../../src/libraries/registry";
import { MemoryNavigationSource } from "../../src/navigation/source";
import { NavigationStore } from "../../src/navigation/store";
import { DEFAULT_PREFERENCES } from "../../src/preferences/model";
import { PreferencesService } from "../../src/preferences/service";
import { MemoryPreferencesSource } from "../../src/preferences/source";
import labels from "../../src/theme/labels.en.json";
import type { LabelTable } from "../../src/theme/labels";
import { FakeLibrarySource } from "../support/library-fakes";

defineElements();

const LABELS = labels as unknown as LabelTable & Record<string, string>;

const flush = () => new Promise((resolve) => setTimeout(resolve, 0));

/** Return the single matching element inside `root`'s shadow root or throw. */
function one<T extends Element>(host: HTMLElement, selector: string): T {
  const found = host.shadowRoot?.querySelector<T>(selector);
  if (!found) throw new Error(`Expected ${selector}`);
  return found;
}

/** Return the matching menu item button inside `host`'s shadow root or throw. */
function menuItem(host: HTMLElement, text: string): HTMLButtonElement {
  const items = [
    ...(host.shadowRoot?.querySelectorAll<HTMLButtonElement>('[role="menuitem"]') ?? []),
  ];
  const found = items.find((btn) => btn.textContent?.includes(text));
  if (!found) throw new Error(`Expected menuitem containing ${text}`);
  return found;
}

afterEach(() => {
  document.body.innerHTML = "";
});

describe("<fs-library-start> unsupported-layout refusal (library_layout_unsupported)", () => {
  it("shows plain-words message, Create library and Choose another folder, and no retry loop", async () => {
    const source = new FakeLibrarySource();
    source.recent = vi.fn().mockResolvedValue({
      libraries: [
        {
          library_id: "lib-existing",
          name: "Existing",
          last_opened_at: "2026-12-10T00:00:00Z",
          free_bytes: 1000,
          free_bytes_reason: null,
          open: true,
        },
      ],
    });
    const choose = vi.fn().mockResolvedValue({ outcome: "chosen", location_id: "loc-old" });
    source.chooseLocation = choose;
    const open = vi.fn().mockRejectedValue(
      new ApiError(409, "/api/v1/libraries/openings", {
        code: "conflict",
        sub_code: "library_layout_unsupported",
      }),
    );
    source.open = open;

    const page = document.createElement("fs-library-start") as FsLibraryStart;
    page.configure({ labels: LABELS, source, registry: new LibraryRegistry() });
    document.body.append(page);
    await flush();

    one<HTMLButtonElement>(page, 'button[data-action="open"]').click();
    await flush();
    await flush();

    expect(open).toHaveBeenCalledTimes(1);
    const refusal = one<HTMLElement>(page, '[role="alert"]');
    expect(refusal.textContent).toContain(LABELS.libraryLayoutUnsupported);
    const createAction = one<HTMLButtonElement>(page, 'button[data-action="create-library"]');
    const chooseAction = one<HTMLButtonElement>(
      page,
      'button[data-action="choose-another-folder"]',
    );
    expect(createAction.textContent).toBe(LABELS.libraryCreate);
    expect(chooseAction.textContent).toBe(LABELS.libraryChooseAnotherFolder);
    expect(page.shadowRoot?.activeElement).toBe(createAction);
    expect(one<HTMLElement>(page, "fs-states").hasAttribute("hidden")).toBe(true);

    choose.mockResolvedValueOnce({ outcome: "cancelled" });
    chooseAction.click();
    await flush();
    expect(choose).toHaveBeenCalledTimes(2);
    expect(choose).toHaveBeenLastCalledWith("open");
    expect(open).toHaveBeenCalledTimes(1);
  });

  it("refuses recover with library_layout_unsupported and restarts recover with rebuild on Choose another folder", async () => {
    const source = new FakeLibrarySource();
    source.recent = vi.fn().mockResolvedValue({
      libraries: [
        {
          library_id: "lib-existing",
          name: "Existing",
          last_opened_at: "2026-12-10T00:00:00Z",
          free_bytes: 1000,
          free_bytes_reason: null,
          open: true,
        },
      ],
    });
    const choose = vi
      .fn()
      .mockResolvedValueOnce({ outcome: "chosen", location_id: "loc-old" })
      .mockResolvedValueOnce({ outcome: "chosen", location_id: "loc-new" });
    source.chooseLocation = choose;
    const open = vi
      .fn()
      .mockRejectedValueOnce(
        new ApiError(409, "/api/v1/libraries/openings", {
          code: "conflict",
          sub_code: "library_layout_unsupported",
        }),
      )
      .mockResolvedValueOnce({
        library_id: "lib-recovered",
        ocfl_version: "1.1",
        object_count: 3,
        revision: "v1",
      });
    source.open = open;
    const rebuild = vi.fn().mockResolvedValue({ job_id: "job-1", started: true });
    source.rebuild = rebuild;
    const navigate = vi.fn();

    const page = document.createElement("fs-library-start") as FsLibraryStart;
    page.configure({ labels: LABELS, source, registry: new LibraryRegistry(), navigate });
    document.body.append(page);
    await flush();

    one<HTMLButtonElement>(page, 'button[data-action="recover"]').click();
    await flush();
    await flush();

    one<HTMLButtonElement>(page, 'button[data-action="choose-another-folder"]').click();
    await flush();
    await flush();
    await flush();

    expect(open).toHaveBeenCalledTimes(2);
    expect(rebuild).toHaveBeenCalledWith("lib-recovered", "v1");
    expect(navigate).toHaveBeenCalledWith("#/library/lib-recovered/recover/job-1");
  });

  it("Create library button starts the create flow", async () => {
    const source = new FakeLibrarySource();
    source.recent = vi.fn().mockResolvedValue({
      libraries: [
        {
          library_id: "lib-existing",
          name: "Existing",
          last_opened_at: "2026-12-10T00:00:00Z",
          free_bytes: 1000,
          free_bytes_reason: null,
          open: true,
        },
      ],
    });
    const choose = vi
      .fn()
      .mockResolvedValueOnce({ outcome: "chosen", location_id: "loc-old" })
      .mockResolvedValueOnce({ outcome: "cancelled" });
    source.chooseLocation = choose;
    source.open = vi.fn().mockRejectedValue(
      new ApiError(409, "/api/v1/libraries/openings", {
        code: "conflict",
        sub_code: "library_layout_unsupported",
      }),
    );

    const page = document.createElement("fs-library-start") as FsLibraryStart;
    page.configure({ labels: LABELS, source, registry: new LibraryRegistry() });
    document.body.append(page);
    await flush();

    one<HTMLButtonElement>(page, 'button[data-action="open"]').click();
    await flush();
    await flush();

    one<HTMLButtonElement>(page, 'button[data-action="create-library"]').click();
    await flush();
    expect(choose).toHaveBeenLastCalledWith("create");
  });
});

function makeDriveView(options: {
  rows: DriveRow[];
  deletions?: AggregateDeletionSource;
  files?: Record<string, unknown>;
  destinationLookup?: DestinationLookup;
}): FsDriveView {
  const source = new MemoryViewSource(new Map([["lib-node", { all: options.rows }]]));
  const navigation = new MemoryNavigationSource({
    node: "repo",
    kind: "repository",
    name: null,
    children: [
      {
        node: "lib-node",
        kind: "library",
        name: "My Library",
        children: [{ node: "col-node", kind: "collection", name: "Archive" }],
      },
    ],
  });
  const preferences = new PreferencesService({
    source: new MemoryPreferencesSource(DEFAULT_PREFERENCES),
    navigation: new NavigationStore({}),
  });
  const view = document.createElement("fs-drive-view") as FsDriveView;
  view.configure({
    labels: LABELS,
    source,
    preferences,
    navigation,
    files: options.files as never,
    deletions: options.deletions,
    destinationLookup: options.destinationLookup,
  });
  view.heading = "My Library";
  view.node = "lib-node";
  document.body.append(view);
  return view;
}

describe("<fs-drive-view> deletion warning on built remove control (UI-F2.8, API-S-039)", () => {
  const folderRow: DriveRow = {
    key: "col-node",
    kind: "folder",
    name: "Archive",
    node: "col-node",
    nodeKind: "collection",
    libraryId: "lib-1",
    aggregateId: "col-uuid-1",
  };

  it("disables Delete until preview loads, shows counts and virtual collections, and confirms", async () => {
    let resolvePreview!: (value: DeletionPreview) => void;
    const previewPromise = new Promise<DeletionPreview>((resolve) => {
      resolvePreview = resolve;
    });
    const deletions: AggregateDeletionSource = {
      preview: vi.fn().mockReturnValue(previewPromise),
      deleteAggregate: vi.fn().mockResolvedValue({
        operation_id: "op-del",
        kind: "committed",
        error: null,
      }),
    };
    const files = {
      list: vi.fn().mockResolvedValue({ version: "v3", entries: [], next_cursor: null }),
      rename: vi.fn(),
      remove: vi.fn(),
      restore: vi.fn(),
    };
    const view = makeDriveView({ rows: [folderRow], deletions, files });
    await flush();

    one<HTMLButtonElement>(view, ".row button.actions").click();
    await flush();
    menuItem(view, LABELS.fileRemove).click();
    await flush();

    const dialog = one<HTMLElement>(view, '[role="dialog"]');
    const cancelBtn = one<HTMLButtonElement>(view, '[role="dialog"] button.cancel');
    const confirmBtn = one<HTMLButtonElement>(view, '[role="dialog"] button.confirm-delete');
    expect(view.shadowRoot?.activeElement).toBe(cancelBtn);
    expect(confirmBtn.disabled).toBe(true);
    expect(dialog.textContent).toContain(LABELS.fileDeletePreviewLoading);

    resolvePreview({
      library_id: "lib-1",
      aggregate_id: "col-uuid-1",
      file_count: 5,
      aggregate_count: 2,
      other_aggregates: [
        { aggregate_id: "vc-1", title: "Favourites", kind: "virtual-collection" },
        { aggregate_id: "vc-2", title: "Exhibition 2026", kind: "virtual-collection" },
      ],
      other_aggregates_total: 2,
    });
    await flush();
    await flush();

    expect(confirmBtn.disabled).toBe(false);
    expect(dialog.textContent).toContain("5 files");
    expect(dialog.textContent).toContain("2 folders");
    expect(dialog.textContent).toContain("Favourites");
    expect(dialog.textContent).toContain("Exhibition 2026");

    confirmBtn.click();
    await flush();
    await flush();

    expect(files.list).toHaveBeenCalledWith(
      { library_id: "lib-1", object_id: "urn:uuid:col-uuid-1", prefix: "" },
      null,
      1,
    );
    expect(deletions.deleteAggregate).toHaveBeenCalledWith(
      "lib-1",
      "col-uuid-1",
      "v3",
      expect.objectContaining({ kind: "collection" }),
    );
    expect(view.shadowRoot?.querySelector('[role="dialog"]')).toBeNull();
  });

  it("shows truncation notice with total when other_aggregates_total exceeds 1,000, and Cancel sends no delete", async () => {
    const deletions: AggregateDeletionSource = {
      preview: vi.fn().mockResolvedValue({
        library_id: "lib-1",
        aggregate_id: "col-uuid-1",
        file_count: 1,
        aggregate_count: 0,
        other_aggregates: [
          { aggregate_id: "vc-1", title: "Gallery One", kind: "virtual-collection" },
        ],
        other_aggregates_total: 1250,
      }),
      deleteAggregate: vi.fn(),
    };
    const files = {
      list: vi.fn().mockResolvedValue({ version: "v1", entries: [], next_cursor: null }),
      rename: vi.fn(),
      remove: vi.fn(),
      restore: vi.fn(),
    };
    const view = makeDriveView({ rows: [folderRow], deletions, files });
    await flush();

    one<HTMLButtonElement>(view, ".row button.actions").click();
    await flush();
    menuItem(view, LABELS.fileRemove).click();
    await flush();
    await flush();

    const dialog = one<HTMLElement>(view, '[role="dialog"]');
    expect(dialog.textContent).toContain("1,000");
    expect(dialog.textContent).toContain("1,250");

    one<HTMLButtonElement>(view, '[role="dialog"] button.cancel').click();
    await flush();
    expect(deletions.deleteAggregate).not.toHaveBeenCalled();
    expect(view.shadowRoot?.querySelector('[role="dialog"]')).toBeNull();
  });

  it("keeps Delete disabled on preview failure, offers Try again, and recovers when retry succeeds", async () => {
    const preview = vi
      .fn()
      .mockRejectedValueOnce(
        new ApiError(503, "/api/v1/recently-deleted/deletion-preview", { code: "unavailable" }),
      )
      .mockResolvedValueOnce({
        library_id: "lib-1",
        aggregate_id: "col-uuid-1",
        file_count: 2,
        aggregate_count: 1,
        other_aggregates: [],
        other_aggregates_total: 0,
      });
    const deletions: AggregateDeletionSource = {
      preview,
      deleteAggregate: vi.fn(),
    };
    const files = {
      list: vi.fn(),
      rename: vi.fn(),
      remove: vi.fn(),
      restore: vi.fn(),
    };
    const view = makeDriveView({ rows: [folderRow], deletions, files });
    await flush();

    one<HTMLButtonElement>(view, ".row button.actions").click();
    await flush();
    menuItem(view, LABELS.fileRemove).click();
    await flush();
    await flush();

    const confirmBtn = one<HTMLButtonElement>(view, '[role="dialog"] button.confirm-delete');
    const retryBtn = one<HTMLButtonElement>(view, '[role="dialog"] button.retry-preview');
    expect(confirmBtn.disabled).toBe(true);
    expect(retryBtn.hidden).toBe(false);
    expect(one<HTMLElement>(view, '[role="dialog"] .form-error').textContent).toBe(
      LABELS.fileDeletePreviewFailed,
    );

    retryBtn.click();
    await flush();
    await flush();
    expect(confirmBtn.disabled).toBe(false);
    expect(retryBtn.hidden).toBe(true);
    expect(deletions.deleteAggregate).not.toHaveBeenCalled();
  });

  it("keeps dialog open on confirmed-delete failure, re-enables Delete, and reuses operationId on retry", async () => {
    const deleteAggregate = vi
      .fn()
      .mockRejectedValueOnce(
        new ApiError(409, "/api/v1/recently-deleted/commands", { code: "conflict" }),
      )
      .mockResolvedValueOnce({ operation_id: "op-ok", kind: "committed", error: null });
    const deletions: AggregateDeletionSource = {
      preview: vi.fn().mockResolvedValue({
        library_id: "lib-1",
        aggregate_id: "col-uuid-1",
        file_count: 1,
        aggregate_count: 0,
        other_aggregates: [],
        other_aggregates_total: 0,
      }),
      deleteAggregate,
    };
    const files = {
      list: vi.fn().mockResolvedValue({ version: "v5", entries: [], next_cursor: null }),
      rename: vi.fn(),
      remove: vi.fn(),
      restore: vi.fn(),
    };
    const view = makeDriveView({ rows: [folderRow], deletions, files });
    await flush();

    one<HTMLButtonElement>(view, ".row button.actions").click();
    await flush();
    menuItem(view, LABELS.fileRemove).click();
    await flush();
    await flush();

    const confirmBtn = one<HTMLButtonElement>(view, '[role="dialog"] button.confirm-delete');
    confirmBtn.click();
    await flush();
    await flush();

    expect(view.shadowRoot?.querySelector('[role="dialog"]')).not.toBeNull();
    expect(one<HTMLElement>(view, '[role="dialog"] .form-error').textContent).toBe(
      LABELS.fileActionFailed,
    );
    expect(confirmBtn.disabled).toBe(false);

    confirmBtn.click();
    await flush();
    await flush();

    expect(deleteAggregate).toHaveBeenCalledTimes(2);
    const firstOp = (deleteAggregate.mock.calls[0]?.[3] as { operationId?: string } | undefined)
      ?.operationId;
    const secondOp = (deleteAggregate.mock.calls[1]?.[3] as { operationId?: string } | undefined)
      ?.operationId;
    expect(typeof firstOp).toBe("string");
    expect(secondOp).toBe(firstOp);
    expect(view.shadowRoot?.querySelector('[role="dialog"]')).toBeNull();
  });

  it("aborts an in-flight preview request on Escape and on disconnect", async () => {
    const signals: AbortSignal[] = [];
    const deletions: AggregateDeletionSource = {
      preview: vi.fn((_lib, _agg, opts) => {
        if (opts?.signal) signals.push(opts.signal);
        return new Promise<DeletionPreview>(() => undefined);
      }),
      deleteAggregate: vi.fn(),
    };
    const files = {
      list: vi.fn(),
      rename: vi.fn(),
      remove: vi.fn(),
      restore: vi.fn(),
    };
    const view = makeDriveView({ rows: [folderRow], deletions, files });
    await flush();

    one<HTMLButtonElement>(view, ".row button.actions").click();
    await flush();
    menuItem(view, LABELS.fileRemove).click();
    await flush();

    const dialog = one<HTMLElement>(view, '[role="dialog"]');
    dialog.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
    expect(signals[0]?.aborted).toBe(true);

    one<HTMLButtonElement>(view, ".row button.actions").click();
    await flush();
    menuItem(view, LABELS.fileRemove).click();
    await flush();
    view.remove();
    expect(signals[1]?.aborted).toBe(true);
  });
});

describe("<fs-drive-view> move dialog parent refusals (API-S-039)", () => {
  const fileRow: DriveRow = {
    key: "f-1",
    kind: "file",
    name: "report.pdf",
    fileId: "f-1",
    objectId: "urn:uuid:f-1",
    libraryId: "lib-1",
    mediaType: "application/pdf",
    size: 1024,
    modified: "2026-12-10T00:00:00Z",
  };

  it.each([
    ["parent_not_found", "fileMoveParentNotFound"],
    ["parent_not_allowed", "fileMoveParentNotAllowed"],
    ["parent_cycle", "fileMoveParentCycle"],
    ["parent_too_deep", "fileMoveParentTooDeep"],
  ] as const)("words %s refusal in the move dialog", async (subCode, labelKey) => {
    const files = {
      list: vi.fn().mockResolvedValue({ version: "v2", entries: [], next_cursor: null }),
      rename: vi.fn(),
      remove: vi.fn(),
      restore: vi.fn(),
      collectionMove: vi.fn().mockRejectedValue(
        new ApiError(400, "/api/v1/files/moves", {
          code: "invalid_request",
          sub_code: subCode,
        }),
      ),
    };
    const destinationLookup = vi.fn().mockResolvedValue({
      libraryId: "lib-1",
      collectionId: "col-uuid-1",
    });
    const view = makeDriveView({ rows: [fileRow], files, destinationLookup });
    await flush();

    one<HTMLButtonElement>(view, ".row button.actions").click();
    await flush();
    menuItem(view, LABELS.fileMoveOrCopyItem).click();
    await flush();
    await flush();

    const picker = one<HTMLElement>(view, '[role="dialog"] fs-destination-picker');
    picker.dispatchEvent(
      new CustomEvent("fs-destination-change", {
        detail: { node: "col-node", trail: ["My Library", "Archive"] },
        bubbles: true,
        composed: true,
      }),
    );
    Object.defineProperty(picker, "selected", {
      value: { node: "col-node", trail: ["My Library", "Archive"] },
      configurable: true,
    });
    await flush();

    one<HTMLButtonElement>(view, '[role="dialog"] button.start').click();
    await flush();
    await flush();

    expect(one<HTMLElement>(view, '[role="dialog"] .form-error').textContent).toBe(
      LABELS[labelKey],
    );
    expect(view.shadowRoot?.querySelector('[role="dialog"]')).not.toBeNull();
  });
});
