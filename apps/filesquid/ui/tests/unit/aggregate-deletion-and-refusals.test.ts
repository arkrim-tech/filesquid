// @vitest-environment node
/**
 * Unit tests for Task UI-F2.24 (UI-S-029, UI-S-002, API-S-039, ADR 042):
 * - `ApiError.sub_code` and HTTP 409 command conflict `sub_code` preservation
 * - `libraryFailure` handling `library_layout_unsupported`
 * - `moveFailureText` wording all four `API-S-039` parent refusals
 * - `ClientAggregateDeletionSource` read-only preview + confirmed delete with per-object revision
 * - `ClientFileSource.collectionMove` sending per-object `expected_revision`
 */
import { describe, expect, it, vi } from "vitest";
import { ApiError, FileSquidClient, errorBody } from "../../src/api/client";
import { commandEnvelope } from "../../src/api/commands";
import {
  ClientAggregateDeletionSource,
  parseDeletionPreview,
} from "../../src/drive/deletion-source";
import {
  CrossLibraryMoveError,
  DestinationUnavailableError,
  DriveActions,
} from "../../src/drive/actions";
import { parseResolvedDestination } from "../../src/imports/destination-source";
import { moveFailureText } from "../../src/files/ops";
import { ClientFileSource } from "../../src/files/source";
import { ClientLibrarySource } from "../../src/libraries/client-source";
import { libraryFailure } from "../../src/libraries/errors";
import labels from "../../src/theme/labels.en.json";
import type { LabelTable } from "../../src/theme/labels";

const LABELS = labels as unknown as LabelTable & Record<string, string>;

function jsonResponse(status: number, body: unknown): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: { "Content-Type": "application/json" },
  });
}

describe("ApiError sub_code and 409 command conflict preservation", () => {
  it("parses known ErrorSubCode values and drops unknown ones", () => {
    expect(
      errorBody({
        code: "conflict",
        retryable: false,
        sub_code: "library_layout_unsupported",
      }),
    ).toEqual({
      code: "conflict",
      retryable: false,
      reason: undefined,
      sub_code: "library_layout_unsupported",
    });

    expect(
      errorBody({
        code: "invalid_request",
        retryable: false,
        sub_code: "parent_too_deep",
      }),
    ).toEqual({
      code: "invalid_request",
      retryable: false,
      reason: undefined,
      sub_code: "parent_too_deep",
    });

    expect(
      errorBody({
        code: "invalid_request",
        retryable: false,
        sub_code: "not_a_real_sub_code",
      }),
    ).toEqual({
      code: "invalid_request",
      retryable: false,
      reason: undefined,
      sub_code: undefined,
    });
  });

  it("carries sub_code on ApiError and preserves it through HTTP 409 command conflicts", async () => {
    const fetchMock = vi.fn<typeof fetch>().mockImplementation(async () =>
      jsonResponse(409, {
        operation_id: "op-1",
        kind: "conflict",
        error: null,
        code: "conflict",
        message: "Made by a development build",
        retryable: false,
        sub_code: "library_layout_unsupported",
      }),
    );
    const client = new FileSquidClient({ baseUrl: "", fetch: fetchMock });
    const envelope = commandEnvelope({
      scope: "location:loc-1",
      expectedRevision: "0",
      operationId: "op-1",
    });
    const outcome = await client.command("/api/v1/libraries/openings", envelope, {
      location_id: "loc-1",
    });
    expect(outcome).toEqual({
      operation_id: "op-1",
      kind: "conflict",
      error: null,
      sub_code: "library_layout_unsupported",
    });

    const source = new ClientLibrarySource(client);
    const error = await source.open("loc-1").catch((e: unknown) => e);
    expect(error).toBeInstanceOf(ApiError);
    expect((error as ApiError).status).toBe(409);
    expect((error as ApiError).sub_code).toBe("library_layout_unsupported");
  });
});

