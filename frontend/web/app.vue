<template>
  <div>
    <span
      data-testid="app-ready"
      :data-hydrated="isHydrated ? 'true' : 'false'"
      hidden
    />
    <NuxtPage />
  </div>
</template>

<script setup lang="ts">
const isHydrated = ref(false);

onMounted(() => {
  isHydrated.value = true;
});
</script>
