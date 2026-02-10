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

export const useTrackingStore = defineStore("tracking", {
  state: (): TrackingState => ({
    session: null,
    markers: [],
    offline: false,
    reconnectCount: 0,
    queuedPoints: 0
  }),
  actions: {
    /**
     * Lazily initialised per-store-instance sync engine and WS client.
     * Avoids module-level singletons that leak across SSR requests.
     */
    _getSyncEngine(): SyncEngine<{ sessionId: string; point: TrackingPoint }> {
      // eslint-disable-next-line @typescript-eslint/no-explicit-any
      const self = this as any;
      if (!self.__pointSync) {
        self.__pointSync = new SyncEngine<{ sessionId: string; point: TrackingPoint }>();
      }
      return self.__pointSync as SyncEngine<{ sessionId: string; point: TrackingPoint }>;
    },
    _getWsClient(): WsClient {
      // eslint-disable-next-line @typescript-eslint/no-explicit-any
      const self = this as any;
      if (!self.__wsClient) {
        self.__wsClient = new WsClient();
      }
      return self.__wsClient as WsClient;
    },
    async start(activityId: string) {
      const authStore = useAuthStore();
      const api = createTrackingApi(() => authStore.accessToken);
      this.session = await api.startSession(activityId);
      this.queuedPoints = 0;
      this._getWsClient().connect();
    },
    setOffline(flag: boolean) {
      this.offline = flag;
      const ws = this._getWsClient();
      if (flag) {
        ws.disconnect();
      } else {
        this.reconnectCount = ws.reconnect();
      }
    },
    async appendPoint(point: TrackingPoint) {
      if (!this.session) {
        throw new Error("No active tracking session");
      }

      this.markers.push(point);
      if (this.offline) {
        const sync = this._getSyncEngine();
        sync.enqueue({
          id: `${this.session.id}-${point.ts}`,
          type: "tracking.point",
          payload: { sessionId: this.session.id, point }
        });
        this.queuedPoints = sync.size();
        return;
      }

      const authStore = useAuthStore();
      const api = createTrackingApi(() => authStore.accessToken);
      await api.ingestPoints(this.session.id, [point]);
    },
    async replayQueuedPoints() {
      const authStore = useAuthStore();
      const api = createTrackingApi(() => authStore.accessToken);
      const sync = this._getSyncEngine();
      await sync.replay(async (event: SyncEvent<{ sessionId: string; point: TrackingPoint }>) => {
        await api.ingestPoints(event.payload.sessionId, [event.payload.point]);
      });
      this.queuedPoints = sync.size();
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
