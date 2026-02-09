<template>
  <main>
    <h1 data-testid="app-title">{{ title }}</h1>
    <p>Wave F0 scaffold in progress.</p>
  </main>
</template>

<script setup lang="ts">
import { useAppShell } from "~/composables/useAppShell";

const { title } = useAppShell();
</script>
