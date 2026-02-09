import { defineStore } from "pinia";
import type { FeedItem, ForumThread, MessagePayload } from "~/services/api/contracts";
import { createSocialApi } from "~/services/api/factory";
import { SyncEngine, type SyncEvent } from "~/services/sync/sync-engine";
import { useAuthStore } from "./auth.store";

type SocialState = {
  feed: FeedItem[];
  currentThread: ForumThread | null;
};

const messageQueue = new SyncEngine<MessagePayload>();
let messageCounter = 0;

export const useSocialStore = defineStore("social", {
  state: (): SocialState => ({
    feed: [],
    currentThread: null
  }),
  actions: {
    async loadFeed(force = false) {
      if (this.feed.length > 0 && !force) {
        return;
      }
      const authStore = useAuthStore();
      const api = createSocialApi(() => authStore.accessToken);
      this.feed = await api.getFeed();
    },
    async openThread(threadId: string) {
      const authStore = useAuthStore();
      const api = createSocialApi(() => authStore.accessToken);
      this.currentThread = await api.getThread(threadId);
    },
    queueMessage(threadId: string, text: string) {
      messageCounter += 1;
      const id = `msg-${Date.now()}-${messageCounter}`;
      messageQueue.enqueue({
        id,
        type: "message.send",
        payload: {
          id,
          threadId,
          text
        }
      });
    },
    queuedMessagesCount() {
      return messageQueue.size();
    },
    async flushMessageQueue() {
      const authStore = useAuthStore();
      const api = createSocialApi(() => authStore.accessToken);
      await messageQueue.replay(async (event: SyncEvent<MessagePayload>) =>
        api.sendMessage(event.payload)
      );
    }
  }
});
