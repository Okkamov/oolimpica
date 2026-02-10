/**
 * Integration test: Designer store + useDesigner composable + mock API.
 */
import { beforeEach, describe, expect, it } from "vitest";
import { createPinia, setActivePinia } from "pinia";
import { mockBackend } from "~/services/api/mock-backend";
import { useAuthStore } from "~/stores/auth.store";
import { useDesignerStore } from "~/stores/designer.store";

describe("designer flow integration", () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    process.env.NUXT_PUBLIC_API_MODE = "mock";
    mockBackend.reset();
  });

  async function seedAuth() {
    const authStore = useAuthStore();
    await authStore.register("designer@test.com", "pass");
  }

  it("fills wizard, syncs remote, and publishes through API layer", async () => {
    await seedAuth();
    const store = useDesignerStore();

    store.setField("name", "Mountain Trail");
    store.setField("sport", "hiking");
    store.setField("rules", "Stay on the trail");

    // Sync with remote — first time saves
    const syncResult = await store.syncWithRemote();
    expect(syncResult).toBe("saved");

    // Publish through API layer
    const result = await store.publish();
    expect(result.created.title).toBe("Mountain Trail");
    expect(result.existingCount).toBeGreaterThan(0);
  });

  it("wizard step navigation respects validation", () => {
    const store = useDesignerStore();
    expect(store.step).toBe(1);

    // Cannot advance without filling name
    expect(store.nextStep()).toBe(false);

    store.setField("name", "Trail");
    expect(store.nextStep()).toBe(true);
    expect(store.step).toBe(2);

    store.previousStep();
    expect(store.step).toBe(1);
  });
});
