/**
 * Nuxt plugin that injects the API base URL from runtimeConfig into a global
 * so that non-composable code (factory.ts, runtime.ts) can access it without
 * calling useRuntimeConfig() outside of a setup context.
 */
export default defineNuxtPlugin(() => {
  const config = useRuntimeConfig();

  // Expose public runtime config to the global scope so that service-layer
  // modules can read it without depending on Nuxt composables.
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  (globalThis as any).__nuxt_runtimeConfig = {
    public: config.public
  };
});
