export type AuthSnapshot = {
  isAuthenticated: boolean;
};

export function canActivateProtectedRoute(
  auth: AuthSnapshot,
  targetPath: string
): boolean {
  void auth;
  void targetPath;
  // TODO(F0->F2): enforce route protection rules.
  return true;
}
