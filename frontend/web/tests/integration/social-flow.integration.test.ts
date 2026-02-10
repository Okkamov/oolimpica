/**
 * Integration test: Social store + composable + mock API.
 */
import { beforeEach, describe, expect, it } from "vitest";
import { createPinia, setActivePinia } from "pinia";
import { mockBackend } from "~/services/api/mock-backend";
import { useAuthStore } from "~/stores/auth.store";
import { useSocialStore } from "~/stores/social.store";

describe("social flow integration", () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    process.env.NUXT_PUBLIC_API_MODE = "mock";
    mockBackend.reset();
  });

  async function seedAuth() {
    const authStore = useAuthStore();
    await authStore.register("social@test.com", "pass");
  }

  it("loads feed, opens thread, queues and flushes messages", async () => {
    await seedAuth();
    const store = useSocialStore();

    await store.loadFeed();
    expect(store.feed.length).toBeGreaterThan(0);

    await store.openThread("thread-1");
    expect(store.currentThread?.title).toBe("Training tips");

    store.queueMessage("thread-1", "Msg 1");
    store.queueMessage("thread-1", "Msg 2");
    expect(store.queuedMessagesCount()).toBe(2);

    await store.flushMessageQueue();
    expect(store.queuedMessagesCount()).toBe(0);
  });

  it("does not re-fetch feed when already loaded (without force)", async () => {
    await seedAuth();
    const store = useSocialStore();

    await store.loadFeed();
    const feedLength = store.feed.length;

    // Second call without force should keep the same data
    await store.loadFeed(false);
    expect(store.feed.length).toBe(feedLength);
  });
});
