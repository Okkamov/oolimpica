import { defineStore } from "pinia";
import type { TrackingPoint, TrackingSession } from "~/services/api/contracts";
import { createTrackingApi } from "~/services/api/factory";
import { SyncEngine, type SyncEvent } from "~/services/sync/sync-engine";
import { WsClient } from "~/services/realtime/ws-client";
import { useAuthStore } from "./auth.store";

type TrackingState = {
  session: TrackingSession | null;
  markers: TrackingPoint[];
  offline: boolean;
  reconnectCount: number;
  queuedPoints: number;
};

const pointSync = new SyncEngine<{
  sessionId: string;
  point: TrackingPoint;
}>();
const wsClient = new WsClient();

export const useTrackingStore = defineStore("tracking", {
  state: (): TrackingState => ({
    session: null,
    markers: [],
    offline: false,
    reconnectCount: 0,
    queuedPoints: 0
  }),
  actions: {
    async start(activityId: string) {
      const authStore = useAuthStore();
      const api = createTrackingApi(() => authStore.accessToken);
      this.session = await api.startSession(activityId);
      this.queuedPoints = 0;
      wsClient.connect();
    },
    setOffline(flag: boolean) {
      this.offline = flag;
      if (flag) {
        wsClient.disconnect();
      } else {
        this.reconnectCount = wsClient.reconnect();
      }
    },
    async appendPoint(point: TrackingPoint) {
      if (!this.session) {
        throw new Error("No active tracking session");
      }

      this.markers.push(point);
      if (this.offline) {
        pointSync.enqueue({
          id: `${this.session.id}-${point.ts}`,
          type: "tracking.point",
          payload: { sessionId: this.session.id, point }
        });
        this.queuedPoints = pointSync.size();
        return;
      }

      const authStore = useAuthStore();
      const api = createTrackingApi(() => authStore.accessToken);
      await api.ingestPoints(this.session.id, [point]);
    },
    async replayQueuedPoints() {
      const authStore = useAuthStore();
      const api = createTrackingApi(() => authStore.accessToken);
      await pointSync.replay(async (event: SyncEvent<{ sessionId: string; point: TrackingPoint }>) => {
        await api.ingestPoints(event.payload.sessionId, [event.payload.point]);
      });
      this.queuedPoints = pointSync.size();
    },
    queuedPointsCount() {
      return this.queuedPoints;
    },
    async complete() {
      if (!this.session) {
        return;
      }

      const authStore = useAuthStore();
      const api = createTrackingApi(() => authStore.accessToken);
      await api.completeSession(this.session.id);
    }
  }
});
