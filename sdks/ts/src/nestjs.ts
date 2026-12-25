import { LubarchyClient } from "./client.js";
import type { LubarchyClientOptions } from "./types.js";

/** Injection token usable with `@Inject(LUBARCHY_CLIENT_TOKEN)` in NestJS without importing `@nestjs/common`. */
export const LUBARCHY_CLIENT_TOKEN = Symbol.for("LUBARCHY_CLIENT");

/** Structural match for NestJS `FactoryProvider<LubarchyClient>`. */
export interface LubarchyFactoryProvider {
  provide: typeof LUBARCHY_CLIENT_TOKEN;
  useFactory: () => LubarchyClient;
}

/** Structural match for an async NestJS `FactoryProvider<LubarchyClient>`. */
export interface LubarchyAsyncFactoryProvider<TArgs extends unknown[] = unknown[]> {
  provide: typeof LUBARCHY_CLIENT_TOKEN;
  inject: unknown[];
  useFactory: (...args: TArgs) => Promise<LubarchyClient>;
}

/** Creates a NestJS custom provider definition for `LubarchyClient`. */
export function createLubarchyProvider(
  options: LubarchyClientOptions = {},
): LubarchyFactoryProvider {
  return {
    provide: LUBARCHY_CLIENT_TOKEN,
    useFactory: () => new LubarchyClient(options),
  };
}

/** Creates an async NestJS provider definition (e.g., when reading configuration from ConfigService). */
export function createLubarchyAsyncProvider<TArgs extends unknown[]>(config: {
  inject?: unknown[];
  useFactory: (...args: TArgs) => LubarchyClientOptions | Promise<LubarchyClientOptions>;
}): LubarchyAsyncFactoryProvider<TArgs> {
  return {
    provide: LUBARCHY_CLIENT_TOKEN,
    inject: config.inject ?? [],
    useFactory: async (...args: TArgs) => new LubarchyClient(await config.useFactory(...args)),
  };
}
