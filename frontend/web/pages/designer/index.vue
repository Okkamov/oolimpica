<template>
  <main>
    <h1 data-testid="designer-title">Designer Wizard</h1>
    <p data-testid="designer-step">Step {{ designerStore.step }}</p>

    <label>
      Name
      <input v-model="designerStore.draft.name" data-testid="designer-name" />
    </label>
    <label>
      Sport
      <input v-model="designerStore.draft.sport" data-testid="designer-sport" />
    </label>
    <label>
      Rules
      <textarea v-model="designerStore.draft.rules" data-testid="designer-rules" />
    </label>

    <button data-testid="designer-save" @click="designerStore.persistDraft">Save draft</button>
    <button data-testid="designer-next" @click="designerStore.nextStep">Next step</button>
    <button data-testid="designer-publish" @click="publish">Publish</button>
    <p data-testid="designer-result">{{ resultText }}</p>
  </main>
</template>

<script setup lang="ts">
const designerStore = useDesignerStore();
const resultText = ref("");

designerStore.restoreDraft();

async function publish() {
  const result = await designerStore.publish();
  resultText.value = `Published ${result.created.title}`;
}
</script>
