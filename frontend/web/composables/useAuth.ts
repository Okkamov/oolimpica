import { storeToRefs } from "pinia";
import { useAuthStore } from "~/stores/auth.store";

export function useAuth() {
  const authStore = useAuthStore();
  const { user, accessToken, isAuthenticated } = storeToRefs(authStore);

  return {
    user,
    accessToken,
    isAuthenticated,
    register: authStore.register,
    login: authStore.login,
    refreshSession: authStore.refreshSession,
    logout: authStore.clearSession
  };
}
