<template>
  <main>
    <h1>Create account</h1>
    <AuthForm
      v-model:email="email"
      v-model:password="password"
      :error-message="errorMessage"
      test-id-prefix="register"
      @submit="submit"
    >
      <template #submit-label>Register</template>
    </AuthForm>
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
