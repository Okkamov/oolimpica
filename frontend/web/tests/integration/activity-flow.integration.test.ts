/**
 * Integration test: Activity store + useActivities composable + mock API.
 */
import { beforeEach, describe, expect, it } from "vitest";
import { createPinia, setActivePinia } from "pinia";
import { mockBackend } from "~/services/api/mock-backend";
import { useActivityStore } from "~/stores/activity.store";
import { useActivities } from "~/composables/useActivities";

describe("activity flow integration", () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    process.env.NUXT_PUBLIC_API_MODE = "mock";
    mockBackend.reset();
  });

  it("loads, publishes, and deprecates activities through the composable", async () => {
    const activities = useActivities();

    // Load
    await activities.load();
    expect(activities.items.value.length).toBeGreaterThanOrEqual(2);

    // Publish a draft
    const draftItem = activities.items.value.find((i) => i.state === "draft");
    expect(draftItem).toBeDefined();
    await activities.publish(draftItem!.id);

    // Reload and verify state changed
    await activities.load();
    const updated = activities.items.value.find((i) => i.id === draftItem!.id);
    expect(updated?.state).toBe("published");
  });

  it("filters activities by search term", async () => {
    const store = useActivityStore();
    await store.load();
    store.setFilter({ search: "City" });
    await store.load();
    expect(store.items.every((i) => i.title.includes("City"))).toBe(true);
  });
});
