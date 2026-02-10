import { defineStore } from "pinia";
import type { DesignerDraft } from "~/services/api/contracts";
import { createActivitiesApi, createDesignerApi } from "~/services/api/factory";
import { CacheRepo } from "~/services/storage/cache-repo";
import { resolveDesignerConflict } from "~/services/sync/conflict-policy";
import { useAuthStore } from "./auth.store";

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
    /** Lazy per-instance cache repo (avoids module-level singleton). */
    _getDraftRepo(): CacheRepo<DesignerDraft> {
      // eslint-disable-next-line @typescript-eslint/no-explicit-any
      const self = this as any;
      if (!self.__draftRepo) {
        self.__draftRepo = new CacheRepo<DesignerDraft>("designer-draft");
      }
      return self.__draftRepo as CacheRepo<DesignerDraft>;
    },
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
      this._getDraftRepo().save(this.draft);
    },
    restoreDraft() {
      const cached = this._getDraftRepo().load();
      if (cached) {
        this.draft = cached;
      }
    },
    async syncWithRemote() {
      const authStore = useAuthStore();
      const designerApi = createDesignerApi(() => authStore.accessToken);

      const remote = await designerApi.loadDraft();
      if (!remote) {
        await designerApi.saveDraft(this.draft);
        return "saved";
      }

      const decision = resolveDesignerConflict(this.draft, remote);
      if (decision === "use_remote") {
        this.draft = remote;
      } else if (decision === "use_local") {
        await designerApi.saveDraft(this.draft);
      } else {
        this.draft.name = `${this.draft.name} (Fork)`;
        await designerApi.saveDraft(this.draft);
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
      const designerApi = createDesignerApi(() => authStore.accessToken);
      const activitiesApi = createActivitiesApi(() => authStore.accessToken);

      const created = await designerApi.publish(this.draft);
      const existing = await activitiesApi.list();
      return { created, existingCount: existing.length };
    }
  }
});
