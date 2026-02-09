import { defineStore } from "pinia";
import type { DesignerDraft } from "~/services/api/contracts";
import { createActivitiesApi } from "~/services/api/factory";
import { mockBackend } from "~/services/api/mock-backend";
import { CacheRepo } from "~/services/storage/cache-repo";
import { resolveDesignerConflict } from "~/services/sync/conflict-policy";
import { useAuthStore } from "./auth.store";

const draftRepo = new CacheRepo<DesignerDraft>("designer-draft");

type DesignerState = {
  step: 1 | 2 | 3;
  draft: DesignerDraft;
};

function initialDraft(): DesignerDraft {
  return { name: "", sport: "", rules: "" };
}

export const useDesignerStore = defineStore("designer", {
  state: (): DesignerState => ({
    step: 1,
    draft: initialDraft()
  }),
  getters: {
    canMoveNext: (state) => {
      if (state.step === 1) {
        return state.draft.name.trim().length > 2;
      }
      if (state.step === 2) {
        return state.draft.sport.trim().length > 1;
      }
      return state.draft.rules.trim().length > 3;
    }
  },
  actions: {
    setField<K extends keyof DesignerDraft>(key: K, value: DesignerDraft[K]) {
      this.draft[key] = value;
    },
    nextStep() {
      if (!this.canMoveNext || this.step === 3) {
        return false;
      }
      this.step = (this.step + 1) as 1 | 2 | 3;
      return true;
    },
    previousStep() {
      if (this.step === 1) {
        return;
      }
      this.step = (this.step - 1) as 1 | 2 | 3;
    },
    persistDraft() {
      draftRepo.save(this.draft);
    },
    restoreDraft() {
      const cached = draftRepo.load();
      if (cached) {
        this.draft = cached;
      }
    },
    async syncWithRemote() {
      const remote = await mockBackend.loadDesignerDraft();
      if (!remote) {
        await mockBackend.saveDesignerDraft(this.draft);
        return "saved";
      }

      const decision = resolveDesignerConflict(this.draft, remote);
      if (decision === "use_remote") {
        this.draft = remote;
      } else if (decision === "use_local") {
        await mockBackend.saveDesignerDraft(this.draft);
      } else {
        this.draft.name = `${this.draft.name} (Fork)`;
        await mockBackend.saveDesignerDraft(this.draft);
      }

      return decision;
    },
    toIrPayload() {
      return {
        metadata: {
          name: this.draft.name,
          sport: this.draft.sport
        },
        rules: this.draft.rules
          .split("\n")
          .filter((line: string) => line.trim().length > 0)
      };
    },
    async publish() {
      const authStore = useAuthStore();
      const activitiesApi = createActivitiesApi(() => authStore.accessToken);
      const created = await mockBackend.publishDesignerDraft(this.draft);
      const existing = await activitiesApi.list();
      return { created, existingCount: existing.length };
    }
  }
});
