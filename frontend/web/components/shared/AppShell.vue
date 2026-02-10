<template>
  <div data-testid="app-shell">
    <header data-testid="app-header">
      <h1>{{ title }}</h1>
    </header>
    <slot />
  </div>
</template>

<script setup lang="ts">
const { title } = useAppShell();
</script>
