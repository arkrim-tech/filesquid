/**
 * FileSquid API client.
 *
 * Every UI reaches FileSquid only through this client (FileSquid U-16, UI-S-012). It hides
 * which host answers: `filesquid-server` over HTTP and WebSocket, or the desktop host through
 * the `filesquid://` custom URI scheme and Tauri events (ADR 030). {@link selectHostAdapter}
 * picks the adapter at run time. Its interface is `request()` (JSON), `read()` (bytes, with
 * ranges), `command()` and `upload()` (mutations that return a `CommandOutcome`) and
 * `subscribe()` (push events), plus typed shortcuts for existing routes.
 *
 * Authorisation is deny-by-default (API-S-004): every request made with a known token carries
 * `Authorization: Bearer <token>`, and the event channel WebSocket offers that token as the
 * subprotocol `filesquid.bearer.<token>`. The client keeps no copy of the token: it asks its
 * token source on every call, never stores, logs or renders it, and never puts it in an error.
 */
import {
  commandOutcome,
  conflictOutcome,
  parseContentRange,
  rangeHeader,
  type ByteRange,
  type CommandAnswer,
  type CommandEnvelope,
  type ContentRange,
} from "./commands";
import type { CompleteList } from "./complete-list";
import type { components, operations } from "./schema";

/** Process health payload, generated from the API contract. */
export type HealthStatus = components["schemas"]["HealthStatus"];

/** One push event from the API event channel. */
export type ApiEvent = components["schemas"]["ApiEvent"];

/** The host descriptor, generated from the API contract (`GET /api/v1/host`, API-S-020). */
export type HostDescriptor = components["schemas"]["HostDescriptor"];

/**
 * The `input` part of `PUT /api/v1/files/upload` (API-S-026, API-S-035, API-F2.13), generated
 * from the API contract: the library, the facts the client provides about the file (name and
 * its Unicode normalisation form, declared size, media type, last-modified time) and, for new
 * content of an existing file, its `file_id`. There is no logical path: the API stores the
 * file in its own object.
 */
export type FileUploadQuery = components["schemas"]["UploadInput"];

/** The version an upload published in the file's own object, generated from the API contract. */
export type UploadCommit = components["schemas"]["UploadCommit"];

/** One page of one level of the navigation tree (API-S-021), as the contract defines it. */
export type NavigationPageBody = components["schemas"]["NavigationPage"];

/** Payload of the `navigation.change` event, as the contract defines it. */
export type NavigationChangeBody = components["schemas"]["NavigationChange"];

/** Query of `GET /api/v1/navigation` (node, cursor, limit); every field is optional. */
export type NavigationQuery = NonNullable<operations["listNavigation"]["parameters"]["query"]>;

/** Error code of a failed request, generated from the API contract. */
export type ErrorCode = components["schemas"]["ErrorCode"];

/** Why the authorisation layer refused a call, generated from the API contract. */
export type DenialReason = components["schemas"]["DenialReason"];

/** Rule sub-code of a refusal, generated from the API contract. */
export type ErrorSubCode = components["schemas"]["ErrorSubCode"];

/** Body of every failed API request, generated from the API contract. */
export type ApiErrorBody = components["schemas"]["ApiError"];

/** Callback for push events. */
export type EventListener = (event: ApiEvent) => void;

/** Monitor health report (`GET /api/v1/admin/health`). */
export type HealthReport = components["schemas"]["HealthReport"];
/** One reason behind the overall health status, with machine-readable codes when it has any. */
export type HealthReason = components["schemas"]["HealthReason"];
/** One live or recently finished process. */
export type ProcessView = components["schemas"]["ProcessView"];
/** One activity journal entry. */
export type JournalEntry = components["schemas"]["JournalEntry"];
/** One page of journal entries. */
export type JournalPage = components["schemas"]["JournalPage"];
/** Journal entry outcome. */
export type Outcome = components["schemas"]["Outcome"];
/** Journal entry level. */
export type Level = components["schemas"]["Level"];
/** Metric name to value (same values as Prometheus `/metrics`). */
export type MetricsSnapshot = Record<string, number>;
/** Open OCFL validation findings, the schedule and each open library's runs (API-S-022). */
export type FindingsView = components["schemas"]["FindingsView"];
/** One open OCFL validation finding; `location` is null when the caller may not read it. */
export type FindingView = components["schemas"]["FindingView"];
/** One open library's validation state: running, last run and next scheduled run. */
export type LibraryRuns = components["schemas"]["LibraryRuns"];
/** One finished validation run. */
export type RunView = components["schemas"]["RunView"];
/** How a validation run ended. */
export type RunOutcome = components["schemas"]["RunOutcome"];
/** The schedule and object cap of validation runs. */
export type ValidationSettings = components["schemas"]["ValidationSettings"];
/** Which library to validate (every open one when absent) and whether to start from the start. */
export type RunRequest = components["schemas"]["RunRequest"];
/** The libraries whose validation run started, and those refused with their error code. */
export type RunAccepted = components["schemas"]["RunAccepted"];

