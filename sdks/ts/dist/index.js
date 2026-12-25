// src/types.ts
var DEFAULT_LUBARCHY_CORE_URL = "http://127.0.0.1:7777";

// src/client.ts
class LubarchyError extends Error {
  status;
  endpoint;
  body;
  constructor(message, status, endpoint, body) {
    super(message);
    this.name = "LubarchyError";
    this.status = status;
    this.endpoint = endpoint;
    this.body = body;
  }
}
function readEnvVar(name) {
  const proc = globalThis.process;
  return proc?.env?.[name];
}
function normalizeBaseUrl(raw) {
  const trimmed = raw.trim();
  if (!trimmed) {
    return DEFAULT_LUBARCHY_CORE_URL;
  }
  return trimmed.replace(/\/+$/, "");
}
function resolveBaseUrl(explicit) {
  return normalizeBaseUrl(explicit ?? readEnvVar("LUBARCHY_CORE_URL") ?? DEFAULT_LUBARCHY_CORE_URL);
}
function validateWidgetId(id) {
  const trimmed = id.trim();
  if (!trimmed) {
    throw new Error("widget id must not be empty");
  }
  return encodeURIComponent(trimmed);
}
function parseErrorMessage(body, status, path) {
  if (typeof body === "object" && body !== null && "error" in body) {
    const errVal = body.error;
    if (typeof errVal === "string" && errVal.length > 0) {
      return errVal;
    }
  }
  if (typeof body === "string" && body.trim().length > 0) {
    return body.trim();
  }
  return `lubarchy-core request to ${path} failed with HTTP ${status}`;
}
function parseSseData(block) {
  const dataLines = [];
  for (const rawLine of block.split(/\r?\n/)) {
    if (rawLine.startsWith(":") || rawLine.length === 0) {
      continue;
    }
    if (rawLine.startsWith("data:")) {
      const value = rawLine.slice(5);
      dataLines.push(value.startsWith(" ") ? value.slice(1) : value);
    }
  }
  return dataLines.length > 0 ? dataLines.join(`
`) : null;
}

