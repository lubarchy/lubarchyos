# Lubarchy Core Operational Guide

Concise operational reference for the Lubarchy OS Rust workspace (`core/`), local HTTP IPC daemon, unified CLI, stdio MCP server, and provider-agnostic inference router.

## 1. Workspace Architecture & Lints

Workspace manifest: `core/Cargo.toml` (edition `2024`, resolver `2`, version `0.1.0`).

| Crate | Path | Responsibility |
| --- | --- | --- |
| `lubarchy-ai` | `core/lubarchy-ai` | Provider-agnostic HTTP/SSE router (`AiRouter`) with retries and offline fallback. |
| `lubarchy-wm` | `core/lubarchy-wm` | Hyprland Unix socket IPC (`HyprlandIpc`), theme generator (`ThemeManager`), and Quickshell plugin manager (`WidgetManager`). |
| `lubarchy-sys` | `core/lubarchy-sys` | Safe wrappers for host info, `pacman`/`yay`/`mise` updates, Btrfs/Snapper snapshots, GPU detection, and systemd validation. |
| `lubarchy-cli` | `core/lubarchy-cli` | `lubarchy` binary bundling the CLI, Axum HTTP IPC server (`server.rs`), and stdio JSON-RPC 2.0 MCP server (`mcp.rs`). |

Enforced workspace lints (`core/Cargo.toml`):
- `[workspace.lints.rust]`: `unsafe_code = "forbid"`
- `[workspace.lints.clippy]`: `unwrap_used = "deny"`, `expect_used = "deny"`
- Zero `.unwrap()` / `.expect()` in production code (allowed only inside `#[cfg(test)]` modules via `#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]`).
- HTTP TLS uses `rustls-tls` (`default-features = false` on `reqwest`).

## 2. Privacy & Package Mirror Policy

- **Zero telemetry**: `lubarchy-core` binds to loopback (`127.0.0.1:7777`) by default, emits structured logs only to `stderr` (default filter: `warn`), and sends no background analytics, crash reports, or usage pings. Outbound traffic occurs only when an explicit user/tool call targets a configured remote provider or runs package/system updates.
- **Official Arch mirror policy**: System packages come exclusively from official Arch Linux repositories via `pacman -Syu` (`list_explicit` uses `pacman -Qqe`). Foreign/AUR packages are isolated (`yay -Sua`, `list_foreign` uses `pacman -Qqm`) and language runtimes use `mise upgrade`. All update flows run through `/usr/local/bin/lubarchy-update` with pre-update Snapper snapshots enabled unless `--no-snapshot` is passed.

## 3. HTTP IPC API (`http://127.0.0.1:7777`)

JSON errors return `{ "error": "<message>" }`. CORS permits any origin, method, and header for local desktop shell integration.

| Method | Path | Request Body | Response (`200 OK`) / Error |
| --- | --- | --- | --- |
| `GET` | `/health` | — | `{ "status": "ok", "version": "<pkg>", "service": "lubarchy-core" }` |
| `GET` | `/v1/system/info` | — | `{ hostname, kernel, os_name, arch, gpu_summary }` |
| `POST` | `/v1/system/snapshot` | `{ description, dry_run?: bool }` | `{ snapshot_id, backend, dry_run, command }` (`400` on invalid description/failure) |
| `POST` | `/v1/system/update` | `{ dry_run?: bool, no_snapshot?: bool }` | `{ steps: [{ tool, args, executed, exit_code }], exit_code }` (`500` on failure) |
| `GET` | `/v1/wm/status` | — | `{ compositor, shell, hyprland_running, quickshell_running, active_theme }` |
| `GET` | `/v1/wm/themes` | — | `{ active, available: string[] }` (`500` on error) |
| `POST` | `/v1/wm/themes/apply` | `{ name, no_reload?: bool }` | `{ active, reloaded }` (`400` on error) |
| `GET` | `/v1/wm/widgets` | — | `{ widgets: [{ id, name, version, kind, enabled, source, path }] }` (`500` on error) |
| `POST` | `/v1/wm/widgets/{id}/enable` | — | `{ id, enabled: true, reloaded }` (`400` on read-only/invalid plugin) |
| `POST` | `/v1/wm/widgets/{id}/disable` | — | `{ id, enabled: false, reloaded }` (`400` on read-only/invalid plugin) |
| `POST` | `/v1/wm/widgets/{id}/rollback` | — | `{ id, restored, backup_used }` (`400` on missing backup/error) |
| `POST` | `/v1/wm/reload` | — | `{ hyprland: bool, quickshell: bool }` |
| `POST` | `/v1/chat/completions` | `ChatRequest` (`{ provider?, model?, messages, temperature?, max_tokens? }`) | `{ provider_used, model, content, fallback_used }` (`502` if all providers fail) |
| `POST` | `/v1/chat/stream` | `ChatRequest` | `text/event-stream` SSE of `StreamChunk` JSON `{ delta, done, provider_used? }` (`502` if stream open fails) |