/** A journal entry as the journal routes answer it: with its PROV-O link and, on request, the file's name. */
export type JournalEntryView = components["schemas"]["JournalEntryView"];
/** The PROV-O link of a journal entry, or its journal-only mark (API-S-031). */
export type ProvenanceLink = components["schemas"]["ProvenanceLink"];
/** One page of journal entries with their PROV-O links, newest or oldest first. */
export type JournalViewPage = components["schemas"]["JournalViewPage"];
/** A batch of client events for `POST /api/v1/client-events` (API-S-030). */
export type ClientEventsRequest = components["schemas"]["ClientEventsRequest"];
/** The route's acknowledgement of a batch: the client event IDs and the credential's principal. */
export type ClientEventsAck = components["schemas"]["ClientEventsAck"];

/** Filters for journal queries and exports; every field is optional. */
export interface JournalFilters {
  /** Earliest time, RFC 3339. */
  from?: string;
  /** Latest time, RFC 3339. */
  to?: string;
  /** Exact actor. */
  actor?: string;
  /** Exact operation, for example `ocfl.commit`. */
  operation?: string;
  /** Exact outcome. */
  outcome?: Outcome;
  /** Exact level. */
  level?: Level;
  /** Exact process id. */
  process?: string;
  /** A library ID among the entry's targets. */
  library?: string;
  /** An object ID: the object of the entry's object reference, or one of its targets. */
  object?: string;
  /** A file ID (a UUID): the same as `object=urn:uuid:<file>`; not together with `object`. */
  file?: string;
  /** Exact operation ID, shared by every entry and version of one operation. */
  operation_id?: string;
  /** Cursor from the previous page (the next entries in the order asked for). */
  after?: number;
  /** Page size. */
  limit?: number;
  /** `desc` for newest first (the Monitor dashboard, the Logs view); `asc` (default) otherwise. */
  order?: "asc" | "desc";
  /** Add the display name of the file each entry names, for display only (journal pages). */
  names?: boolean;
  /** `jsonl` (default) or `csv` (exports only). */
  format?: "jsonl" | "csv";
}

/** Response header naming the cursor to continue a truncated journal export. */
const NEXT_CURSOR_HEADER = "X-Journal-Next-Cursor";
/** Export requests followed at most (each up to 1 000 000 entries on the server). */
const MAX_EXPORT_REQUESTS = 10;

/** Subprotocol of the event channel; the server selects it on a successful upgrade. */
export const EVENTS_SUBPROTOCOL = "filesquid.events.v1";
/** Prefix of the subprotocol that carries the bearer token on a browser WebSocket. */
const BEARER_SUBPROTOCOL_PREFIX = "filesquid.bearer.";
/** HTTP status of a `conflict` answer: the command's expected revision did not match. */
const HTTP_CONFLICT = 409;
/** HTTP status of a partial (ranged) answer. */
const HTTP_PARTIAL = 206;
/** HTTP status of an answer with no body. */
const HTTP_NO_CONTENT = 204;

/** Literal {@link DenialReason} values; only checked, then used through {@link DENIAL_REASONS}. */
const DENIAL_REASON_VALUES = [
  "missing_credentials",
  "invalid_credentials",
  "not_permitted",
] as const satisfies readonly DenialReason[];
/** Every {@link DenialReason} the contract defines, for validating response bodies at run time. */
const DENIAL_REASONS: CompleteList<DenialReason, typeof DENIAL_REASON_VALUES> =
  DENIAL_REASON_VALUES;
/** Literal {@link ErrorCode} values; only checked, then used through {@link ERROR_CODES}. */
const ERROR_CODE_VALUES = [
  "invalid_request",
  "unauthorized",
  "forbidden",
  "not_found",
  "method_not_allowed",
  "conflict",
  "payload_too_large",
  "range_not_satisfiable",
  "rate_limited",
  "internal",
  "unavailable",
] as const satisfies readonly ErrorCode[];
/** Every {@link ErrorCode} the contract defines, for validating response bodies at run time. */
const ERROR_CODES: CompleteList<ErrorCode, typeof ERROR_CODE_VALUES> = ERROR_CODE_VALUES;
/** Literal {@link ErrorSubCode} values; only checked, then used through {@link ERROR_SUB_CODES}. */
const ERROR_SUB_CODE_VALUES = [
  "destination_required",
  "collection_not_found",
  "path_suffix_exhausted",
  "restore_name_exhausted",
  "name_too_long",
  "invalid_path",
  "confirmation_required",
  "aggregate_not_empty",
  "library_layout_unsupported",
  "parent_not_found",
  "parent_not_allowed",
  "parent_cycle",
  "parent_too_deep",
] as const satisfies readonly ErrorSubCode[];
/** Every {@link ErrorSubCode} the contract defines, for validating response bodies at run time. */
const ERROR_SUB_CODES: CompleteList<ErrorSubCode, typeof ERROR_SUB_CODE_VALUES> =
  ERROR_SUB_CODE_VALUES;
