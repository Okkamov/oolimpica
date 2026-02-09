import { storeToRefs } from "pinia";
import { useTrackingStore } from "~/stores/tracking.store";

export function useTracking() {
  const trackingStore = useTrackingStore();
  const { session, markers, offline, reconnectCount } = storeToRefs(trackingStore);

  return {
    session,
    markers,
    offline,
    reconnectCount,
    start: trackingStore.start,
    setOffline: trackingStore.setOffline,
    appendPoint: trackingStore.appendPoint,
    replayQueuedPoints: trackingStore.replayQueuedPoints,
    queuedPointsCount: trackingStore.queuedPointsCount,
    complete: trackingStore.complete
  };
}