## 4. `lubarchy` CLI & MCP Server

### CLI Subcommands

| Command | Flags / Args | Purpose |
| --- | --- | --- |
| `lubarchy serve` | `--bind <addr>` (default `127.0.0.1:7777`) | Start the local Axum HTTP IPC server. |
| `lubarchy mcp --serve` | `--serve` (required) | Run the newline-delimited JSON-RPC 2.0 MCP server over stdio. |
| `lubarchy new <kind> <name>` | `--output-dir <path>` | Scaffold a project or theme via `templates/lubarchy-new.sh`. |
| `lubarchy wm status` | — | Print Hyprland, Quickshell, and active theme status JSON. |
| `lubarchy wm themes` | — | List active and available themes. |
| `lubarchy wm theme-set <name>` | `--no-reload` | Generate theme configs (`hyprland.lua`, terminal, GTK, launcher, notifications) and reload unless skipped. |
| `lubarchy wm widgets` | — | List system (read-only) and user Quickshell plugins. |
| `lubarchy wm widget-enable <id>` | — | Enable a user plugin manifest (creates backup first). |
| `lubarchy wm widget-disable <id>` | — | Disable a user plugin manifest (creates backup first). |
| `lubarchy wm widget-rollback <id>` | — | Restore the latest backup manifest for a user plugin. |
| `lubarchy wm reload` | — | Reload Hyprland and check Quickshell running state. |
| `lubarchy sys info` | — | Print host OS, kernel, arch, and GPU summary. |
| `lubarchy sys snapshot <description>` | `--dry-run` | Create or preview a Snapper root snapshot (syncs Limine when installed). |
| `lubarchy sys update` | `--dry-run`, `--no-snapshot` | Run or preview unified `pacman`/`yay`/`mise` update via `lubarchy-update`. |
| `lubarchy sys gpu` | `--env-only`, `--dry-run` | Detect GPU configuration and environment settings. |
| `lubarchy chat <prompt>` | — | Send a single user prompt through `AiRouter` and print response content. |

### MCP Tools (Protocol `2024-11-05`)

Served via `lubarchy mcp --serve`. Supports `initialize`, `ping`, `tools/list`, and `tools/call` (notifications without `id` are ignored).

| Tool | Required Args | Optional Args | Behavior |
| --- | --- | --- | --- |
| `system_info` | — | — | Collect host OS, kernel, architecture, and GPU summary. |
| `wm_status` | — | — | Return Hyprland/Quickshell runtime status and active theme. |
| `theme_list` | — | — | List available themes and the currently active theme. |
| `theme_set` | `name` | `no_reload` (`false`) | Apply theme across Hyprland Lua, Quickshell, terminal, and GTK. |
| `widget_list` | — | — | List Quickshell plugins across system and user directories. |
| `widget_toggle` | `id`, `enabled` | — | Enable or disable a user Quickshell plugin manifest with backup. |
| `widget_rollback` | `id` | — | Restore the latest backup manifest for a user Quickshell plugin. |
| `snapshot_create` | `description` | `dry_run` (`true`) | Create or dry-run a Btrfs/Snapper root snapshot. |
| `chat_complete` | `prompt` | — | Send a prompt through the provider-agnostic `lubarchy-ai` router. |

## 5. `lubarchy-ai` Protocol Router

### Supported Protocols

