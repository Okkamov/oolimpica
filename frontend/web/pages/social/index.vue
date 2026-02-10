<template>
  <main>
    <h1 data-testid="social-title">Social</h1>
    <SocialFeed
      :feed="socialStore.feed"
      :thread-title="socialStore.currentThread?.title ?? 'no-thread'"
      :message-text="message"
      :queued-count="socialStore.queuedMessagesCount()"
      @load-feed="loadFeed"
      @open-thread="openThread"
      @queue-message="queueMessage"
      @flush="flush"
      @update:message-text="message = $event"
    />
  </main>
</template>

<script setup lang="ts">
const socialStore = useSocialStore();
const message = ref("Hello team");

async function loadFeed() {
  await socialStore.loadFeed();
}

async function openThread() {
  await socialStore.openThread("thread-1");
}

function queueMessage() {
  socialStore.queueMessage("thread-1", message.value);
}

async function flush() {
  await socialStore.flushMessageQueue();
}
</script>