/** Path of the content handle mint (API-S-018). */
const CONTENT_HANDLES_PATH = "/api/v1/content-handles";
/** Path prefix of the content route; a handle's URL is this plus the handle. */
const CONTENT_ROUTE = "/api/v1/content/";
/** A content handle: 256 random bits as 43 base64url characters without padding. */
const HANDLE_CHARS = /^[A-Za-z0-9_-]{43}$/;
/** RFC 7230 `token`: the only characters both a header value and a subprotocol accept here. */
const TOKEN_CHARS = /^[!#$%&'*+.^_`|~0-9A-Za-z-]+$/;

/**
 * Build the query string of a navigation listing: the node, cursor and limit that are given,
 * in that order, URL-encoded and otherwise unchanged (handle and cursor are opaque). Pure.
 *
 * @param query The listing query.
 * @returns `?…`, or `""` for the repository level.
 */
function navigationQuery(query: NavigationQuery): string {
  const params = new URLSearchParams();
  if (query.node !== undefined) params.set("node", query.node);
  if (query.cursor !== undefined) params.set("cursor", query.cursor);
  if (query.limit !== undefined) params.set("limit", String(query.limit));
  const text = params.toString();
  return text ? `?${text}` : "";
}

/** Build a query string from defined, non-empty filter values (in declaration order). */
function queryString(filters: JournalFilters): string {
  const params = new URLSearchParams();
  for (const [key, value] of Object.entries(filters)) {
    if (value !== undefined && value !== "") params.set(key, String(value));
  }
  const text = params.toString();
  return text ? `?${text}` : "";
}

/**
 * Read a `Retry-After` header as milliseconds. Only whole seconds are read (the route sends
 * whole seconds, API-S-030); an HTTP date or any other text is not a wait the client can trust.
 * Pure.
 *
 * @param value The header value, or null.
 * @returns The wait in milliseconds, or undefined.
 */
function retryAfter(value: string | null): number | undefined {
  if (value === null || !/^\d{1,6}$/.test(value.trim())) return undefined;
  return Number(value.trim()) * 1000;
}

/**
 * Join the text of the responses of one export. JSON Lines responses are joined as they are; the
 * CSV responses each start with the header row, which only the first keeps. Pure.
 *
 * @param parts The response texts in order.
 * @param format The export format.
 * @returns The one export text.
 */
function joinExport(parts: readonly string[], format: "jsonl" | "csv"): string {
  if (format !== "csv") return parts.join("");
  return parts
    .map((part, index) => (index === 0 ? part : part.slice(part.indexOf("\n") + 1)))
    .join("");
}

/** Facts about the host the UI is running in. */
export interface HostEnvironment {
  /** True inside a Tauri desktop webview. */
  isTauri: boolean;
  /** Operating system family; only Windows changes the scheme URL form. */
  platform: "windows" | "android" | "macos" | "linux" | "other";
}

/**
 * Error raised when the API answers with a non-2xx status, or when the client refuses to send
 * an unusable credential (`status` 0). Carries the contract's `code`, `retryable` and, for
 * authorisation denials, `reason`, so the UI can tell missing credentials, invalid credentials
 * and not permitted apart. The message names the path, status and reason only: never the
 * token, and never the server's free-text message.
 */
export class ApiError extends Error {
  /** Error code from the response body, when the body was a contract `ApiError`. */
  public readonly code?: ErrorCode;
  /** Authorisation denial reason (401 and 403 only). */
  public readonly reason?: DenialReason;
  /** Rule sub-code from the response body, when the refusal named a contract rule. */
  public readonly sub_code?: ErrorSubCode;
  /** True when repeating the same request unchanged may succeed. */
  public readonly retryable: boolean;
  /** How long the API asked the caller to wait (`Retry-After`, whole seconds), in milliseconds. */
  public readonly retryAfterMs?: number;

  /**
   * @param status HTTP status code returned by the API, or 0 when nothing was sent.
   * @param path API path that failed.
   * @param body Parsed contract error body, when there was one.
   * @param retryAfterMs The `Retry-After` of the answer in milliseconds, when it had one.
   */
  constructor(
    public readonly status: number,
    public readonly path: string,
    body: Partial<ApiErrorBody> = {},
    retryAfterMs?: number,
  ) {
    const detail = body.reason ?? body.code;
    super(`FileSquid API ${path} failed with HTTP ${status}${detail ? ` (${detail})` : ""}`);
    this.name = "ApiError";
    this.code = body.code;
    this.reason = body.reason;
    if (body.sub_code !== undefined) this.sub_code = body.sub_code;
    this.retryable = body.retryable ?? false;
    if (retryAfterMs !== undefined) this.retryAfterMs = retryAfterMs;
  }
}

/**
 * Supplies the bearer token: a fixed string configured by the operator, or a function asked
 * on every request (the desktop launch token, or a token typed in at run time).
 */
export type TokenSource = string | (() => string | undefined);

/**
 * True when `token` can be sent as a bearer header value and as a WebSocket subprotocol
 * (RFC 7230 `token` characters, non-empty). Pure.
 *
 * @param token Candidate credential.
 * @returns Whether the client may send it.
 */
export function isUsableToken(token: string): boolean {
  return TOKEN_CHARS.test(token);
}

/**
 * The subprotocols a browser offers on the event channel: `filesquid.events.v1` first, then
 * `filesquid.bearer.<token>` when a token is known (API-S-004). Pure.
 *
 * @param token The bearer token, if any; callers check it with {@link isUsableToken} first.
 * @returns The list passed to the `WebSocket` constructor.
 */
export function eventProtocols(token: string | undefined): string[] {
  return token
    ? [EVENTS_SUBPROTOCOL, `${BEARER_SUBPROTOCOL_PREFIX}${token}`]
    : [EVENTS_SUBPROTOCOL];
}

/**
 * Keep only the contract fields of a parsed error body; anything else is dropped. Pure.
 *
 * @param value Parsed JSON of a failed response.
 * @returns A code and a reason from the contract's enums (others are dropped) and the
 *   retryable flag.
 */
export function errorBody(value: unknown): Partial<ApiErrorBody> {
  if (typeof value !== "object" || value === null) return {};
  const record = value as Record<string, unknown>;
  const reason = DENIAL_REASONS.find((known) => known === record.reason);
  const code = ERROR_CODES.find((known) => known === record.code);
  const sub_code = ERROR_SUB_CODES.find((known) => known === record.sub_code);
  return {
    code,
    retryable: typeof record.retryable === "boolean" ? record.retryable : undefined,
    reason,
    ...(sub_code !== undefined ? { sub_code } : {}),
  };
}

/**
 * Read the contract error body of a failed response. A body that is empty or not JSON (for
 * example a proxy's HTML page) yields no fields; a non-empty non-JSON body is logged as a
 * warning with the status only, never the body or the parser's message (which can quote the body).
 * Network I/O: consumes the response body.
 *
 * @param response A non-2xx response.
 * @returns The contract fields found.
 */
async function readErrorBody(response: Response): Promise<Partial<ApiErrorBody>> {
  try {
    const text = await response.text();
    if (text.trim() === "") return {};
    return errorBody(JSON.parse(text));
  } catch (error) {
    // The parser's message can quote the body, so only its kind and the status are logged.
    const kind = error instanceof Error ? error.name : typeof error;
    console.warn(`FileSquid API error body (HTTP ${response.status}) was not JSON (${kind})`);
    return {};
  }
}

/**
 * Parse the JSON body of a 2xx command answer. A body that is not JSON (for example a proxy
 * page) is not an outcome, so it is reported as the same `TypeError` as any other invalid
 * answer, with the parser's error as its `cause`. Reading the body happens outside that
 * conversion, so an abort or transport failure rejects with its own error.
 * Network I/O: consumes the response body.
 *
 * @param response A 2xx command answer.
 * @returns The parsed JSON value.
 * @throws TypeError when the body is not JSON.
 */
async function readJsonAnswer(response: Response): Promise<unknown> {
  const text = await response.text();
  try {
    return JSON.parse(text) as unknown;
  } catch (error) {
    throw new TypeError("command answer is not a CommandOutcome", { cause: error });
  }
}

/**
 * The error raised when the configured token cannot be sent. It names neither the token nor
 * the characters that made it unusable.
 *
 * @param path API path the call was for.
 */
function unusableToken(path: string): ApiError {
  return new ApiError(0, path, {
    code: "forbidden",
    reason: "invalid_credentials",
    retryable: false,
  });
}

/** Options for {@link FileSquidClient}. Transports are injectable for tests. */
export interface ClientOptions {
  /** Prefix for API paths: "" (same origin), "filesquid://localhost" or "http://filesquid.localhost" (Windows, Android). */
  baseUrl: string;
  /** WebSocket URL of the event channel (server host only). */
  eventsUrl?: string;
  /** Subscribe function for desktop events (Tauri). When set, WebSocket is not used. */
  subscribeHost?: (listener: EventListener) => () => void;
  /** fetch implementation; defaults to the global fetch. */
  fetch?: typeof fetch;
  /** WebSocket constructor; defaults to the global WebSocket. */
  WebSocket?: typeof WebSocket;
  /**
   * Bearer token sent on every request and offered on the event channel. On the desktop host
   * {@link createHostClient} supplies the per-launch token; on `filesquid-server` the operator
   * passes the administrator token (or a function that returns it). Kept in memory only.
   */
  token?: TokenSource;
}

/**
 * Return the API base URL for a host environment.
 *
 * @param env Host facts from {@link detectHost}.
 * Tauri serves custom schemes as `http://<scheme>.localhost` on Windows and Android,
 * and as `<scheme>://localhost` elsewhere.
 *
 * @returns "" for same-origin HTTP, or the custom-scheme origin inside the Tauri app.
 */
export function apiBaseUrl(env: HostEnvironment): string {
  if (!env.isTauri) return "";
  const httpForm = env.platform === "windows" || env.platform === "android";
  return httpForm ? "http://filesquid.localhost" : "filesquid://localhost";
}

/**
 * Which adapter answers the client: the desktop custom URI scheme with Tauri events, or
 * same-origin HTTP with the WebSocket event channel. The encrypted browser host (UI-F5.1)
 * adds its own kind here; views never see the difference.
 */
export interface HostAdapter {
  /** Adapter name. */
  kind: "desktop-scheme" | "server-http";
  /** Prefix for API paths, from {@link apiBaseUrl}. */
  baseUrl: string;
  /** Event transport: Tauri events on the desktop, the WebSocket channel on the server. */
  events: "tauri" | "websocket";
}

/**
 * Select the adapter for a host environment (ADR 030 Decision 3). Pure.
 *
 * @param env Host facts from {@link detectHost}.
 * @returns The adapter kind, base URL and event transport.
 */
export function selectHostAdapter(env: HostEnvironment): HostAdapter {
  const baseUrl = apiBaseUrl(env);
  return env.isTauri
    ? { kind: "desktop-scheme", baseUrl, events: "tauri" }
    : { kind: "server-http", baseUrl, events: "websocket" };
}

/** HTTP methods the API uses. */
export type HttpMethod = "GET" | "HEAD" | "POST" | "PUT" | "PATCH" | "DELETE";

/** Options for {@link FileSquidClient.request}. */
export interface RequestOptions {
  /** HTTP method; `GET` by default. */
  method?: HttpMethod;
  /** JSON-serialisable body; sent as `application/json` when given. */
  body?: unknown;
  /** Cancels the request, for example when a view is left. */
  signal?: AbortSignal;
}

/** Options for {@link FileSquidClient.read}. */
export interface ReadOptions {
  /** Inclusive byte range; the whole representation when omitted. */
  range?: ByteRange;
  /** Cancels the read. */
  signal?: AbortSignal;
}

/** Result of {@link FileSquidClient.read}. */
export interface ReadResult {
  /** The 2xx response; its body is not consumed yet. */
  response: Response;
  /** True for a 206 answer (part of the representation), false for the whole of it. */
  partial: boolean;
  /** The returned range of a partial answer, when the server named it. */
  contentRange?: ContentRange;
}

/** Options for {@link FileSquidClient.command}. */
export interface CommandOptions {
  /** HTTP method; `POST` by default. */
  method?: Exclude<HttpMethod, "GET" | "HEAD">;
  /** Cancels the request. The command may still apply; retry with the same operation id. */
  signal?: AbortSignal;
}

/** What a content handle mint names: exactly one file, OCFL version and logical path. */
export type ContentHandleRequest = components["schemas"]["ContentHandleRequest"];

/** A minted content handle as the client returns it (API-S-018, UI-S-014). */
export interface MintedHandle {
  /**
   * The handle URL on the active host's base. It is a credential: use it only as the `src` of
   * `<img>`, `<video>`, `<audio>` or `<source>`; never put it in the page address, history,
   * storage, a log, rendered text, an error or a link to another window.
   */
  readonly url: string;
  /** Absolute expiry, RFC 3339 UTC. */
  readonly expires_at: string;
}

/** Options for a call that only needs a way to be cancelled. */
export interface AbortOptions {
  /** Cancels the call. */
  signal?: AbortSignal;
}

/** Options for {@link FileSquidClient.upload}. */
export interface UploadOptions {
  /** File name sent with the `file` part. */
  filename?: string;
  /** HTTP method; `PUT` by default, the method of the file upload route. */
  method?: "POST" | "PUT";
  /** The upload's facts, sent as the `input` part (JSON) when given (API-F2.13). */
  input?: FileUploadQuery;
  /** Cancels the upload. The command may still apply; retry with the same operation id. */
  signal?: AbortSignal;
}

/**
 * Return the WebSocket URL of the event channel for a page served by `filesquid-server`.
 *
 * @param location The page URL.
 */
export function eventsUrl(location: URL): string {
  const scheme = location.protocol === "https:" ? "wss:" : "ws:";
  return `${scheme}//${location.host}/api/v1/events`;
}

/**
 * Detect the host environment from a window object.
 *
 * @param win The browser window (or a stand-in in tests).
 */
export function detectHost(win: Window): HostEnvironment {
  const isTauri = "__TAURI_INTERNALS__" in win;
  const agent = win.navigator.userAgent.toLowerCase();
  // Android user agents also contain "linux", so test for Android first.
  const platform = agent.includes("windows")
    ? "windows"
    : agent.includes("android")
      ? "android"
      : agent.includes("mac os")
        ? "macos"
        : agent.includes("linux")
          ? "linux"
          : "other";
  return { isTauri, platform };
}

/** Typed client for the FileSquid API. */
export class FileSquidClient {
  private readonly options: ClientOptions;

  /** @param options Base URL and injectable transports. */
  constructor(options: ClientOptions) {
    this.options = options;
  }

  /** Read process health (`GET /api/v1/health`). Network I/O. */
  async health(): Promise<HealthStatus> {
    return this.request<HealthStatus>("/api/v1/health");
  }

  /**
   * Subscribe to push events. Opens a WebSocket on the server host, or uses the
   * host-supplied subscription on the desktop host.
   *
   * The browser WebSocket offers the subprotocols from {@link eventProtocols}, because a
   * browser cannot set an `Authorization` header on an upgrade.
   *
   * @param listener Called once per event.
   * @param onOpen Called each time the WebSocket channel opens, so a subscriber can read the
   *   state it shows again (events may have been missed while it was closed). Never called on
   *   the desktop host, whose event channel is in-process and does not disconnect.
   * @returns A function that ends the subscription and releases its connection.
   * @throws ApiError (status 0, `invalid_credentials`) when the token cannot be sent.
   */
  subscribe(listener: EventListener, onOpen?: () => void): () => void {
    if (this.options.subscribeHost) return this.options.subscribeHost(listener);
    const path = "/api/v1/events";
    const token = this.currentToken(path);
    const Socket = this.options.WebSocket ?? globalThis.WebSocket;
    const url = this.options.eventsUrl ?? eventsUrl(new URL(globalThis.location.href));
    const socket = new Socket(url, eventProtocols(token));
    if (onOpen) socket.onopen = () => onOpen();
    socket.onmessage = (message: MessageEvent<string>) => {
      try {
        listener(JSON.parse(message.data) as ApiEvent);
      } catch (error) {
        console.error("FileSquid event was not valid JSON", error);
      }
    };
    return () => socket.close();
  }

  /**
   * Read the host descriptor (`GET /api/v1/host`, API-S-020): host type, operator name and
   * the hosted backup and sync state. Network I/O.
   *
   * @returns The descriptor as the host sent it; callers validate it before showing it.
   * @throws ApiError when the host refuses the call or has not described itself yet.
   */
  async host(): Promise<HostDescriptor> {
    return this.request<HostDescriptor>("/api/v1/host");
  }

  /**
   * Read one page of one level of the navigation tree (`GET /api/v1/navigation`, API-S-021):
   * the host's repository without `node`, otherwise that node's children. The node, cursor and
   * limit are sent as given; the handle and cursor are opaque and never parsed. Network I/O.
   *
   * @param query The node whose children to list, the previous page's cursor and the page size
   *   (1 to 1,000); all optional.
   * @returns The page as the host sent it; callers check it against the contract.
   * @throws ApiError on a non-2xx answer: `not_found` for an unknown or unreadable node,
   *   `invalid_request` for a bad cursor or limit, 503 `unavailable` while the host has no
   *   navigation service.
   */
  async navigation(query: NavigationQuery = {}): Promise<NavigationPageBody> {
    return this.request<NavigationPageBody>(`/api/v1/navigation${navigationQuery(query)}`);
  }

  /** Overall health with reasons (`GET /api/v1/admin/health`). Network I/O. */
  async adminHealth(): Promise<HealthReport> {
    return this.request<HealthReport>("/api/v1/admin/health");
  }

  /** Live and recently finished processes (`GET /api/v1/admin/processes`). Network I/O. */
  async adminProcesses(): Promise<ProcessView[]> {
    return this.request<ProcessView[]>("/api/v1/admin/processes");
  }

  /** One page of the activity journal (`GET /api/v1/admin/journal`). Network I/O. */
  async adminJournal(filters: JournalFilters = {}): Promise<JournalPage> {
    return this.request<JournalPage>(`/api/v1/admin/journal${queryString(filters)}`);
  }

  /**
   * One page of the activity journal with each entry's PROV-O link and, with `names`, the display
   * name of the file its object names (`GET /api/v1/admin/journal`, API-S-031). Network I/O.
   *
   * @param filters The filters, the cursor, the page size and the order.
   * @returns The page; `next_cursor` continues in the same order.
   * @throws ApiError on a non-2xx answer: 401 or 403 for a caller who is not the owner.
   */
  async adminJournalPage(filters: JournalFilters = {}): Promise<JournalViewPage> {
    return this.request<JournalViewPage>(`/api/v1/admin/journal${queryString(filters)}`);
  }

  /**
   * One journal entry by its ID (`GET /api/v1/admin/journal/entries/{entry}`, API-S-031).
   * Network I/O.
   *
   * @param id The entry ID.
   * @param options `names` adds the display name of the file the entry names. `signal` cancels the read.
   * @returns The entry with its PROV-O link.
   * @throws ApiError on a non-2xx answer: 404 for an unknown entry.
   */
  async adminJournalEntry(
    id: number,
    options: { names?: boolean; signal?: AbortSignal } = {},
  ): Promise<JournalEntryView> {
    const query = options.names ? "?names=true" : "";
    return this.request<JournalEntryView>(`/api/v1/admin/journal/entries/${id}${query}`, {
      ...(options.signal ? { signal: options.signal } : {}),
    });
  }

  /**
   * Journal one batch of the UI's console events (`POST /api/v1/client-events`, API-S-030):
   * at most 20 events and 16 KiB. Network I/O.
   *
   * @param request The events.
   * @param options `keepalive` lets the request outlive the page (the page-close overflow count).
   * @returns The acknowledged client event IDs and the credential's principal.
   * @throws ApiError on a non-2xx answer; a 429 carries `retryAfterMs`.
   */
  async postClientEvents(
    request: ClientEventsRequest,
    options: { keepalive?: boolean } = {},
  ): Promise<ClientEventsAck> {
    const response = await this.send("/api/v1/client-events", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(request),
      ...(options.keepalive ? { keepalive: true } : {}),
    });
    return (await response.json()) as ClientEventsAck;
  }

  /**
   * The open OCFL validation findings (at most 1,000, `truncated` when more are open), the
   * schedule in force and each open library's runs (`GET /api/v1/admin/ocfl/findings`,
   * API-S-022). Network I/O.
   *
   * @returns The findings view as the host sent it; a finding's `location` is null for a caller
   *   who may not read its object.
   * @throws ApiError on a non-2xx answer: 401 or 403 for a caller who is not the desktop owner
   *   or a server administrator, 503 `unavailable` while the host cannot answer.
   */
  async adminOcflFindings(): Promise<FindingsView> {
    return this.request<FindingsView>("/api/v1/admin/ocfl/findings");
  }

  /**
   * Start OCFL validation runs (`POST /api/v1/admin/ocfl/validation-runs`, API-S-022): of the
   * named library, or of every open library when `request` names none. Runs go on in the
   * background and report on the event channel. Network I/O.
   *
   * @param request The library and whether to start from the beginning of its object order;
   *   empty for every open library from its stored cursor.
   * @returns The libraries whose run started, and those refused with their error code.
   * @throws ApiError on a non-2xx answer: 404 `not_found` for a library that is not open,
   *   409 for a run of it already going, 401 or 403 for a caller who may not start runs.
   */
  async startOcflValidation(request: RunRequest = {}): Promise<RunAccepted> {
    return this.request<RunAccepted>("/api/v1/admin/ocfl/validation-runs", {
      method: "POST",
      body: request,
    });
  }

  /** Counters and gauges (`GET /api/v1/admin/metrics`). Network I/O. */
  async adminMetrics(): Promise<MetricsSnapshot> {
    return this.request<MetricsSnapshot>("/api/v1/admin/metrics");
  }

  /**
   * All matching journal entries as JSON Lines or CSV text (`GET /api/v1/admin/journal/export`),
   * in the order asked for (oldest first by default). A response cut at the server's size cap
   * carries `X-Journal-Next-Cursor`; this follows it for at most {@link MAX_EXPORT_REQUESTS}
   * requests and throws if entries still remain, rather than returning an incomplete export. A
   * CSV export keeps one header row. Opaque IDs only: the route adds no names. Network I/O.
   *
   * @param filters The filters, the format and the order.
   * @returns The export text.
   * @throws ApiError on a non-2xx answer: 401 or 403 for a caller who is not the owner.
   * @throws Error when more than {@link MAX_EXPORT_REQUESTS} requests would be needed.
   */
  async adminJournalExport(
    filters: Omit<JournalFilters, "after" | "limit" | "names"> = {},
  ): Promise<string> {
    const parts: string[] = [];
    let after: number | undefined;
    for (let i = 0; i < MAX_EXPORT_REQUESTS; i++) {
      const path = `/api/v1/admin/journal/export${queryString({ ...filters, after })}`;
      const response = await this.send(path);
      parts.push(await response.text());
      const next = response.headers.get(NEXT_CURSOR_HEADER);
      if (next === null) return joinExport(parts, filters.format ?? "jsonl");
      after = Number(next);
    }
    throw new Error(`journal export exceeds ${MAX_EXPORT_REQUESTS} requests; narrow the filters`);
  }

  /**
   * Call a JSON route under the base URL. Network I/O.
   *
   * @param path API path, for example `/api/v1/health`.
   * @param options Method (`GET` by default), JSON body and abort signal.
   * @returns The parsed JSON body, or undefined for `204 No Content`.
   * @throws ApiError on a non-2xx answer, or (status 0) when the token cannot be sent.
   */
  async request<T>(path: string, options: RequestOptions = {}): Promise<T> {
    const hasBody = options.body !== undefined;
    const response = await this.send(path, {
      method: options.method ?? "GET",
      headers: hasBody ? { "Content-Type": "application/json" } : undefined,
      body: hasBody ? JSON.stringify(options.body) : undefined,
      signal: options.signal,
    });
    if (response.status === HTTP_NO_CONTENT) return undefined as T;
    return (await response.json()) as T;
  }

  /**
   * Read bytes, the whole representation or an inclusive range. Network I/O; the body is
   * left unread for the caller to stream.
   *
   * @param path API path of the content.
   * @param options Optional byte range and abort signal.
   * @returns The response, whether it is partial (206) and its `Content-Range`.
   * @throws RangeError for an invalid range, before anything is sent.
   * @throws ApiError on a non-2xx answer (for example 416), or when the token cannot be sent.
   */
  async read(path: string, options: ReadOptions = {}): Promise<ReadResult> {
    const range = options.range ? rangeHeader(options.range) : undefined;
    const response = await this.send(path, {
      method: "GET",
      headers: range ? { Range: range } : undefined,
      signal: options.signal,
    });
    const partial = response.status === HTTP_PARTIAL;
    const contentRange = partial
      ? parseContentRange(response.headers.get("Content-Range"))
      : undefined;
    return { response, partial, contentRange };
  }

  /**
   * Send a command: JSON body `{ envelope, input }`. Network I/O.
   *
   * @param path API path of the command.
   * @param envelope Envelope from `commandEnvelope`; reuse it to retry.
   * @param input Command input, omitted from the body when undefined.
   * @param options Method (`POST` by default) and abort signal.
   * @returns The outcome, with the route's `result` when it answers one; only `committed` is
   *   durable completion evidence. `T` is the result the caller expects; it is not checked.
   * @throws ApiError on a non-2xx answer other than 409, or when the token cannot be sent.
   * @throws TypeError when the answer is not an outcome for this operation.
   */
  async command<T = unknown>(
    path: string,
    envelope: CommandEnvelope,
    input?: unknown,
    options: CommandOptions = {},
  ): Promise<CommandAnswer<T>> {
    const response = await this.transmit(path, {
      method: options.method ?? "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ envelope, input }),
      signal: options.signal,
    });
    return this.outcome<T>(path, envelope.operation_id, response);
  }

  /**
   * Upload one file as `multipart/form-data` with an `envelope` part (JSON), an `input` part
   * (JSON) when `options.input` is given, and a `file` part. The transport sets the multipart
   * boundary. Network I/O.
   *
   * @param path API path of the upload.
   * @param file File bytes.
   * @param envelope Envelope from `commandEnvelope`; reuse it to retry.
   * @param options File name, method (`PUT` by default), the upload's facts and abort signal.
   * @returns The outcome, with the route's `result` when it answers one; only `committed` is
   *   durable completion evidence. `T` is the result the caller expects; it is not checked.
   * @throws ApiError on a non-2xx answer other than 409, or when the token cannot be sent.
   * @throws TypeError when the answer is not an outcome for this operation.
   */
  async upload<T = unknown>(
    path: string,
    file: Blob,
    envelope: CommandEnvelope,
    options: UploadOptions = {},
  ): Promise<CommandAnswer<T>> {
    const form = new FormData();
    form.append("envelope", new Blob([JSON.stringify(envelope)], { type: "application/json" }));
    if (options.input !== undefined) {
      const input = JSON.stringify(options.input);
      form.append("input", new Blob([input], { type: "application/json" }));
    }
    form.append("file", file, options.filename ?? (file instanceof File ? file.name : "file"));
    const response = await this.transmit(path, {
      method: options.method ?? "PUT",
      body: form,
      signal: options.signal,
    });
    return this.outcome<T>(path, envelope.operation_id, response);
  }

  /**
   * Mint a content handle for one file version (`POST /api/v1/content-handles`, API-S-018),
   * with an authenticated request, and return its URL on the active host's base. The answer is
   * checked before it is used: a handle is 43 base64url characters and its URL is exactly the
   * content route for it, so a malformed or redirecting answer is refused. Neither the handle
   * nor the URL is ever part of an error or a log line. Network I/O.
   *
   * @param request The one file version to read.
   * @param options Abort signal.
   * @returns The URL, only for a media element's `src` (see {@link MintedHandle}), and its expiry.
   * @throws ApiError when the mint is refused, or when the token cannot be sent.
   * @throws TypeError when the answer is not a content handle.
   */
  async mintContentHandle(
    request: ContentHandleRequest,
    options: AbortOptions = {},
  ): Promise<MintedHandle> {
    const answer = await this.request<unknown>(CONTENT_HANDLES_PATH, {
      method: "POST",
      body: request,
      signal: options.signal,
    }).catch((error: unknown) => {
      if (error instanceof SyntaxError) {
        throw new TypeError("content handle answer is not a content handle");
      }
      throw error;
    });
    const record = (typeof answer === "object" && answer !== null ? answer : {}) as Record<
      string,
      unknown
    >;
    const { handle, url, expires_at } = record;
    const valid =
      typeof handle === "string" &&
      HANDLE_CHARS.test(handle) &&
      url === `${CONTENT_ROUTE}${handle}` &&
      typeof expires_at === "string";
    if (!valid) throw new TypeError("content handle answer is not a content handle");
    return { url: `${this.options.baseUrl}${url}`, expires_at };
  }

  /**
   * Turn a command answer into its outcome: 2xx bodies are validated, 409 becomes
   * `conflict`, anything else is an {@link ApiError}. Network I/O: consumes the body.
   *
   * @param path API path, named in an error.
   * @param operationId The id the command was sent with.
   * @param response The raw answer.
   * @returns The validated outcome, with its `result` when the answer has one.
   */
  private async outcome<T>(
    path: string,
    operationId: string,
    response: Response,
  ): Promise<CommandAnswer<T>> {
    if (response.ok) {
      return commandOutcome(await readJsonAnswer(response), operationId) as CommandAnswer<T>;
    }
    if (response.status !== HTTP_CONFLICT) {
      throw new ApiError(response.status, path, await readErrorBody(response));
    }
    const body = await readErrorBody(response);
    return conflictOutcome(operationId, body.sub_code);
  }

  /**
   * The current token from the configured source, checked before it is sent anywhere.
   *
   * @param path API path the token is for (named in the error).
   * @returns The token, or undefined when none is known.
   * @throws ApiError (status 0, `invalid_credentials`) when the token cannot be sent.
   */
  private currentToken(path: string): string | undefined {
    const source = this.options.token;
    const token = typeof source === "function" ? source() : source;
    if (token === undefined) return undefined;
    if (!isUsableToken(token)) throw unusableToken(path);
    return token;
  }

  /**
   * Send `init` to `path` and require a 2xx answer. Network I/O.
   *
   * @param path API path under the base URL.
   * @param init Method, headers, body and signal.
   * @returns The 2xx response.
   * @throws ApiError on a non-2xx answer, with the body's code, reason and retryable flag.
   */
  private async send(path: string, init: RequestInit = {}): Promise<Response> {
    const response = await this.transmit(path, init);
    if (response.ok) return response;
    const retryAfterMs = retryAfter(response.headers.get("Retry-After"));
    throw new ApiError(response.status, path, await readErrorBody(response), retryAfterMs);
  }

  /**
   * Send `init` to `path` with the bearer token, when one is known, whatever the status of
   * the answer. Network I/O.
   *
   * @param path API path under the base URL.
   * @param init Method, headers, body and signal; `Authorization` is added here only.
   * @returns The response.
   * @throws ApiError (status 0, `invalid_credentials`) when the token cannot be sent.
   */
  private async transmit(path: string, init: RequestInit): Promise<Response> {
    const doFetch = this.options.fetch ?? globalThis.fetch.bind(globalThis);
    const token = this.currentToken(path);
    const headers = new Headers(init.headers);
    if (token) headers.set("Authorization", `Bearer ${token}`);
    return doFetch(`${this.options.baseUrl}${path}`, { ...init, headers });
  }
}
