<template>
  <main>
    <h1 data-testid="app-title">{{ title }}</h1>
    <p>Competition platform web frontend.</p>
    <nav>
      <NuxtLink to="/auth/register">Register</NuxtLink>
      <NuxtLink to="/auth/login">Login</NuxtLink>
      <NuxtLink to="/dashboard">Dashboard</NuxtLink>
    </nav>
  </main>
</template>

<script setup lang="ts">
import { useAppShell } from "~/composables/useAppShell";

const { title } = useAppShell();
</script>
