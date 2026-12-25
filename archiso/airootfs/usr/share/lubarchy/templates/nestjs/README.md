# __PROJECT_NAME__ (NestJS)

Scaffolded with `lubarchy-new.sh nestjs`.

## Local Configuration

Copy `.env.example` to `.env` and adjust values if needed:

- `LUBARCHY_CORE_URL` — local `lubarchy-core` HTTP IPC endpoint (default `http://127.0.0.1:7777`).
- `LUBARCHY_AI_PROVIDER` — default AI provider route (default `ollama`).
- `PORT` — NestJS HTTP port (default `3000`).

## SDK

Import `@lubarchy/sdk` and pass `loadLubarchyConfig().coreUrl` from `src/lubarchy.config.ts`.
