<template>
  <div>
    <button data-testid="tracking-start" @click="$emit('start')">Start</button>
    <button data-testid="tracking-offline" @click="$emit('go-offline')">Go offline</button>
    <button data-testid="tracking-online" @click="$emit('go-online')">Reconnect</button>
    <button data-testid="tracking-point" @click="$emit('add-point')">Add point</button>
    <button data-testid="tracking-complete" @click="$emit('complete')">Complete</button>
    <p data-testid="tracking-session">{{ sessionId }}</p>
    <p data-testid="tracking-queue">Queued: {{ queuedCount }}</p>
    <p data-testid="tracking-markers">Markers: {{ markersCount }}</p>
  </div>
</template>

<script setup lang="ts">
defineProps<{
  sessionId: string;
  queuedCount: number;
  markersCount: number;
}>();

defineEmits<{
  start: [];
  "go-offline": [];
  "go-online": [];
  "add-point": [];
  complete: [];
}>();
</script>