| `ProviderKind` | Wire Protocol / Endpoint | Default Base URL | Auth Header / Param |
| --- | --- | --- | --- |
| `google_genai` | `POST /v1beta/models/{model}:generateContent` (`:streamGenerateContent?alt=sse` for stream) | `https://generativelanguage.googleapis.com` | `?key=<api_key>` |
| `anthropic_compat` | `POST /v1/messages` | `https://api.anthropic.com` | `x-api-key`, `anthropic-version: 2023-06-01` |
| `openai_compat` | `POST /v1/chat/completions` | `https://api.openai.com` | `Authorization: Bearer <api_key>` |
| `ollama` | `POST /v1/chat/completions` | `http://127.0.0.1:11434` | None (local) |
| `lm_studio` | `POST /v1/chat/completions` | `http://127.0.0.1:1234` | None (local) |

`ProviderKind::from_str` also accepts aliases `google`, `anthropic`, `openai`, `lmstudio`, and `lm-studio`. Trailing `/v1` suffixes are stripped from local base URLs automatically.

### Environment Variables

| Variable | Default | Notes |
| --- | --- | --- |
| `LUBARCHY_AI_PROVIDER` | `ollama` | Default primary provider (`ProviderKind`). |
| `LUBARCHY_AI_FALLBACK` | Auto chain | Comma-separated fallback order; if unset, builds `[default, google_genai, anthropic_compat, openai_compat, ollama, lm_studio]` filtered to configured providers. |
| `LUBARCHY_AI_MAX_RETRIES` | `2` | Retries per provider on transient errors. |
| `LUBARCHY_AI_TIMEOUT_SECS` | `60` | Per-request HTTP client timeout. |
| `OLLAMA_HOST` / `LUBARCHY_OLLAMA_URL` | `http://127.0.0.1:11434` | Ollama endpoint (`OLLAMA_HOST` takes precedence). |
| `LUBARCHY_OLLAMA_MODEL` | `qwen2.5-coder` | Default Ollama model. |
| `LUBARCHY_LMSTUDIO_URL` | `http://127.0.0.1:1234` | LM Studio endpoint. |
| `LUBARCHY_LMSTUDIO_MODEL` | `local-model` | Default LM Studio model. |
| `LUBARCHY_GOOGLE_API_KEY` | — | Enables `google_genai` when non-empty. |
| `LUBARCHY_GOOGLE_URL` | `https://generativelanguage.googleapis.com` | Override `google_genai` base URL. |
| `LUBARCHY_GOOGLE_MODEL` | `default` | Default `google_genai` model. |
| `LUBARCHY_ANTHROPIC_API_KEY` | — | Enables `anthropic_compat` when non-empty. |
| `LUBARCHY_ANTHROPIC_URL` | `https://api.anthropic.com` | Override `anthropic_compat` base URL. |
| `LUBARCHY_ANTHROPIC_MODEL` | `default` | Default `anthropic_compat` model. |
| `LUBARCHY_OPENAI_API_KEY` | — | Enables `openai_compat` when non-empty. |
| `LUBARCHY_OPENAI_URL` | `https://api.openai.com` | Override `openai_compat` base URL. |
| `LUBARCHY_OPENAI_MODEL` | `default` | Default `openai_compat` model. |

### Retries, Streaming & Offline Fallback

- **Exponential backoff**: `chat()` retries transient errors (`AiError::Transport`, HTTP `429`, and HTTP `>= 500`) up to `max_retries` times with delay `base_backoff_ms * 2^attempt` (default `base_backoff_ms = 150` ms, shift capped at `8x`). Non-retryable errors advance immediately to the next provider.
- **SSE streaming**: `stream_chat()` opens the first reachable provider in candidate order and normalizes provider SSE frames into `StreamChunk { delta, done, provider_used }`, emitting a terminal `{ delta: "", done: true }` frame. Mid-stream errors surface as an SSE event `{ "error": "...", "done": true }`.
- **Offline fallback**: If remote providers are unconfigured or fail, candidate order falls through to local `ollama` and `lm_studio` (`fallback_used: true` on non-streaming responses when `idx > 0`). If every candidate fails, `AiError::AllProvidersFailed` is returned with aggregated details (`502 Bad Gateway` over HTTP IPC).

## 6. Verification Checklist

Run from `core/` after any change:

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Check the running HTTP IPC daemon:

```bash
curl -fsS http://127.0.0.1:7777/health
```

Expected response: `{"service":"lubarchy-core","status":"ok","version":"0.1.0"}`.
