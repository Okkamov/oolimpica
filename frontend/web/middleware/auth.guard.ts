export type AuthSnapshot = {
  isAuthenticated: boolean;
};

const PROTECTED_PREFIXES = [
  "/dashboard",
  "/activities",
  "/designer",
  "/tracking",
  "/social"
];

export function canActivateProtectedRoute(
  auth: AuthSnapshot,
  targetPath: string
): boolean {
  const isProtected = PROTECTED_PREFIXES.some((prefix) =>
    targetPath === prefix || targetPath.startsWith(`${prefix}/`)
  );

  if (!isProtected) {
    return true;
  }

  return auth.isAuthenticated;
}
