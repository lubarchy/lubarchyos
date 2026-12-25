# __PROJECT_NAME__ (Next.js)

Scaffolded with `lubarchy-new.sh next`.

## Local Configuration

Copy `.env.example` to `.env.local` and adjust values if needed:

- `NEXT_PUBLIC_LUBARCHY_CORE_URL` — local `lubarchy-core` HTTP IPC endpoint (default `http://127.0.0.1:7777`).
- `LUBARCHY_AI_PROVIDER` — default AI provider route (default `ollama`).

## SDK

Import `@lubarchy/sdk` and pass `lubarchyConfig.coreUrl` from `src/lib/lubarchy.config.ts`.
