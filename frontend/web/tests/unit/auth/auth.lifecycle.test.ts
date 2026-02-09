import { beforeEach, describe, expect, it } from "vitest";
import { createPinia, setActivePinia } from "pinia";
import { mockBackend } from "~/services/api/mock-backend";
import { useAuthStore } from "~/stores/auth.store";

describe("F2 auth lifecycle", () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    process.env.NUXT_PUBLIC_API_MODE = "mock";
    mockBackend.reset();
  });

  it("registers and marks the user as authenticated", async () => {
    const authStore = useAuthStore();
    await authStore.register("tester@example.com", "pass-1234");

    expect(authStore.isAuthenticated).toBe(true);
    expect(authStore.user?.email).toBe("tester@example.com");
  });

  it("refreshes an existing session token", async () => {
    const authStore = useAuthStore();
    await authStore.register("refresh@example.com", "pass-1234");
    const previousToken = authStore.accessToken;

    await authStore.refreshSession();

    expect(authStore.accessToken).toBe(previousToken);
    expect(authStore.isAuthenticated).toBe(true);
  });
});
