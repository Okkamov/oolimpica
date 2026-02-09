import { beforeEach, describe, expect, it } from "vitest";
import { createPinia, setActivePinia } from "pinia";
import { mockBackend } from "~/services/api/mock-backend";
import { useActivityStore } from "~/stores/activity.store";
import { useAuthStore } from "~/stores/auth.store";

describe("F2 activity transitions", () => {
  beforeEach(async () => {
    setActivePinia(createPinia());
    process.env.NUXT_PUBLIC_API_MODE = "mock";
    mockBackend.reset();
    const authStore = useAuthStore();
    await authStore.register("activity@example.com", "pass-1234");
  });

  it("filters the activity list by search term", async () => {
    const activityStore = useActivityStore();
    activityStore.setFilter({ search: "Ride" });
    await activityStore.load();

    expect(activityStore.items).toHaveLength(1);
    expect(activityStore.items[0]?.title).toContain("Ride");
  });

  it("publishes a draft activity", async () => {
    const activityStore = useActivityStore();
    await activityStore.load();

    await activityStore.publish("act-1");

    expect(activityStore.items.find((item) => item.id === "act-1")?.state).toBe("published");
  });
});
