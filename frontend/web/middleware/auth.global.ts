import { canActivateProtectedRoute } from "./auth.guard";
import { useAuthStore } from "~/stores/auth.store";

export default defineNuxtRouteMiddleware((to) => {
  const authStore = useAuthStore();
  const allowed = canActivateProtectedRoute(
    { isAuthenticated: authStore.isAuthenticated },
    to.path
  );

  if (!allowed) {
    return navigateTo("/auth/login");
  }
});
