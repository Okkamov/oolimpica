import { storeToRefs } from "pinia";
import { useDesignerStore } from "~/stores/designer.store";

export function useDesigner() {
  const designerStore = useDesignerStore();
  const { step, draft, canMoveNext } = storeToRefs(designerStore);

  return {
    step,
    draft,
    canMoveNext,
    setField: designerStore.setField,
    nextStep: designerStore.nextStep,
    previousStep: designerStore.previousStep,
    persistDraft: designerStore.persistDraft,
    restoreDraft: designerStore.restoreDraft,
    syncWithRemote: designerStore.syncWithRemote,
    toIrPayload: designerStore.toIrPayload,
    publish: designerStore.publish
  };
}
