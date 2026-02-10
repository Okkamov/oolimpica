<template>
  <div>
    <button data-testid="social-load-feed" @click="$emit('load-feed')">Load feed</button>
    <ul>
      <li v-for="item in feed" :key="item.id">{{ item.title }}</li>
    </ul>
    <button data-testid="social-open-thread" @click="$emit('open-thread')">Open thread</button>
    <p data-testid="social-thread-title">{{ threadTitle }}</p>
    <input :value="messageText" data-testid="social-message" @input="$emit('update:messageText', ($event.target as HTMLInputElement).value)" />
    <button data-testid="social-queue-message" @click="$emit('queue-message')">Queue message</button>
    <button data-testid="social-flush-message" @click="$emit('flush')">Flush queue</button>
    <p data-testid="social-queue-size">Queued: {{ queuedCount }}</p>
  </div>
</template>

<script setup lang="ts">
import type { FeedItem } from "~/services/api/contracts";

defineProps<{
  feed: FeedItem[];
  threadTitle: string;
  messageText: string;
  queuedCount: number;
}>();

defineEmits<{
  "load-feed": [];
  "open-thread": [];
  "queue-message": [];
  flush: [];
  "update:messageText": [value: string];
}>();
</script>
