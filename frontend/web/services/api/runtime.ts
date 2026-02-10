/**
 * Determine whether the app is running in mock-API mode.
 *
 * In a Nuxt runtime context we read from `useRuntimeConfig().public`.
 * Outside Nuxt (plain unit tests, scripts) we fall back to `process.env`.
 */
export function useMockApiMode(): boolean {
  // Nuxt auto-imports `useRuntimeConfig` — if it's available, prefer it.
  // The `typeof` check keeps this module importable from non-Nuxt contexts
  // such as vitest without happy-dom / nuxt test-utils.
  try {
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    const cfg = (globalThis as any).__nuxt_runtimeConfig?.public;
    if (cfg?.apiMode) {
      return cfg.apiMode === "mock";
    }
  } catch {
    // Not in Nuxt context — fall through
  }

  if (typeof process !== "undefined" && process.env?.NUXT_PUBLIC_API_MODE) {
    return process.env.NUXT_PUBLIC_API_MODE === "mock";
  }

  // Default to mock when no config is available (dev / test)
  return true;
}
