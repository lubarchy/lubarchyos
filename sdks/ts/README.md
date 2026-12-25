# `@lubarchy/sdk` (TypeScript)

Zero-dependency TypeScript client SDK for the local `lubarchy-core` HTTP IPC endpoint (`http://127.0.0.1:7777`, overrideable via `LUBARCHY_CORE_URL`). Uses the built-in `fetch` API and targets Node 18+ and Bun.

## Installation / Build

```bash
bun build src/index.ts --outdir dist --target node
node --test test/client.test.mjs
```

## Quick Start

```ts
import { LubarchyClient } from "@lubarchy/sdk";

const client = new LubarchyClient(); // reads LUBARCHY_CORE_URL or http://127.0.0.1:7777

const health = await client.health();
const info = await client.systemInfo();
const themes = await client.wmThemes();
const reply = await client.chat({
  messages: [{ role: "user", content: "Summarize current system status" }],
});

for await (const chunk of client.chatStream({
  messages: [{ role: "user", content: "Stream a short greeting" }],
})) {
  process.stdout.write(chunk.delta);
}
```

## NestJS Usage

The SDK ships provider helpers without depending on `@nestjs/common`:

```ts
import { Inject, Injectable, Module } from "@nestjs/common";
import {
  LUBARCHY_CLIENT_TOKEN,
  LubarchyClient,
  createLubarchyAsyncProvider,
  createLubarchyProvider,
} from "@lubarchy/sdk";

@Injectable()
export class SystemService {
  constructor(
    @Inject(LUBARCHY_CLIENT_TOKEN) private readonly lubarchy: LubarchyClient,
  ) {}

  getInfo() {
    return this.lubarchy.systemInfo();
  }
}

@Module({
  providers: [createLubarchyProvider(), SystemService],
  exports: [SystemService],
})
export class LubarchyModule {}
```

For configuration from `ConfigService`:

```ts
import { ConfigService } from "@nestjs/config";

createLubarchyAsyncProvider({
  inject: [ConfigService],
  useFactory: (config: ConfigService) => ({
    baseUrl: config.get<string>("LUBARCHY_CORE_URL"),
  }),
});
```

## Next.js Usage

`createNextLubarchyClient()` checks `LUBARCHY_CORE_URL`, then `NEXT_PUBLIC_LUBARCHY_CORE_URL`, then defaults to `http://127.0.0.1:7777`.

### Server Component / Route Handler

```ts
import { createNextLubarchyClient } from "@lubarchy/sdk";

export async function GET() {
  const client = createNextLubarchyClient();
  const status = await client.wmStatus();
  return Response.json(status);
}
```

### Streaming Route Handler

```ts
import { createNextLubarchyClient } from "@lubarchy/sdk";

export async function POST(req: Request) {
  const body = await req.json();
  const client = createNextLubarchyClient();
  const encoder = new TextEncoder();

  const stream = new ReadableStream({
    async start(controller) {
      for await (const chunk of client.chatStream(body, req.signal)) {
        controller.enqueue(encoder.encode(`data: ${JSON.stringify(chunk)}\n\n`));
      }
      controller.close();
    },
  });

  return new Response(stream, {
    headers: { "content-type": "text/event-stream" },
  });
}
```

## Endpoints Covered

- `health()` -> `GET /health`
- `systemInfo()` -> `GET /v1/system/info`
- `snapshot({ description, dry_run? })` -> `POST /v1/system/snapshot`
- `update({ dry_run?, no_snapshot? })` -> `POST /v1/system/update`
- `wmStatus()` -> `GET /v1/wm/status`
- `wmThemes()` -> `GET /v1/wm/themes`
- `wmThemeApply({ name, no_reload? })` -> `POST /v1/wm/themes/apply`
- `wmWidgets()` -> `GET /v1/wm/widgets`
- `widgetEnable(id)` -> `POST /v1/wm/widgets/{id}/enable`
- `widgetDisable(id)` -> `POST /v1/wm/widgets/{id}/disable`
- `widgetRollback(id)` -> `POST /v1/wm/widgets/{id}/rollback`
- `wmReload()` -> `POST /v1/wm/reload`
- `chat(req)` -> `POST /v1/chat/completions`
- `chatStream(req)` -> `POST /v1/chat/stream` (SSE async generator)
