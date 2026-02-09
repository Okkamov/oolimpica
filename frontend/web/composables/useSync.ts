import { storeToRefs } from "pinia";
import { useSyncStore } from "~/stores/sync.store";

export function useSync() {
  const syncStore = useSyncStore();
  const { online, lastReplayAt } = storeToRefs(syncStore);

  return {
    online,
    lastReplayAt,
    setOnline: syncStore.setOnline,
    markReplay: syncStore.markReplay
  };
}
