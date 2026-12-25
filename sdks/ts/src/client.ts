import {
  DEFAULT_LUBARCHY_CORE_URL,
  type ApplyThemeRequest,
  type ApplyThemeResponse,
  type ChatRequest,
  type ChatResponse,
  type ChatStreamChunk,
  type HealthResponse,
  type LubarchyClientOptions,
  type ReloadResponse,
  type SnapshotRequest,
  type SnapshotResponse,
  type SystemInfo,
  type ThemesResponse,
  type UpdateRequest,
  type UpdateResponse,
  type WidgetRollbackResponse,
  type WidgetsResponse,
  type WidgetToggleResponse,
  type WmStatus,
} from "./types.js";

/** Error thrown when lubarchy-core returns a non-2xx response or stream error payload. */
export class LubarchyError extends Error {
  readonly status: number;
  readonly endpoint: string;
  readonly body: unknown;

  constructor(message: string, status: number, endpoint: string, body?: unknown) {
    super(message);
    this.name = "LubarchyError";
    this.status = status;
    this.endpoint = endpoint;
    this.body = body;
  }
}

function readEnvVar(name: string): string | undefined {
  const proc = (globalThis as { process?: { env?: Record<string, string | undefined> } }).process;
  return proc?.env?.[name];
}

function normalizeBaseUrl(raw: string): string {
  const trimmed = raw.trim();
  if (!trimmed) {
    return DEFAULT_LUBARCHY_CORE_URL;
  }
  return trimmed.replace(/\/+$/, "");
}

/** Resolves the base URL from an explicit override, LUBARCHY_CORE_URL, or the default. */
export function resolveBaseUrl(explicit?: string): string {
  return normalizeBaseUrl(explicit ?? readEnvVar("LUBARCHY_CORE_URL") ?? DEFAULT_LUBARCHY_CORE_URL);
}

function validateWidgetId(id: string): string {
  const trimmed = id.trim();
  if (!trimmed) {
    throw new Error("widget id must not be empty");
  }
  return encodeURIComponent(trimmed);
}

function parseErrorMessage(body: unknown, status: number, path: string): string {
  if (typeof body === "object" && body !== null && "error" in body) {
    const errVal = (body as { error: unknown }).error;
    if (typeof errVal === "string" && errVal.length > 0) {
      return errVal;
    }
  }
  if (typeof body === "string" && body.trim().length > 0) {
    return body.trim();
  }
  return `lubarchy-core request to ${path} failed with HTTP ${status}`;
}

function parseSseData(block: string): string | null {
  const dataLines: string[] = [];
  for (const rawLine of block.split(/\r?\n/)) {
    if (rawLine.startsWith(":") || rawLine.length === 0) {
      continue;
    }
    if (rawLine.startsWith("data:")) {
      const value = rawLine.slice(5);
      dataLines.push(value.startsWith(" ") ? value.slice(1) : value);
    }
  }
  return dataLines.length > 0 ? dataLines.join("\n") : null;
}

/** Zero-dependency HTTP IPC client for `lubarchy-core`. */
export class LubarchyClient {
  readonly baseUrl: string;
  private readonly fetchImpl: typeof globalThis.fetch;
  private readonly defaultHeaders: Record<string, string>;
  private readonly timeoutMs?: number;

  constructor(options: LubarchyClientOptions = {}) {
    this.baseUrl = resolveBaseUrl(options.baseUrl);
    const impl = options.fetch ?? globalThis.fetch;
    if (typeof impl !== "function") {
      throw new Error("No fetch implementation available in this runtime");
    }
    this.fetchImpl = impl;
    this.defaultHeaders = { ...(options.headers ?? {}) };
    this.timeoutMs = options.timeoutMs;
  }

