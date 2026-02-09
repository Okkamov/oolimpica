import { storeToRefs } from "pinia";
import { useSocialStore } from "~/stores/social.store";

export function useSocial() {
  const socialStore = useSocialStore();
  const { feed, currentThread } = storeToRefs(socialStore);

  return {
    feed,
    currentThread,
    loadFeed: socialStore.loadFeed,
    openThread: socialStore.openThread,
    queueMessage: socialStore.queueMessage,
    queuedMessagesCount: socialStore.queuedMessagesCount,
    flushMessageQueue: socialStore.flushMessageQueue
  };
}
