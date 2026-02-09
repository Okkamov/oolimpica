import type { ApiClient } from "./client";
import type { TrackingPoint, TrackingSession } from "./contracts";
import { mockBackend } from "./mock-backend";
import { useMockApiMode } from "./runtime";

export class TrackingApi {
  constructor(private readonly client: ApiClient) {}

  async startSession(activityId: string): Promise<TrackingSession> {
    if (useMockApiMode()) {
      return mockBackend.startTrackingSession(activityId);
    }

    return this.client.request<TrackingSession>("/tracking/sessions/start", {
      method: "POST",
      bodyJson: { activityId }
    });
  }

  async ingestPoints(sessionId: string, points: TrackingPoint[]): Promise<void> {
    if (useMockApiMode()) {
      await mockBackend.ingestTrackingPoints(sessionId, points);
      return;
    }

    await this.client.request<void>(`/tracking/sessions/${sessionId}/points`, {
      method: "POST",
      bodyJson: { points }
    });
  }

  async completeSession(sessionId: string): Promise<void> {
    if (useMockApiMode()) {
      await mockBackend.completeTrackingSession(sessionId);
      return;
    }

    await this.client.request<void>(`/tracking/sessions/${sessionId}/complete`, {
      method: "POST"
    });
  }
}
