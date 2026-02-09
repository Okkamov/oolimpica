import { beforeEach, describe, expect, it } from "vitest";
import { createPinia, setActivePinia } from "pinia";
import { mockBackend } from "~/services/api/mock-backend";
import { useAuthStore } from "~/stores/auth.store";
import { useSocialStore } from "~/stores/social.store";

describe("F5 social messaging", () => {
  beforeEach(async () => {
    setActivePinia(createPinia());
    process.env.NUXT_PUBLIC_API_MODE = "mock";
    mockBackend.reset();
    const authStore = useAuthStore();
    await authStore.register("social@example.com", "pass-1234");
  });

  it("caches feed response unless force reloaded", async () => {
    const socialStore = useSocialStore();
    await socialStore.loadFeed();
    const initial = socialStore.feed;

    await socialStore.loadFeed();

    expect(socialStore.feed).toBe(initial);
  });

  it("flushes queued messages on reconnect", async () => {
    const socialStore = useSocialStore();
    socialStore.queueMessage("thread-1", "hello");
    socialStore.queueMessage("thread-1", "world");

    expect(socialStore.queuedMessagesCount()).toBe(2);
    await socialStore.flushMessageQueue();
    expect(socialStore.queuedMessagesCount()).toBe(0);
  });
});
