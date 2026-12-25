# Skill: Desktop App Scaffolding & Integration

Operational guide for scaffolding, wiring to `lubarchy-core`, integrating into the Lubarchy OS desktop, and verifying applications across Rust, TypeScript (NestJS / Next.js), and .NET 8.

---

## 1. Scaffolding Projects

Use `lubarchy new` (Rust CLI) or `lubarchy-new` (wrapper around `/usr/share/lubarchy/templates/lubarchy-new.sh`, or `./templates/lubarchy-new.sh` inside the repo).

```bash
# Rust CLI (supports --output-dir)
lubarchy new <rust|nestjs|next|dotnet|theme> <name> [--output-dir <dir>]

# Wrapper script (full flag support)
lubarchy-new <rust|nestjs|next|dotnet|theme> <name> [--output-dir <dir>] [--dry-run] [--offline]
```

### Flags (`lubarchy-new` / `templates/lubarchy-new.sh`)

| Flag | Description |
| --- | --- |
| `--output-dir <dir>` | Parent directory for output. Defaults to `.` for code projects and `$HOME/.config/lubarchy/themes` for `theme`. |
| `--dry-run` | Validate inputs and print planned target path, commands, and files without writing to disk. |
| `--offline` | Render strictly from local template files without invoking `mise`, `npx`, or `dotnet`. |
| `-h`, `--help` | Print usage help and exit. |

### Templates & Mode Behavior

| Type | Generated Files | Core URL Env Var | SDK | Offline Behavior |
| --- | --- | --- | --- | --- |
| `rust` | `Cargo.toml`, `src/main.rs`, `.env.example`, `.gitignore` | `LUBARCHY_CORE_URL` | `lubarchy-sdk` | Always offline. |
| `nestjs` | `.env.example`, `src/lubarchy.config.ts`, `README.md` | `LUBARCHY_CORE_URL` | `@lubarchy/sdk` | Overlay files only; skips `mise` / `npx`. |
| `next` | `.env.example`, `src/lib/lubarchy.config.ts`, `README.md` | `NEXT_PUBLIC_LUBARCHY_CORE_URL` | `@lubarchy/sdk` | Overlay files only; skips `mise` / `npx`. |
| `dotnet` | `.env.example`, `LubarchyConfig.cs`, `appsettings.Lubarchy.json`, `README.md` | `LUBARCHY_CORE_URL` | `Lubarchy.Sdk` | Overlay files only; skips `mise` / `dotnet`. |
| `theme` | `colors.toml`, `theme.json` | — | — | Always offline. |

Without `--offline`, `nestjs`, `next`, and `dotnet` invoke `mise` with `@nestjs/cli`, `create-next-app@latest`, or `dotnet new webapi`, then apply Lubarchy overlay files on top. If `mise` is absent, a warning is printed and local overlays are applied directly.

---

## 2. Name Validation & Core Endpoint

### Strict Name Rules

- `<name>` must match `^[a-zA-Z0-9][a-zA-Z0-9._-]*$`.
- Must not contain `..`, path slashes, or spaces.
- For `theme`, the reserved name `active` is rejected.
- Target directory must not already exist as a non-empty directory or non-directory file.

Automatic name normalization during template rendering:
- Cargo package name: `.` is replaced with `-`.
- .NET namespace: `.` and `-` are replaced with `_`, and a leading digit is prefixed with `_`.

### Core IPC Endpoint

```dotenv
# Rust, NestJS, and .NET
LUBARCHY_CORE_URL=http://127.0.0.1:7777

# Next.js client/server config (createNextLubarchyClient checks LUBARCHY_CORE_URL first)
NEXT_PUBLIC_LUBARCHY_CORE_URL=http://127.0.0.1:7777
```

---

## 3. SDK Integration

### Rust (`lubarchy-sdk`)

Add as a path dependency in `Cargo.toml`:

```toml
[dependencies]
lubarchy-sdk = { path = "sdks/rust/lubarchy-sdk" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

```rust
use lubarchy_sdk::{ChatMessage, ChatRequest, LubarchyClient, SnapshotRequest};

