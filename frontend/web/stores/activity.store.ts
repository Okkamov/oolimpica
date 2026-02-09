import { defineStore } from "pinia";
import type { ActivityItem } from "~/services/api/contracts";
import { createActivitiesApi } from "~/services/api/factory";
import { useAuthStore } from "./auth.store";

type ActivityFilter = {
  state?: string;
  search?: string;
};

type ActivityState = {
  items: ActivityItem[];
  filter: ActivityFilter;
  loading: boolean;
};

export const useActivityStore = defineStore("activity", {
  state: (): ActivityState => ({
    items: [],
    filter: {},
    loading: false
  }),
  actions: {
    async load() {
      this.loading = true;
      try {
        const authStore = useAuthStore();
        const api = createActivitiesApi(() => authStore.accessToken);
        this.items = await api.list(this.filter);
      } finally {
        this.loading = false;
      }
    },
    setFilter(filter: ActivityFilter) {
      this.filter = { ...filter };
    },
    async publish(activityId: string) {
      const authStore = useAuthStore();
      const api = createActivitiesApi(() => authStore.accessToken);
      const updated = await api.publish(activityId);
      this.items = this.items.map((item: ActivityItem) =>
        item.id === activityId ? updated : item
      );
    },
    async deprecate(activityId: string) {
      const authStore = useAuthStore();
      const api = createActivitiesApi(() => authStore.accessToken);
      const updated = await api.deprecate(activityId);
      this.items = this.items.map((item: ActivityItem) =>
        item.id === activityId ? updated : item
      );
    }
  }
});
