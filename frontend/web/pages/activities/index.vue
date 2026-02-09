<template>
  <main>
    <h1 data-testid="activities-title">Activities</h1>
    <label>
      Search
      <input v-model="search" data-testid="activities-search" />
    </label>
    <button data-testid="activities-filter" @click="applyFilter">Apply</button>
    <ul>
      <li v-for="item in activityStore.items" :key="item.id" :data-testid="`activity-${item.id}`">
        <strong>{{ item.title }}</strong> - {{ item.state }}
        <button :data-testid="`publish-${item.id}`" @click="publish(item.id)">Publish</button>
        <button :data-testid="`deprecate-${item.id}`" @click="deprecate(item.id)">Deprecate</button>
      </li>
    </ul>
  </main>
</template>

<script setup lang="ts">
const activityStore = useActivityStore();
const search = ref("");

await activityStore.load();

async function applyFilter() {
  activityStore.setFilter({ search: search.value });
  await activityStore.load();
}

async function publish(id: string) {
  await activityStore.publish(id);
}

async function deprecate(id: string) {
  await activityStore.deprecate(id);
}
</script>
