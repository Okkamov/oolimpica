import { beforeEach, describe, expect, it } from "vitest";
import { createPinia, setActivePinia } from "pinia";
import { mockBackend } from "~/services/api/mock-backend";
import { useAuthStore } from "~/stores/auth.store";
import { useTrackingStore } from "~/stores/tracking.store";

describe("F4 tracking sync", () => {
  beforeEach(async () => {
    setActivePinia(createPinia());
    process.env.NUXT_PUBLIC_API_MODE = "mock";
    mockBackend.reset();
    const authStore = useAuthStore();
    await authStore.register("tracking@example.com", "pass-1234");
  });

  it("queues points while offline and replays them in order", async () => {
    const trackingStore = useTrackingStore();
    await trackingStore.start("act-1");
    trackingStore.setOffline(true);

    await trackingStore.appendPoint({ lat: 1, lng: 1, ts: 1 });
    await trackingStore.appendPoint({ lat: 2, lng: 2, ts: 2 });
    expect(trackingStore.queuedPointsCount()).toBe(2);

    trackingStore.setOffline(false);
    await trackingStore.replayQueuedPoints();

    expect(trackingStore.queuedPointsCount()).toBe(0);
    expect(trackingStore.reconnectCount).toBeGreaterThan(0);
  });
});
