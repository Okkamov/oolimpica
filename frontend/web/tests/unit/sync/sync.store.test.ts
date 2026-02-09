import { beforeEach, describe, expect, it } from "vitest";
import { createPinia, setActivePinia } from "pinia";
import { useSyncStore } from "~/stores/sync.store";

describe("sync store", () => {
  beforeEach(() => {
    setActivePinia(createPinia());
  });

  it("tracks online state and replay timestamps", () => {
    const syncStore = useSyncStore();
    expect(syncStore.online).toBe(true);

    syncStore.setOnline(false);
    expect(syncStore.online).toBe(false);

    syncStore.markReplay();
    expect(syncStore.lastReplayAt).not.toBeNull();
  });
});
