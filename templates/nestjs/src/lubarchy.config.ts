// Lubarchy configuration for __PROJECT_NAME__.
// Pair with @lubarchy/sdk to talk to the local lubarchy-core HTTP IPC service.

export interface LubarchyConfig {
  coreUrl: string;
  aiProvider: string;
  port: number;
}

export function loadLubarchyConfig(): LubarchyConfig {
  return {
    coreUrl: process.env.LUBARCHY_CORE_URL ?? "http://127.0.0.1:7777",
    aiProvider: process.env.LUBARCHY_AI_PROVIDER ?? "ollama",
    port: Number(process.env.PORT ?? "3000"),
  };
}
