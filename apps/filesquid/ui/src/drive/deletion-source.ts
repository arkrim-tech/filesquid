/**
 * Aggregate deletion preview and confirmed deletion (UI-F2.24, API-S-039, ADR 042 Decision 8):
 * reads the read-only preview (`GET /api/v1/recently-deleted/deletion-preview`) and submits a
 * confirmed deletion command (`POST /api/v1/recently-deleted/commands`) carrying the aggregate
 * object's head version as `expected_revision` and `confirmed: true`.
 */
import { ApiError, type FileSquidClient } from "../api/client";
import { commandEnvelope, type CommandAnswer } from "../api/commands";
import type { components } from "../api/schema";

/** Another aggregate (virtual collection) that lists an affected file. */
export type OtherAggregateRef = components["schemas"]["OtherAggregateRef"];

/** Answer of `GET /api/v1/recently-deleted/deletion-preview` (API-S-039). */
export type DeletionPreview = components["schemas"]["DeletionPreview"];

/** Outcome of `POST /api/v1/recently-deleted/commands`. */
export type RecentlyDeletedCommandOutcome = components["schemas"]["RecentlyDeletedCommandOutcome"];

/** Bound on `other_aggregates` entries returned by the deletion preview (ADR 042 Decision 8). */
export const DELETION_PREVIEW_OTHERS_CAP = 1_000;

/** Options for reading a deletion preview. */
export interface DeletionPreviewOptions {
  /** Cancels the read when the dialog closes. */
  readonly signal?: AbortSignal;
}

/** Options for confirming an aggregate deletion. */
export interface DeleteAggregateOptions {
  /** Whether the target is a collection (`delete_collection`) or another aggregate (`delete_aggregate`). */
  readonly kind?: "collection" | "folder";
  /** Operation id to reuse when retrying; a new one is generated when omitted. */
  readonly operationId?: string;
  /** Cancels the command request. */
  readonly signal?: AbortSignal;
}

/** Everything the aggregate deletion confirmation flow asks of the API. */
export interface AggregateDeletionSource {
  /** Read the deletion preview for a collection or folder aggregate. Reads. */
  preview(
    libraryId: string,
    aggregateId: string,
    options?: DeletionPreviewOptions,
  ): Promise<DeletionPreview>;
  /** Delete a collection or folder aggregate after explicit confirmation. Writes. */
  deleteAggregate(
    libraryId: string,
    aggregateId: string,
    expectedRevision: string,
    options?: DeleteAggregateOptions,
  ): Promise<CommandAnswer>;
}

/** The part of `FileSquidClient` the deletion source needs (injectable in tests). */
export type AggregateDeletionClient = Pick<FileSquidClient, "request" | "command">;

const PREVIEW_PATH = "/api/v1/recently-deleted/deletion-preview";
const COMMANDS_PATH = "/api/v1/recently-deleted/commands";

/** True for a plain object. */
function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** True for a valid `OtherAggregateRef`. */
function isOtherAggregate(value: unknown): value is OtherAggregateRef {
  return (
    isRecord(value) &&
    typeof value.aggregate_id === "string" &&
    typeof value.title === "string" &&
    typeof value.kind === "string"
  );
}

/** True for a non-negative safe integer count. */
function isCount(value: unknown): value is number {
  return typeof value === "number" && Number.isSafeInteger(value) && value >= 0;
}

/**
 * Validate a deletion preview payload against the API contract. Pure.
 *
 * @param value Parsed JSON body of `GET /api/v1/recently-deleted/deletion-preview`.
 * @returns The validated preview.
 * @throws TypeError when the answer breaks the contract.
 */
export function parseDeletionPreview(value: unknown): DeletionPreview {
  if (
    !isRecord(value) ||
    typeof value.library_id !== "string" ||
    typeof value.aggregate_id !== "string" ||
    !isCount(value.file_count) ||
    !isCount(value.aggregate_count) ||
    !Array.isArray(value.other_aggregates) ||
    !value.other_aggregates.every(isOtherAggregate) ||
    !isCount(value.other_aggregates_total) ||
    value.other_aggregates.length > value.other_aggregates_total ||
    value.other_aggregates.length > DELETION_PREVIEW_OTHERS_CAP
  ) {
    throw new TypeError(`${PREVIEW_PATH} answered a value that breaks the contract`);
  }
  return value as unknown as DeletionPreview;
}

/** An {@link AggregateDeletionSource} over `FileSquidClient`. */
export class ClientAggregateDeletionSource implements AggregateDeletionSource {
  /** @param client The API client. */
  constructor(private readonly client: AggregateDeletionClient) {}

  /**
   * Read the deletion preview (`GET /api/v1/recently-deleted/deletion-preview`). Network I/O.
   *
   * @param libraryId The library UUID.
   * @param aggregateId The collection or folder aggregate UUID.
   * @param options Abort signal.
   * @returns The counts and list of other aggregates (virtual collections).
   * @throws ApiError when the API refuses.
   * @throws TypeError when the answer breaks the contract.
   */
  async preview(
    libraryId: string,
    aggregateId: string,
    options: DeletionPreviewOptions = {},
  ): Promise<DeletionPreview> {
    const params = new URLSearchParams({ library_id: libraryId, aggregate_id: aggregateId });
    const answer = await this.client.request<unknown>(`${PREVIEW_PATH}?${params.toString()}`, {
      signal: options.signal,
    });
    return parseDeletionPreview(answer);
  }

  /**
   * Delete a collection or folder aggregate with explicit confirmation
   * (`POST /api/v1/recently-deleted/commands`). Network I/O.
   *
   * @param libraryId The library UUID.
   * @param aggregateId The aggregate UUID.
   * @param expectedRevision The aggregate object's head version as last read.
   * @param options Aggregate kind and abort signal.
   * @returns The committed command outcome.
   * @throws ApiError when the API refuses, including 409 `conflict`.
   * @throws TypeError when the answer is not a committed outcome.
   */
  async deleteAggregate(
    libraryId: string,
    aggregateId: string,
    expectedRevision: string,
    options: DeleteAggregateOptions = {},
  ): Promise<CommandAnswer> {
    const envelope = commandEnvelope({
      scope: `library:${libraryId}`,
      expectedRevision,
      operationId: options.operationId,
    });
    const input =
      options.kind === "collection"
        ? {
            command: "delete_collection" as const,
            library_id: libraryId,
            collection_id: aggregateId,
            confirmed: true,
          }
        : {
            command: "delete_aggregate" as const,
            library_id: libraryId,
            aggregate_id: aggregateId,
            confirmed: true,
          };
    const answer = await this.client.command(COMMANDS_PATH, envelope, input, {
      signal: options.signal,
    });
    if (answer.kind === "conflict") {
      throw new ApiError(409, COMMANDS_PATH, {
        code: "conflict",
        ...(answer.sub_code ? { sub_code: answer.sub_code } : {}),
      });
    }
    if (answer.kind !== "committed") {
      throw new TypeError(`${COMMANDS_PATH} answered ${answer.kind}, not a committed outcome`);
    }
    return answer;
  }
}
