<template>
  <div>
    <p data-testid="designer-step">Step {{ step }}</p>

    <label>
      Name
      <input :value="draft.name" data-testid="designer-name" @input="$emit('update-field', 'name', ($event.target as HTMLInputElement).value)" />
    </label>
    <label>
      Sport
      <input :value="draft.sport" data-testid="designer-sport" @input="$emit('update-field', 'sport', ($event.target as HTMLInputElement).value)" />
    </label>
    <label>
      Rules
      <textarea :value="draft.rules" data-testid="designer-rules" @input="$emit('update-field', 'rules', ($event.target as HTMLTextAreaElement).value)" />
    </label>

    <button data-testid="designer-save" @click="$emit('save')">Save draft</button>
    <button data-testid="designer-next" @click="$emit('next')">Next step</button>
    <button data-testid="designer-publish" @click="$emit('publish')">Publish</button>
  </div>
</template>

<script setup lang="ts">
import type { DesignerDraft } from "~/services/api/contracts";

defineProps<{
  step: number;
  draft: DesignerDraft;
}>();

defineEmits<{
  "update-field": [key: keyof DesignerDraft, value: string];
  save: [];
  next: [];
  publish: [];
}>();
</script>
