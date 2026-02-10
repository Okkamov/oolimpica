import { defineStore } from "pinia";
import type { FeedItem, ForumThread, MessagePayload } from "~/services/api/contracts";
import { createSocialApi } from "~/services/api/factory";
import { SyncEngine, type SyncEvent } from "~/services/sync/sync-engine";
import { useAuthStore } from "./auth.store";

type SocialState = {
  feed: FeedItem[];
  currentThread: ForumThread | null;
};

export const useSocialStore = defineStore("social", {
  state: (): SocialState => ({
    feed: [],
    currentThread: null
  }),
  actions: {
    /**
     * Lazily initialised per-store-instance message queue and counter.
     * Avoids module-level singletons that leak across SSR requests.
     */
    /** Ensure per-instance internal state is initialised exactly once. */
    _ensureInit() {
      // eslint-disable-next-line @typescript-eslint/no-explicit-any
      const self = this as any;
      if (!self.__messageQueue) {
        self.__messageQueue = new SyncEngine<MessagePayload>();
        self.__messageCounter = 0;
      }
    },
    _getMessageQueue(): SyncEngine<MessagePayload> {
      this._ensureInit();
      // eslint-disable-next-line @typescript-eslint/no-explicit-any
      return (this as any).__messageQueue as SyncEngine<MessagePayload>;
    },
    _nextMessageId(): string {
      this._ensureInit();
      // eslint-disable-next-line @typescript-eslint/no-explicit-any
      const self = this as any;
      self.__messageCounter += 1;
      return `msg-${Date.now()}-${self.__messageCounter}`;
    },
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
      const id = this._nextMessageId();
      this._getMessageQueue().enqueue({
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
      return this._getMessageQueue().size();
    },
    async flushMessageQueue() {
      const authStore = useAuthStore();
      const api = createSocialApi(() => authStore.accessToken);
      await this._getMessageQueue().replay(async (event: SyncEvent<MessagePayload>) =>
        api.sendMessage(event.payload)
      );
    }
  }
});