describe("libraryFailure for library_layout_unsupported (ADR 042 Decision 13)", () => {
  it("returns an unsupported-layout failure with the dedicated label on open 409", () => {
    const error = new ApiError(409, "/api/v1/libraries/openings", {
      code: "conflict",
      sub_code: "library_layout_unsupported",
    });
    expect(libraryFailure(error, "open", LABELS, true)).toEqual({
      kind: "unsupported-layout",
      text: LABELS.libraryLayoutUnsupported,
    });
  });

  it("keeps the generic open conflict message for other 409 refusals", () => {
    const error = new ApiError(409, "/api/v1/libraries/openings", { code: "conflict" });
    expect(libraryFailure(error, "open", LABELS, true)).toEqual({
      kind: "message",
      text: LABELS.libraryConflictOpen,
    });
  });
});

describe("moveFailureText for API-S-039 parent refusals", () => {
  it.each([
    ["parent_not_found", "fileMoveParentNotFound"],
    ["parent_not_allowed", "fileMoveParentNotAllowed"],
    ["parent_cycle", "fileMoveParentCycle"],
    ["parent_too_deep", "fileMoveParentTooDeep"],
  ] as const)("maps %s to %s", (subCode, labelKey) => {
    const error = new ApiError(400, "/api/v1/files/moves", {
      code: "invalid_request",
      sub_code: subCode,
    });
    expect(moveFailureText(error, LABELS)).toBe(LABELS[labelKey]);
  });

  it("maps DestinationUnavailableError, conflict, and fallback errors cleanly", () => {
    expect(moveFailureText(new DestinationUnavailableError("copy", 1), LABELS)).toBe(
      LABELS.fileMoveCopyUnavailable,
    );
    expect(
      moveFailureText(new ApiError(409, "/api/v1/files/moves", { code: "conflict" }), LABELS),
    ).toBe(LABELS.fileConflict);
    expect(moveFailureText(new Error("boom"), LABELS)).toBe(LABELS.fileActionFailed);
  });
});

describe("ClientAggregateDeletionSource (API-S-039)", () => {
  it("reads the deletion preview from GET /api/v1/recently-deleted/deletion-preview", async () => {
    const preview = {
      library_id: "lib-1",
      aggregate_id: "agg-1",
      file_count: 12,
      aggregate_count: 3,
      other_aggregates: [{ aggregate_id: "vc-1", title: "Portfolio", kind: "virtual-collection" }],
      other_aggregates_total: 1,
    };
    const request = vi.fn().mockResolvedValue(preview);
    const command = vi.fn();
    const source = new ClientAggregateDeletionSource({ request, command });
    const answer = await source.preview("lib-1", "agg-1");
    expect(request).toHaveBeenCalledWith(
      "/api/v1/recently-deleted/deletion-preview?library_id=lib-1&aggregate_id=agg-1",
      { signal: undefined },
    );
    expect(answer).toEqual(preview);
  });

  it("sends confirmed delete_collection / delete_aggregate with the aggregate expected_revision", async () => {
    const request = vi.fn();
    const command = vi.fn().mockResolvedValue({
      operation_id: "op-1",
      kind: "committed",
      error: null,
      result: { library_id: "lib-1", revision: "v2" },
    });
    const source = new ClientAggregateDeletionSource({ request, command });

    await source.deleteAggregate("lib-1", "col-1", "v4", { kind: "collection" });
    expect(command).toHaveBeenCalledWith(
      "/api/v1/recently-deleted/commands",
      expect.objectContaining({
        schema_version: 1,
        scope: "library:lib-1",
        expected_revision: "v4",
      }),
      {
        command: "delete_collection",
        library_id: "lib-1",
        collection_id: "col-1",
        confirmed: true,
      },
      { signal: undefined },
    );

    await source.deleteAggregate("lib-1", "fld-1", "v2", {
      kind: "folder",
      operationId: "op-keep",
    });
    expect(command).toHaveBeenLastCalledWith(
      "/api/v1/recently-deleted/commands",
      expect.objectContaining({
        schema_version: 1,
        operation_id: "op-keep",
        scope: "library:lib-1",
        expected_revision: "v2",
      }),
      {
        command: "delete_aggregate",
        library_id: "lib-1",
        aggregate_id: "fld-1",
        confirmed: true,
      },
      { signal: undefined },
    );
  });

  it("rejects malformed deletion previews in parseDeletionPreview and ClientAggregateDeletionSource.preview", async () => {
    const base = {
      library_id: "lib-1",
      aggregate_id: "agg-1",
      file_count: 1,
      aggregate_count: 0,
      other_aggregates: [{ aggregate_id: "vc-1", title: "A", kind: "virtual-collection" }],
      other_aggregates_total: 1,
    };
    expect(() => parseDeletionPreview({ ...base, file_count: -1 })).toThrow(TypeError);
    expect(() => parseDeletionPreview({ ...base, aggregate_count: 1.5 })).toThrow(TypeError);
    expect(() => parseDeletionPreview({ ...base, other_aggregates_total: Number.NaN })).toThrow(
      TypeError,
    );
    expect(() => parseDeletionPreview({ ...base, other_aggregates_total: 0 })).toThrow(TypeError);
    const overCap = Array.from({ length: 1001 }, (_, i) => ({
      aggregate_id: `vc-${i}`,
      title: `VC ${i}`,
      kind: "virtual-collection",
    }));
    expect(() =>
      parseDeletionPreview({ ...base, other_aggregates: overCap, other_aggregates_total: 1001 }),
    ).toThrow(TypeError);

    const badClient = {
      request: vi.fn().mockResolvedValue({ ...base, file_count: -1 }),
      command: vi.fn(),
    };
    await expect(
      new ClientAggregateDeletionSource(badClient).preview("lib-1", "agg-1"),
    ).rejects.toThrow(TypeError);
  });
});

