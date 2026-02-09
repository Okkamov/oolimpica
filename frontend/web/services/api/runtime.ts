export function useMockApiMode(): boolean {
  if (process.env.NUXT_PUBLIC_API_MODE) {
    return process.env.NUXT_PUBLIC_API_MODE === "mock";
  }

  return true;
}
