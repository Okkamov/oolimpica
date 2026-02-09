import { storeToRefs } from "pinia";
import { useActivityStore } from "~/stores/activity.store";

export function useActivities() {
  const activityStore = useActivityStore();
  const { items, loading, filter } = storeToRefs(activityStore);

  return {
    items,
    loading,
    filter,
    load: activityStore.load,
    setFilter: activityStore.setFilter,
    publish: activityStore.publish,
    deprecate: activityStore.deprecate
  };
}
