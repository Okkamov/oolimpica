import { defineConfig } from "vitest/config";
import { fileURLToPath } from "node:url";
import vue from "@vitejs/plugin-vue";

export default defineConfig({
  plugins: [vue()],
  resolve: {
    alias: {
      "~": fileURLToPath(new URL(".", import.meta.url))
    }
  },
  test: {
    include: ["tests/**/*.test.ts"],
    environment: "node",
    environmentMatchGlobs: [["tests/component/**/*.test.ts", "happy-dom"]],
    coverage: {
      provider: "v8",
      reporter: ["text", "html"],
      all: false,
      exclude: [
        "tests/**",
        "**/*.vue",
        "nuxt.config.ts",
        "playwright.config.ts",
        "composables/**",
        "middleware/auth.global.ts"
      ],
      thresholds: {
        lines: 80,
        statements: 80,
        branches: 75,
        functions: 80
      }
    }
  }
});
