<template>
  <ul>
    <li v-for="item in items" :key="item.id" :data-testid="`activity-${item.id}`">
      <strong>{{ item.title }}</strong> - {{ item.state }}
      <button :data-testid="`publish-${item.id}`" @click="$emit('publish', item.id)">Publish</button>
      <button :data-testid="`deprecate-${item.id}`" @click="$emit('deprecate', item.id)">Deprecate</button>
    </li>
  </ul>
</template>

<script setup lang="ts">
import type { ActivityItem } from "~/services/api/contracts";

defineProps<{
  items: ActivityItem[];
}>();

defineEmits<{
  publish: [id: string];
  deprecate: [id: string];
}>();
</script>
