import assert from "node:assert/strict";
import http from "node:http";
import { after, before, describe, it } from "node:test";

import {
  DEFAULT_LUBARCHY_CORE_URL,
  LUBARCHY_CLIENT_TOKEN,
  LubarchyClient,
  LubarchyError,
  createLubarchyAsyncProvider,
  createLubarchyProvider,
  createNextLubarchyClient,
  getLubarchyCoreUrl,
} from "../dist/index.js";

function readJsonBody(req) {
  return new Promise((resolve, reject) => {
    const chunks = [];
    req.on("data", (chunk) => chunks.push(chunk));
    req.on("end", () => {
      if (chunks.length === 0) {
        resolve(undefined);
        return;
      }
      try {
        resolve(JSON.parse(Buffer.concat(chunks).toString("utf8")));
      } catch (err) {
        reject(err);
      }
    });
    req.on("error", reject);
  });
}

function sendJson(res, status, payload) {
  const body = JSON.stringify(payload);
  res.writeHead(status, {
    "content-type": "application/json",
    "content-length": Buffer.byteLength(body),
  });
  res.end(body);
}

describe("@lubarchy/sdk", () => {
  /** @type {http.Server} */
  let server;
  /** @type {string} */
  let baseUrl;
  /** @type {LubarchyClient} */
  let client;
  /** @type {Array<{ method: string, url: string, body: unknown }>} */
  const recorded = [];

  before(async () => {
    server = http.createServer(async (req, res) => {
      const method = req.method ?? "GET";
      const url = req.url ?? "/";
      const body = method === "POST" ? await readJsonBody(req) : undefined;
      recorded.push({ method, url, body });

      if (method === "GET" && url === "/health") {
        return sendJson(res, 200, {
          status: "ok",
          version: "0.1.0",
          service: "lubarchy-core",
        });
      }

      if (method === "GET" && url === "/v1/system/info") {
        return sendJson(res, 200, {
          hostname: "lubarchy-box",
          kernel: "6.12.0",
          os_name: "Lubarchy OS",
          arch: "x86_64",
          gpu_summary: "Mock GPU",
        });
      }

      if (method === "POST" && url === "/v1/system/snapshot") {
        const reqBody = /** @type {{ description: string, dry_run: boolean }} */ (body);
        if (!reqBody.description) {
          return sendJson(res, 400, { error: "description cannot be empty" });
        }
        return sendJson(res, 200, {
          snapshot_id: reqBody.dry_run ? null : "42",
          backend: "snapper",
          dry_run: reqBody.dry_run,
          command: `snapper create --description "${reqBody.description}"`,
        });
      }

      if (method === "POST" && url === "/v1/system/update") {
        const reqBody = /** @type {{ dry_run: boolean, no_snapshot: boolean }} */ (body);
        return sendJson(res, 200, {
          steps: [
            {
              tool: "lubarchy-update",
              args: [
                ...(reqBody.dry_run ? ["--dry-run"] : []),
                ...(reqBody.no_snapshot ? ["--no-snapshot"] : []),
              ],
              executed: !reqBody.dry_run,
              exit_code: 0,
            },
          ],
          exit_code: 0,
        });
      }

      if (method === "GET" && url === "/v1/wm/status") {
        return sendJson(res, 200, {
          compositor: "hyprland",
          shell: "quickshell",
          hyprland_running: true,
          quickshell_running: true,
          active_theme: "catppuccin",
        });
      }

      if (method === "GET" && url === "/v1/wm/themes") {
        return sendJson(res, 200, {
          active: "catppuccin",
          available: ["catppuccin", "tokyo-night"],
        });
      }

      if (method === "POST" && url === "/v1/wm/themes/apply") {
        const reqBody = /** @type {{ name: string, no_reload: boolean }} */ (body);
        return sendJson(res, 200, {
          active: reqBody.name,
          reloaded: !reqBody.no_reload,
        });
      }

      if (method === "GET" && url === "/v1/wm/widgets") {
        return sendJson(res, 200, {
          widgets: [
            {
              id: "clock",
              name: "Clock",
              version: "1.0.0",
              kind: "bar",
              enabled: true,
              source: "system",
              path: "/usr/share/lubarchy/shell/plugins/clock",
            },
          ],
        });
      }

      if (method === "POST" && url === "/v1/wm/widgets/clock/enable") {
        return sendJson(res, 200, { id: "clock", enabled: true, reloaded: true });
      }

      if (method === "POST" && url === "/v1/wm/widgets/clock/disable") {
        return sendJson(res, 200, { id: "clock", enabled: false, reloaded: true });
      }

      if (method === "POST" && url === "/v1/wm/widgets/clock/rollback") {
        return sendJson(res, 200, {
          id: "clock",
          restored: true,
          backup_used: "clock-1700000000.json",
        });
      }

      if (method === "POST" && url === "/v1/wm/reload") {
        return sendJson(res, 200, { hyprland: true, quickshell: true });
      }

      if (method === "POST" && url === "/v1/chat/completions") {
        const reqBody = /** @type {{ model?: string }} */ (body);
        return sendJson(res, 200, {
          provider_used: "ollama",
          model: reqBody.model ?? "qwen2.5",
          content: "hello from mock core",
          fallback_used: false,
        });
      }

      if (method === "POST" && url === "/v1/chat/stream") {
        res.writeHead(200, {
          "content-type": "text/event-stream",
          "cache-control": "no-cache",
          connection: "keep-alive",
        });
        // Split across arbitrary byte boundaries to verify SSE buffering.
        res.write(": keep-alive\n\n");
        res.write('data: {"delta":"Hel');
        setTimeout(() => {
          res.write('lo ","done":false,"provider_used":"ollama"}\n\n');
          res.write('data: {"delta":"world","done":false}\n\n');
          res.write('data: {"delta":"","done":true,"provider_used":"ollama"}\n\n');
          res.end();
        }, 10);
        return;
      }

      return sendJson(res, 404, { error: `not found: ${method} ${url}` });
    });

    await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
    const address = server.address();
    assert.ok(address && typeof address !== "string");
    baseUrl = `http://127.0.0.1:${address.port}`;
    client = new LubarchyClient({ baseUrl });
  });

  after(async () => {
    await new Promise((resolve) => server.close(resolve));
  });

  it("checks health and systemInfo", async () => {
    const health = await client.health();
    assert.deepEqual(health, {
      status: "ok",
      version: "0.1.0",
      service: "lubarchy-core",
    });

    const info = await client.systemInfo();
    assert.equal(info.hostname, "lubarchy-box");
    assert.equal(info.os_name, "Lubarchy OS");
    assert.equal(info.arch, "x86_64");
  });

  it("creates snapshot and propagates API errors as LubarchyError", async () => {
    const snap = await client.snapshot({ description: "pre-upgrade", dry_run: true });
    assert.equal(snap.snapshot_id, null);
    assert.equal(snap.backend, "snapper");
    assert.equal(snap.dry_run, true);
    assert.match(snap.command, /pre-upgrade/);

    await assert.rejects(
      () => client.snapshot({ description: "" }),
      (err) => {
        assert.ok(err instanceof LubarchyError);
        assert.equal(err.status, 400);
        assert.equal(err.message, "description cannot be empty");
        assert.equal(err.endpoint, "/v1/system/snapshot");
        return true;
      },
    );
  });

  it("lists themes and manages widgets", async () => {
    const themes = await client.wmThemes();
    assert.equal(themes.active, "catppuccin");
    assert.deepEqual(themes.available, ["catppuccin", "tokyo-night"]);

    const disabled = await client.widgetDisable("clock");
    assert.deepEqual(disabled, { id: "clock", enabled: false, reloaded: true });

    const rolled = await client.widgetRollback("clock");
    assert.deepEqual(rolled, {
      id: "clock",
      restored: true,
      backup_used: "clock-1700000000.json",
    });
  });

  it("sends chat completions", async () => {
    const reply = await client.chat({
      provider: "ollama",
      model: "qwen2.5",
      messages: [{ role: "user", content: "ping" }],
      temperature: 0.2,
    });
    assert.equal(reply.provider_used, "ollama");
    assert.equal(reply.content, "hello from mock core");
    assert.equal(reply.fallback_used, false);
  });

  it("streams chat SSE chunks across split frames", async () => {
    const chunks = [];
    for await (const chunk of client.chatStream({
      messages: [{ role: "user", content: "greet" }],
    })) {
      chunks.push(chunk);
    }

    assert.equal(chunks.length, 3);
    assert.equal(
      chunks.map((c) => c.delta).join(""),
      "Hello world",
    );
    assert.equal(chunks[0].provider_used, "ollama");
    assert.equal(chunks[2].done, true);
  });

  it("supports NestJS provider helpers and Next.js env helpers", async () => {
    const provider = createLubarchyProvider({ baseUrl });
    assert.equal(provider.provide, LUBARCHY_CLIENT_TOKEN);
    const providedClient = provider.useFactory();
    assert.equal(providedClient.baseUrl, baseUrl);

    const asyncProvider = createLubarchyAsyncProvider({
      useFactory: async () => ({ baseUrl }),
    });
    const asyncClient = await asyncProvider.useFactory();
    assert.equal(asyncClient.baseUrl, baseUrl);

    assert.equal(getLubarchyCoreUrl({}), DEFAULT_LUBARCHY_CORE_URL);
    assert.equal(
      getLubarchyCoreUrl({ NEXT_PUBLIC_LUBARCHY_CORE_URL: "http://127.0.0.1:9000/" }),
      "http://127.0.0.1:9000",
    );
    assert.equal(
      getLubarchyCoreUrl({
        LUBARCHY_CORE_URL: "http://127.0.0.1:8000",
        NEXT_PUBLIC_LUBARCHY_CORE_URL: "http://127.0.0.1:9000",
      }),
      "http://127.0.0.1:8000",
    );

    const nextClient = createNextLubarchyClient({ env: { LUBARCHY_CORE_URL: baseUrl } });
    assert.equal((await nextClient.health()).status, "ok");
  });
});
