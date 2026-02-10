/**
 * Integration test: Auth store + useAuth composable + mock API.
 * Verifies the full auth flow from composable through store to mock backend.
 */
import { beforeEach, describe, expect, it } from "vitest";
import { createPinia, setActivePinia } from "pinia";
import { mockBackend } from "~/services/api/mock-backend";
import { useAuthStore } from "~/stores/auth.store";
import { useAuth } from "~/composables/useAuth";

describe("auth flow integration", () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    process.env.NUXT_PUBLIC_API_MODE = "mock";
    mockBackend.reset();
  });

  it("register → login → refresh round-trip", async () => {
    const auth = useAuth();

    // Register
    await auth.register("int@test.com", "p@ss123");
    expect(auth.isAuthenticated.value).toBe(true);
    expect(auth.user.value?.email).toBe("int@test.com");

    // Logout
    auth.logout();
    expect(auth.isAuthenticated.value).toBe(false);

    // Login
    await auth.login("int@test.com", "p@ss123");
    expect(auth.isAuthenticated.value).toBe(true);

    // Refresh
    const tokenBefore = auth.accessToken.value;
    await auth.refreshSession();
    expect(auth.accessToken.value).toBe(tokenBefore);
    expect(auth.isAuthenticated.value).toBe(true);
  });

  it("login with wrong password throws", async () => {
    const authStore = useAuthStore();
    await authStore.register("user@test.com", "correct");

    authStore.clearSession();
    await expect(authStore.login("user@test.com", "wrong")).rejects.toThrow("Invalid credentials");
  });
});