#[tokio::main]
async fn main() -> lubarchy_sdk::Result<()> {
    let client = LubarchyClient::default_local()?;
    let health = client.health().await?;
    let info = client.system_info().await?;
    let snap = client
        .system_snapshot(&SnapshotRequest {
            description: "pre-change".to_owned(),
            dry_run: true,
        })
        .await?;
    let reply = client
        .chat_completions(&ChatRequest::new(vec![ChatMessage::user("Status check")]))
        .await?;
    println!("{} {} host={} planned={} reply={}", health.service, health.version, info.hostname, snap.command, reply.content);
    Ok(())
}
```

### TypeScript (`@lubarchy/sdk`)

Zero-dependency client using built-in `fetch` (Node 18+ / Bun).

**NestJS:**

```ts
import { Inject, Injectable, Module } from "@nestjs/common";
import { ConfigService } from "@nestjs/config";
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
  providers: [
    createLubarchyProvider(),
    // Or configure dynamically from ConfigService:
    // createLubarchyAsyncProvider({
    //   inject: [ConfigService],
    //   useFactory: (config: ConfigService) => ({
    //     baseUrl: config.get<string>("LUBARCHY_CORE_URL"),
    //   }),
    // }),
    SystemService,
  ],
  exports: [SystemService],
})
export class LubarchyModule {}
```

**Next.js (Route Handler / Streaming SSE):**

```ts
import { createNextLubarchyClient } from "@lubarchy/sdk";

export async function GET() {
  const client = createNextLubarchyClient();
  return Response.json(await client.wmStatus());
}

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

### .NET 8 (`Lubarchy.Sdk`)

```csharp
using Lubarchy.Sdk;
using Microsoft.Extensions.DependencyInjection;

// Direct instantiation
using var client = new LubarchyClient(new LubarchyClientOptions
{
    BaseUrl = "http://127.0.0.1:7777",
    Timeout = TimeSpan.FromSeconds(30),
});
var health = await client.GetHealthAsync();
var info = await client.GetSystemInfoAsync();

// Dependency injection (singleton LubarchyClient)
var services = new ServiceCollection();
services.AddLubarchyClient(options =>
{
    options.BaseUrl = "http://127.0.0.1:7777";
    options.Timeout = TimeSpan.FromSeconds(30);
});
```

Non-success HTTP responses and invalid JSON throw `LubarchyException` exposing `StatusCode` and `ResponseBody`.

---

## 4. Desktop Integration

### Application Launcher Entry

Create `~/.local/share/applications/<app-id>.desktop` (do not write to `/usr/share/lubarchy/`):

```ini
[Desktop Entry]
Type=Application
Name=My Lubarchy App
Comment=Local desktop client connected to lubarchy-core
Exec=/absolute/path/to/my-app
Icon=applications-development
Terminal=false
Categories=Utility;Development;
StartupWMClass=my-app
```

Refresh the launcher cache if needed: `update-desktop-database ~/.local/share/applications`.

### Active Theme (GTK / Qt6)

Switching themes via `lubarchy-theme-set <name>` or `lubarchy wm theme-set <name>` regenerates `~/.config/lubarchy/themes/active/`:

- `theme.json` and `colors.toml` — single source of truth containing `name`, `mode`, and all 13 palette tokens (`background`, `surface`, `foreground`, `muted`, `selection`, `accent`, `accent_alt`, `red`, `green`, `yellow`, `blue`, `magenta`, `cyan`).
- `gtk.css` — GTK styling target; GTK apps inherit the active theme without hardcoding colors.
- Qt6 apps should follow the active platform theme/palette or load tokens dynamically from `~/.config/lubarchy/themes/active/theme.json`.
- Theme-change side effects belong in executable hooks under `~/.config/lubarchy/hooks/theme-set.d/`.

### Hyprland Lua Window Rules

Add user window rules under `~/.config/lubarchy/overrides/hypr/<app-id>.lua` (loaded automatically by `L.load_overrides()`):

```lua
L.window("my-app", {
  float = true,
  center = true,
  size = "1100 720",
})
```

Validate Lua syntax and reload:

```bash
luac -p ~/.config/lubarchy/overrides/hypr/<app-id>.lua && hyprctl reload
```

---

## 5. Verification Checklist

Run the checks for the affected stack before marking work done:

- **Template / Script:**
  - `bash -n templates/lubarchy-new.sh`
  - `lubarchy-new <type> <name> --dry-run --offline --output-dir /tmp/lubarchy-test`
  - For `theme`, validate `theme.json` with `jq .` against `/usr/share/lubarchy/schemas/theme.schema.json`
- **Rust:**
  - `cargo check`
  - `cargo test`
- **TypeScript (`@lubarchy/sdk` / NestJS / Next.js):**
  - `bun build src/index.ts --outdir dist --target node` (SDK)
  - `node --test test/client.test.mjs` (SDK)
- **.NET 8:**
  - `dotnet build Lubarchy.Sdk/Lubarchy.Sdk.csproj`
  - `dotnet test Lubarchy.Sdk.Tests/Lubarchy.Sdk.Tests.csproj`
- **Desktop Integration:**
  - `desktop-file-validate ~/.local/share/applications/<app-id>.desktop` (if installed)
  - `luac -p ~/.config/lubarchy/overrides/hypr/<app-id>.lua` (if window rules added)
