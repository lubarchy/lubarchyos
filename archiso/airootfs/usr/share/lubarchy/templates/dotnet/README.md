# __PROJECT_NAME__ (.NET Web API)

Scaffolded with `lubarchy-new.sh dotnet`.

## Local Configuration

Copy `.env.example` to `.env` or merge `appsettings.Lubarchy.json` into your app settings:

- `LUBARCHY_CORE_URL` — local `lubarchy-core` HTTP IPC endpoint (default `http://127.0.0.1:7777`).
- `LUBARCHY_AI_PROVIDER` — default AI provider route (default `ollama`).

## SDK

Reference `Lubarchy.Sdk` and configure it using `LubarchyConfig` in `LubarchyConfig.cs`.
