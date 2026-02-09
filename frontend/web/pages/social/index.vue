<template>
  <main>
    <h1 data-testid="social-title">Social</h1>
    <button data-testid="social-load-feed" @click="loadFeed">Load feed</button>
    <ul><li v-for="item in socialStore.feed" :key="item.id">{{ item.title }}</li></ul>
    <button data-testid="social-open-thread" @click="openThread">Open thread</button>
    <p data-testid="social-thread-title">{{ socialStore.currentThread?.title ?? "no-thread" }}</p>
    <input v-model="message" data-testid="social-message" />
    <button data-testid="social-queue-message" @click="queueMessage">Queue message</button>
    <button data-testid="social-flush-message" @click="flush">Flush queue</button>
    <p data-testid="social-queue-size">Queued: {{ socialStore.queuedMessagesCount() }}</p>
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
