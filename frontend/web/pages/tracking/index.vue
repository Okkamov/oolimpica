<template>
  <main>
    <h1 data-testid="tracking-title">Tracking</h1>
    <TrackingControls
      :session-id="trackingStore.session?.id ?? 'no-session'"
      :queued-count="trackingStore.queuedPointsCount()"
      :markers-count="trackingStore.markers.length"
      @start="start"
      @go-offline="goOffline"
      @go-online="goOnline"
      @add-point="addPoint"
      @complete="complete"
    />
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
