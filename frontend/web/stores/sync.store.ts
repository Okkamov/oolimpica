import { defineStore } from "pinia";

type SyncState = {
  online: boolean;
  lastReplayAt: number | null;
};

export const useSyncStore = defineStore("sync", {
  state: (): SyncState => ({
    online: true,
    lastReplayAt: null
  }),
  actions: {
    setOnline(value: boolean) {
      this.online = value;
    },
    markReplay() {
      this.lastReplayAt = Date.now();
    }
  }
});
