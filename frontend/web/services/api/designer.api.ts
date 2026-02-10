import type { ApiClient } from "./client";
import type { ActivityItem, DesignerDraft } from "./contracts";
import { mockBackend } from "./mock-backend";
import { useMockApiMode } from "./runtime";

export class DesignerApi {
  constructor(private readonly client: ApiClient) {}

  async loadDraft(): Promise<DesignerDraft | null> {
    if (useMockApiMode()) {
      return mockBackend.loadDesignerDraft();
    }
    return this.client.request<DesignerDraft | null>("/designer/draft", { method: "GET" });
  }

  async saveDraft(draft: DesignerDraft): Promise<void> {
    if (useMockApiMode()) {
      await mockBackend.saveDesignerDraft(draft);
      return;
    }
    await this.client.request<void>("/designer/draft", {
      method: "PUT",
      bodyJson: draft
    });
  }

  async publish(draft: DesignerDraft): Promise<ActivityItem> {
    if (useMockApiMode()) {
      return mockBackend.publishDesignerDraft(draft);
    }
    return this.client.request<ActivityItem>("/designer/publish", {
      method: "POST",
      bodyJson: draft
    });
  }
}
