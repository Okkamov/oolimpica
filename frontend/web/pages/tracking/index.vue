<template>
  <main>
    <h1 data-testid="tracking-title">Tracking</h1>
    <button data-testid="tracking-start" @click="start">Start</button>
    <button data-testid="tracking-offline" @click="goOffline">Go offline</button>
    <button data-testid="tracking-online" @click="goOnline">Reconnect</button>
    <button data-testid="tracking-point" @click="addPoint">Add point</button>
    <button data-testid="tracking-complete" @click="complete">Complete</button>
    <p data-testid="tracking-session">{{ trackingStore.session?.id ?? "no-session" }}</p>
    <p data-testid="tracking-queue">Queued: {{ trackingStore.queuedPointsCount() }}</p>
    <p data-testid="tracking-markers">Markers: {{ trackingStore.markers.length }}</p>
  </main>
</template>

<script setup lang="ts">
const trackingStore = useTrackingStore();

async function start() {
  await trackingStore.start("act-1");
}

function goOffline() {
  trackingStore.setOffline(true);
}

async function goOnline() {
  trackingStore.setOffline(false);
  await trackingStore.replayQueuedPoints();
}

async function addPoint() {
  await trackingStore.appendPoint({
    lat: 40.1,
    lng: 20.2,
    ts: Date.now()
  });
}

async function complete() {
  await trackingStore.complete();
}
</script>
