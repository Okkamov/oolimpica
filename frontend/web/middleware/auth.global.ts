import { canActivateProtectedRoute } from "./auth.guard";

export default defineNuxtRouteMiddleware((to) => {
  // TODO(F0->F2): connect with auth store.
  const allowed = canActivateProtectedRoute(
    { isAuthenticated: false },
    to.path
  );

  if (!allowed) {
    return navigateTo("/auth/login");
  }
});
