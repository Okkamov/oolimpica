export default defineNuxtConfig({
  devtools: { enabled: true },
  modules: ["@pinia/nuxt"],
  runtimeConfig: {
    public: {
      apiBaseUrl: process.env.NUXT_PUBLIC_API_BASE_URL ?? "http://127.0.0.1:8080",
      apiMode: process.env.NUXT_PUBLIC_API_MODE ?? "mock"
    }
  },
  typescript: {
    strict: true,
    typeCheck: true
  }
});
