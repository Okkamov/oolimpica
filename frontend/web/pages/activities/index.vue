<template>
  <main>
    <h1 data-testid="activities-title">Activities</h1>
    <label>
      Search
      <input v-model="search" data-testid="activities-search" />
    </label>
    <button data-testid="activities-filter" @click="applyFilter">Apply</button>
    <ActivityList
      :items="activityStore.items"
      @publish="publish"
      @deprecate="deprecate"
    />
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