  private buildSignal(external?: AbortSignal, allowTimeout = true): {
    signal?: AbortSignal;
    cleanup: () => void;
  } {
    if (!allowTimeout || this.timeoutMs === undefined || this.timeoutMs <= 0) {
      return { signal: external, cleanup: () => {} };
    }

    const controller = new AbortController();
    const timer = setTimeout(() => {
      controller.abort(new Error(`lubarchy-core request timed out after ${this.timeoutMs}ms`));
    }, this.timeoutMs);

    const onExternalAbort = () => {
      controller.abort(external?.reason);
    };

    if (external) {
      if (external.aborted) {
        clearTimeout(timer);
        controller.abort(external.reason);
        return { signal: controller.signal, cleanup: () => {} };
      }
      external.addEventListener("abort", onExternalAbort, { once: true });
    }

    return {
      signal: controller.signal,
      cleanup: () => {
        clearTimeout(timer);
        if (external) {
          external.removeEventListener("abort", onExternalAbort);
        }
      },
    };
  }

  private async toHttpError(response: Response, path: string): Promise<LubarchyError> {
    const rawText = await response.text();
    let parsed: unknown = rawText;
    if (rawText.length > 0) {
      try {
        parsed = JSON.parse(rawText);
      } catch {
        parsed = rawText;
      }
    }
    return new LubarchyError(
      parseErrorMessage(parsed, response.status, path),
      response.status,
      path,
      parsed,
    );
  }

  private async request<T>(
    method: "GET" | "POST",
    path: string,
    body?: unknown,
    signal?: AbortSignal,
  ): Promise<T> {
    const headers: Record<string, string> = {
      Accept: "application/json",
      ...this.defaultHeaders,
    };

    const init: RequestInit = {
      method,
      headers,
    };

    if (body !== undefined) {
      headers["Content-Type"] = "application/json";
      init.body = JSON.stringify(body);
    }

    const { signal: effectiveSignal, cleanup } = this.buildSignal(signal, true);
    if (effectiveSignal) {
      init.signal = effectiveSignal;
    }

    try {
      const response = await this.fetchImpl(`${this.baseUrl}${path}`, init);
      if (!response.ok) {
        throw await this.toHttpError(response, path);
      }
      return (await response.json()) as T;
    } finally {
      cleanup();
    }
  }

  health(signal?: AbortSignal): Promise<HealthResponse> {
    return this.request<HealthResponse>("GET", "/health", undefined, signal);
  }

  systemInfo(signal?: AbortSignal): Promise<SystemInfo> {
    return this.request<SystemInfo>("GET", "/v1/system/info", undefined, signal);
  }

  snapshot(req: SnapshotRequest, signal?: AbortSignal): Promise<SnapshotResponse> {
    return this.request<SnapshotResponse>(
      "POST",
      "/v1/system/snapshot",
      {
        description: req.description,
        dry_run: req.dry_run ?? false,
      },
      signal,
    );
  }

  update(req: UpdateRequest = {}, signal?: AbortSignal): Promise<UpdateResponse> {
    return this.request<UpdateResponse>(
      "POST",
      "/v1/system/update",
      {
        dry_run: req.dry_run ?? false,
        no_snapshot: req.no_snapshot ?? false,
      },
      signal,
    );
  }

  wmStatus(signal?: AbortSignal): Promise<WmStatus> {
    return this.request<WmStatus>("GET", "/v1/wm/status", undefined, signal);
  }

  wmThemes(signal?: AbortSignal): Promise<ThemesResponse> {
    return this.request<ThemesResponse>("GET", "/v1/wm/themes", undefined, signal);
  }

  wmThemeApply(req: ApplyThemeRequest, signal?: AbortSignal): Promise<ApplyThemeResponse> {
    return this.request<ApplyThemeResponse>(
      "POST",
      "/v1/wm/themes/apply",
      {
        name: req.name,
        no_reload: req.no_reload ?? false,
      },
      signal,
    );
  }

  wmWidgets(signal?: AbortSignal): Promise<WidgetsResponse> {
    return this.request<WidgetsResponse>("GET", "/v1/wm/widgets", undefined, signal);
  }

  widgetEnable(id: string, signal?: AbortSignal): Promise<WidgetToggleResponse> {
    const encoded = validateWidgetId(id);
    return this.request<WidgetToggleResponse>(
      "POST",
      `/v1/wm/widgets/${encoded}/enable`,
      undefined,
      signal,
    );
  }