class LubarchyClient {
  baseUrl;
  fetchImpl;
  defaultHeaders;
  timeoutMs;
  constructor(options = {}) {
    this.baseUrl = resolveBaseUrl(options.baseUrl);
    const impl = options.fetch ?? globalThis.fetch;
    if (typeof impl !== "function") {
      throw new Error("No fetch implementation available in this runtime");
    }
    this.fetchImpl = impl;
    this.defaultHeaders = { ...options.headers ?? {} };
    this.timeoutMs = options.timeoutMs;
  }
  buildSignal(external, allowTimeout = true) {
    if (!allowTimeout || this.timeoutMs === undefined || this.timeoutMs <= 0) {
      return { signal: external, cleanup: () => {} };
    }
    const controller = new AbortController;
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
      }
    };
  }
  async toHttpError(response, path) {
    const rawText = await response.text();
    let parsed = rawText;
    if (rawText.length > 0) {
      try {
        parsed = JSON.parse(rawText);
      } catch {
        parsed = rawText;
      }
    }
    return new LubarchyError(parseErrorMessage(parsed, response.status, path), response.status, path, parsed);
  }
  async request(method, path, body, signal) {
    const headers = {
      Accept: "application/json",
      ...this.defaultHeaders
    };
    const init = {
      method,
      headers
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
      return await response.json();
    } finally {
      cleanup();
    }
  }
  health(signal) {
    return this.request("GET", "/health", undefined, signal);
  }
  systemInfo(signal) {
    return this.request("GET", "/v1/system/info", undefined, signal);
  }
  snapshot(req, signal) {
    return this.request("POST", "/v1/system/snapshot", {
      description: req.description,
      dry_run: req.dry_run ?? false
    }, signal);
  }
  update(req = {}, signal) {
    return this.request("POST", "/v1/system/update", {
      dry_run: req.dry_run ?? false,
      no_snapshot: req.no_snapshot ?? false
    }, signal);
  }
  wmStatus(signal) {
    return this.request("GET", "/v1/wm/status", undefined, signal);
  }
  wmThemes(signal) {
    return this.request("GET", "/v1/wm/themes", undefined, signal);
  }
  wmThemeApply(req, signal) {
    return this.request("POST", "/v1/wm/themes/apply", {
      name: req.name,
      no_reload: req.no_reload ?? false
    }, signal);
  }
  wmWidgets(signal) {
    return this.request("GET", "/v1/wm/widgets", undefined, signal);
  }
  widgetEnable(id, signal) {
    const encoded = validateWidgetId(id);
    return this.request("POST", `/v1/wm/widgets/${encoded}/enable`, undefined, signal);
  }
  widgetDisable(id, signal) {
    const encoded = validateWidgetId(id);
    return this.request("POST", `/v1/wm/widgets/${encoded}/disable`, undefined, signal);
  }
  widgetRollback(id, signal) {
    const encoded = validateWidgetId(id);
    return this.request("POST", `/v1/wm/widgets/${encoded}/rollback`, undefined, signal);
  }
  wmReload(signal) {
    return this.request("POST", "/v1/wm/reload", undefined, signal);
  }
  chat(req, signal) {
    return this.request("POST", "/v1/chat/completions", req, signal);
  }
  async* chatStream(req, signal) {
    const path = "/v1/chat/stream";
    const headers = {
      Accept: "text/event-stream",
      "Content-Type": "application/json",
      ...this.defaultHeaders
    };
    const init = {
      method: "POST",
      headers,
      body: JSON.stringify(req)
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
    const handleBlock = (block) => {
      const data = parseSseData(block);
      if (data === null) {
        return {};
      }
      if (data === "[DONE]") {
        return { stop: true };
      }
      let parsed;
      try {
        parsed = JSON.parse(data);
      } catch {
        throw new LubarchyError(`Invalid JSON in SSE event: ${data}`, response.status, path, data);
      }
      if (typeof parsed === "object" && parsed !== null && "error" in parsed) {
        const errMessage = parsed.error;
        if (typeof errMessage === "string" && errMessage.length > 0) {
          throw new LubarchyError(errMessage, 502, path, parsed);
        }
      }
      return { chunk: parsed };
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
function createLubarchyClient(options) {
  return new LubarchyClient(options);
}
// src/nestjs.ts
var LUBARCHY_CLIENT_TOKEN = Symbol.for("LUBARCHY_CLIENT");
function createLubarchyProvider(options = {}) {
  return {
    provide: LUBARCHY_CLIENT_TOKEN,
    useFactory: () => new LubarchyClient(options)
  };
}
function createLubarchyAsyncProvider(config) {
  return {
    provide: LUBARCHY_CLIENT_TOKEN,
    inject: config.inject ?? [],
    useFactory: async (...args) => new LubarchyClient(await config.useFactory(...args))
  };
}
// src/nextjs.ts
function readDefaultEnv() {
  const proc = globalThis.process;
  return proc?.env ?? {};
}
function getLubarchyCoreUrl(env = readDefaultEnv()) {
  const candidate = env.LUBARCHY_CORE_URL ?? env.NEXT_PUBLIC_LUBARCHY_CORE_URL ?? DEFAULT_LUBARCHY_CORE_URL;
  const trimmed = candidate.trim();
  return trimmed ? trimmed.replace(/\/+$/, "") : DEFAULT_LUBARCHY_CORE_URL;
}
function createNextLubarchyClient(options = {}) {
  const { env, baseUrl, ...rest } = options;
  return new LubarchyClient({
    ...rest,
    baseUrl: baseUrl ?? getLubarchyCoreUrl(env)
  });
}
export {
  DEFAULT_LUBARCHY_CORE_URL,
  LUBARCHY_CLIENT_TOKEN,
  LubarchyClient,
  LubarchyError,
  createLubarchyAsyncProvider,
  createLubarchyClient,
  createLubarchyProvider,
  createNextLubarchyClient,
  getLubarchyCoreUrl,
  resolveBaseUrl
};
