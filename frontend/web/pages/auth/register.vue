<template>
  <main>
    <h1>Create account</h1>
    <form @submit.prevent="submit">
      <label>
        Email
        <input v-model="email" data-testid="register-email" type="email" required />
      </label>
      <label>
        Password
        <input v-model="password" data-testid="register-password" type="password" required />
      </label>
      <button data-testid="register-submit" type="submit">Register</button>
    </form>
    <p v-if="errorMessage" data-testid="register-error">{{ errorMessage }}</p>
  </main>
</template>

<script setup lang="ts">
const auth = useAuth();
const email = ref("");
const password = ref("");
const errorMessage = ref("");

async function submit() {
  try {
    await auth.register(email.value, password.value);
    await navigateTo("/dashboard");
  } catch (error) {
    errorMessage.value = error instanceof Error ? error.message : "Registration failed";
  }
}
</script>