  widgetDisable(id: string, signal?: AbortSignal): Promise<WidgetToggleResponse> {
    const encoded = validateWidgetId(id);
    return this.request<WidgetToggleResponse>(
      "POST",
      `/v1/wm/widgets/${encoded}/disable`,
      undefined,
      signal,
    );
  }

  widgetRollback(id: string, signal?: AbortSignal): Promise<WidgetRollbackResponse> {
    const encoded = validateWidgetId(id);
    return this.request<WidgetRollbackResponse>(
      "POST",
      `/v1/wm/widgets/${encoded}/rollback`,
      undefined,
      signal,
    );
  }

  wmReload(signal?: AbortSignal): Promise<ReloadResponse> {
    return this.request<ReloadResponse>("POST", "/v1/wm/reload", undefined, signal);
  }

  chat(req: ChatRequest, signal?: AbortSignal): Promise<ChatResponse> {
    return this.request<ChatResponse>("POST", "/v1/chat/completions", req, signal);
  }

  /** Streams Server-Sent Events chunks from `POST /v1/chat/stream`. */
  async *chatStream(
    req: ChatRequest,
    signal?: AbortSignal,
  ): AsyncGenerator<ChatStreamChunk, void, unknown> {
    const path = "/v1/chat/stream";
    const headers: Record<string, string> = {
      Accept: "text/event-stream",
      "Content-Type": "application/json",
      ...this.defaultHeaders,
    };

    const init: RequestInit = {
      method: "POST",
      headers,
      body: JSON.stringify(req),
    };
    if (signal) {
      init.signal = signal;
    }

    const response = await this.fetchImpl(`${this.baseUrl}${path}`, init);
    if (!response.ok) {
      throw await this.toHttpError(response, path);
    }
    if (!response.body) {
      throw new LubarchyError("Response body is empty for SSE stream", response.status, path);
    }

    const reader = response.body.getReader();
    const decoder = new TextDecoder("utf-8");
    let buffer = "";
    let finished = false;

    const handleBlock = (block: string): { chunk?: ChatStreamChunk; stop?: boolean } => {
      const data = parseSseData(block);
      if (data === null) {
        return {};
      }
      if (data === "[DONE]") {
        return { stop: true };
      }
      let parsed: unknown;
      try {
        parsed = JSON.parse(data);
      } catch {
        throw new LubarchyError(`Invalid JSON in SSE event: ${data}`, response.status, path, data);
      }
      if (typeof parsed === "object" && parsed !== null && "error" in parsed) {
        const errMessage = (parsed as { error: unknown }).error;
        if (typeof errMessage === "string" && errMessage.length > 0) {
          throw new LubarchyError(errMessage, 502, path, parsed);
        }
      }
      return { chunk: parsed as ChatStreamChunk };
    };

    try {
      while (true) {
        const { value, done } = await reader.read();
        if (done) {
          finished = true;
          break;
        }
        buffer += decoder.decode(value, { stream: true });

        let boundary = buffer.search(/\r?\n\r?\n/);
        while (boundary !== -1) {
          const match = buffer.slice(boundary).match(/^\r?\n\r?\n/);
          const sepLen = match ? match[0].length : 2;
          const block = buffer.slice(0, boundary);
          buffer = buffer.slice(boundary + sepLen);

          const result = handleBlock(block);
          if (result.stop) {
            finished = true;
            return;
          }
          if (result.chunk) {
            yield result.chunk;
          }

          boundary = buffer.search(/\r?\n\r?\n/);
        }
      }

      buffer += decoder.decode();
      if (buffer.trim().length > 0) {
        const result = handleBlock(buffer);
        if (result.chunk) {
          yield result.chunk;
        }
      }
    } finally {
      if (!finished) {
        await reader.cancel().catch(() => {});
      }
      reader.releaseLock();
    }
  }
}

export function createLubarchyClient(options?: LubarchyClientOptions): LubarchyClient {
  return new LubarchyClient(options);
}
