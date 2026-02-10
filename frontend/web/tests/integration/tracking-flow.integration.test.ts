/**
 * Integration test: Tracking store + composable + mock API.
 */
import { beforeEach, describe, expect, it } from "vitest";
import { createPinia, setActivePinia } from "pinia";
import { mockBackend } from "~/services/api/mock-backend";
import { useAuthStore } from "~/stores/auth.store";
import { useTrackingStore } from "~/stores/tracking.store";

describe("tracking flow integration", () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    process.env.NUXT_PUBLIC_API_MODE = "mock";
    mockBackend.reset();
  });

  async function seedAuth() {
    const authStore = useAuthStore();
    await authStore.register("tracker@test.com", "pass");
  }

  it("start → append points → complete full cycle", async () => {
    await seedAuth();
    const store = useTrackingStore();

    await store.start("act-1");
    expect(store.session).toBeTruthy();
    expect(store.session!.status).toBe("active");

    await store.appendPoint({ lat: 1, lng: 2, ts: 1000 });
    await store.appendPoint({ lat: 3, lng: 4, ts: 2000 });
    expect(store.markers).toHaveLength(2);

    await store.complete();
  });

  it("queues points offline then replays them", async () => {
    await seedAuth();
    const store = useTrackingStore();

    await store.start("act-1");
    store.setOffline(true);

    await store.appendPoint({ lat: 10, lng: 20, ts: 3000 });
    await store.appendPoint({ lat: 11, lng: 21, ts: 4000 });
    expect(store.queuedPointsCount()).toBe(2);

    store.setOffline(false);
    await store.replayQueuedPoints();
    expect(store.queuedPointsCount()).toBe(0);
  });
});
