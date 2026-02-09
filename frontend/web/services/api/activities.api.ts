import type { ApiClient } from "./client";
import type { ActivityItem } from "./contracts";
import { mockBackend } from "./mock-backend";
import { useMockApiMode } from "./runtime";

export class ActivitiesApi {
  constructor(private readonly client: ApiClient) {}

  async list(filter?: { state?: string; search?: string }): Promise<ActivityItem[]> {
    if (useMockApiMode()) {
      return mockBackend.listActivities(filter);
    }

    return this.client.request<ActivityItem[]>("/activities", {
      method: "GET"
    });
  }

  async publish(activityId: string): Promise<ActivityItem> {
    if (useMockApiMode()) {
      return mockBackend.transitionActivity(activityId, "publish");
    }

    return this.client.request<ActivityItem>(`/activities/${activityId}/publish`, {
      method: "POST"
    });
  }

  async deprecate(activityId: string): Promise<ActivityItem> {
    if (useMockApiMode()) {
      return mockBackend.transitionActivity(activityId, "deprecate");
    }

    return this.client.request<ActivityItem>(`/activities/${activityId}/deprecate`, {
      method: "POST"
    });
  }
}
