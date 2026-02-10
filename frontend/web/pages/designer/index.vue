<template>
  <main>
    <h1 data-testid="designer-title">Designer Wizard</h1>
    <DesignerWizard
      :step="designerStore.step"
      :draft="designerStore.draft"
      @update-field="designerStore.setField"
      @save="designerStore.persistDraft"
      @next="designerStore.nextStep"
      @publish="publish"
    />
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
