<template>
  <form @submit.prevent="$emit('submit')">
    <label>
      Email
      <input
        :value="email"
        :data-testid="`${testIdPrefix}-email`"
        type="email"
        required
        @input="$emit('update:email', ($event.target as HTMLInputElement).value)"
      />
    </label>
    <label>
      Password
      <input
        :value="password"
        :data-testid="`${testIdPrefix}-password`"
        type="password"
        required
        @input="$emit('update:password', ($event.target as HTMLInputElement).value)"
      />
    </label>
    <button :data-testid="`${testIdPrefix}-submit`" type="submit">
      <slot name="submit-label">Submit</slot>
    </button>
    <p v-if="errorMessage" :data-testid="`${testIdPrefix}-error`">{{ errorMessage }}</p>
  </form>
</template>

<script setup lang="ts">
defineProps<{
  email: string;
  password: string;
  errorMessage?: string;
  testIdPrefix: string;
}>();

defineEmits<{
  submit: [];
  "update:email": [value: string];
  "update:password": [value: string];
}>();
</script>
