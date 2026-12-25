import { LubarchyClient } from "./client.js";
import { DEFAULT_LUBARCHY_CORE_URL, type LubarchyClientOptions } from "./types.js";

type EnvMap = Record<string, string | undefined>;

function readDefaultEnv(): EnvMap {
  const proc = (globalThis as { process?: { env?: EnvMap } }).process;
  return proc?.env ?? {};
}

/** Resolves the lubarchy-core URL from server/public Next.js env variables. */
export function getLubarchyCoreUrl(env: EnvMap = readDefaultEnv()): string {
  const candidate =
    env.LUBARCHY_CORE_URL ?? env.NEXT_PUBLIC_LUBARCHY_CORE_URL ?? DEFAULT_LUBARCHY_CORE_URL;
  const trimmed = candidate.trim();
  return trimmed ? trimmed.replace(/\/+$/, "") : DEFAULT_LUBARCHY_CORE_URL;
}

/** Creates a `LubarchyClient` configured from Next.js runtime environment variables. */
export function createNextLubarchyClient(
  options: LubarchyClientOptions & { env?: EnvMap } = {},
): LubarchyClient {
  const { env, baseUrl, ...rest } = options;
  return new LubarchyClient({
    ...rest,
    baseUrl: baseUrl ?? getLubarchyCoreUrl(env),
  });
}
