import { describe, expect, it } from "vitest";
import { canActivateProtectedRoute } from "~/middleware/auth.guard";

describe("auth guard", () => {
  it("blocks anonymous access to protected dashboard route", () => {
    const canActivate = canActivateProtectedRoute(
      { isAuthenticated: false },
      "/dashboard"
    );
    expect(canActivate).toBe(false);
  });
});