describe("cross-library move guard and destination parsing", () => {
  it("refuses a move whose resolved destination belongs to another library with CrossLibraryMoveError", () => {
    const collectionMove = vi.fn();
    const actions = new DriveActions({
      list: vi.fn(),
      rename: vi.fn(),
      remove: vi.fn(),
      restore: vi.fn(),
      collectionMove,
    });
    expect(() =>
      actions.moveOrCopy(
        [
          {
            key: "f-1",
            kind: "file",
            name: "a.pdf",
            fileId: "f-1",
            objectId: "urn:uuid:f-1",
            libraryId: "lib-1",
          },
        ],
        "move",
        { library_id: "lib-2", collection_id: "col-9", folder: null },
      ),
    ).toThrow(CrossLibraryMoveError);
    expect(moveFailureText(new CrossLibraryMoveError(), LABELS)).toBe(
      LABELS.fileMoveDifferentLibrary,
    );
    expect(collectionMove).not.toHaveBeenCalled();
  });

  it("refuses a destination answer with an empty or non-string folder field", () => {
    expect(
      parseResolvedDestination({ library_id: "lib-1", collection_id: "col-1", folder: "" }),
    ).toBeUndefined();
    expect(
      parseResolvedDestination({ library_id: "lib-1", collection_id: "col-1", folder: 42 }),
    ).toBeUndefined();
    expect(
      parseResolvedDestination({ library_id: "lib-1", collection_id: "col-1", folder: null }),
    ).toEqual({ libraryId: "lib-1", collectionId: "col-1" });
    expect(
      parseResolvedDestination({ library_id: "lib-1", collection_id: "col-1", folder: "Trips" }),
    ).toEqual({ libraryId: "lib-1", collectionId: "col-1", folder: "Trips" });
  });
});

describe("ClientFileSource.collectionMove expected_revision", () => {
  it("sends POST /api/v1/files/moves with the file object head revision", async () => {
    const command = vi.fn().mockResolvedValue({
      operation_id: "op-1",
      kind: "committed",
      error: null,
      result: { library_id: "lib-1", object_id: "urn:uuid:f-1", version: "v3" },
    });
    const client = {
      request: vi.fn(),
      read: vi.fn(),
      command,
      upload: vi.fn(),
      mintContentHandle: vi.fn(),
    };
    const source = new ClientFileSource(client);
    await source.collectionMove(
      { library_id: "lib-1" },
      "f-1",
      { collection_id: "col-2", folder: "Trips" },
      { revision: "v2" },
    );
    expect(command).toHaveBeenCalledWith(
      "/api/v1/files/moves",
      expect.objectContaining({
        schema_version: 1,
        scope: "library:lib-1",
        expected_revision: "v2",
      }),
      {
        library_id: "lib-1",
        file_id: "f-1",
        collection_id: "col-2",
        folder: "Trips",
      },
      { signal: undefined },
    );
  });
});
