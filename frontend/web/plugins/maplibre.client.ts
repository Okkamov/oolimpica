/**
 * Client-only MapLibre GL JS plugin.
 *
 * Registers a global `$maplibre` helper that lazily loads MapLibre GL JS
 * on first use.  This keeps the server bundle free of browser-only code.
 *
 * NOTE: MapLibre GL JS is not yet included as a dependency.  Install it with:
 *   npm install maplibre-gl
 */
export default defineNuxtPlugin(() => {
  return {
    provide: {
      maplibre: {
        /**
         * Placeholder — returns null until maplibre-gl is installed.
         * Replace with dynamic import once the dependency is added:
         *   const { Map } = await import("maplibre-gl");
         */
        async createMap(_container: string | HTMLElement, _options?: Record<string, unknown>) {
          console.warn("[maplibre plugin] maplibre-gl is not installed. Run: npm install maplibre-gl");
          return null;
        }
      }
    }
  };
});
