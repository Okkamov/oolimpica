import type { ApiClient } from "./client";
import type { FeedItem, ForumThread, MessagePayload } from "./contracts";
import { mockBackend } from "./mock-backend";
import { useMockApiMode } from "./runtime";

export class SocialApi {
  constructor(private readonly client: ApiClient) {}

  async getFeed(): Promise<FeedItem[]> {
    if (useMockApiMode()) {
      return mockBackend.getFeed();
    }

    return this.client.request<FeedItem[]>("/feed", { method: "GET" });
  }

  async getThread(threadId: string): Promise<ForumThread | null> {
    if (useMockApiMode()) {
      return mockBackend.getForumThread(threadId);
    }

    return this.client.request<ForumThread>(`/forum/threads/${threadId}`, { method: "GET" });
  }

  async sendMessage(payload: MessagePayload): Promise<void> {
    if (useMockApiMode()) {
      await mockBackend.sendMessage(payload);
      return;
    }

    await this.client.request<void>("/messaging/send", {
      method: "POST",
      bodyJson: payload
    });
  }
}
