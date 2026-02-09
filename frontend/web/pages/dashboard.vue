<template>
  <main>
    <h1 data-testid="dashboard-title">Dashboard</h1>
    <p v-if="authStore.user">Signed in as {{ authStore.user.email }}</p>
    <nav>
      <NuxtLink to="/activities">Activities</NuxtLink>
      <NuxtLink to="/designer">Designer</NuxtLink>
      <NuxtLink to="/tracking">Tracking</NuxtLink>
      <NuxtLink to="/social">Social</NuxtLink>
    </nav>
  </main>
</template>

<script setup lang="ts">
import { useAuthStore } from "~/stores/auth.store";

const authStore = useAuthStore();
</script>
