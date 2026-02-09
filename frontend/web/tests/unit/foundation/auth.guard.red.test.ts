import { describe, expect, it } from "vitest";
import { canActivateProtectedRoute } from "../../../middleware/auth.guard";

describe("F0 RED: auth guard baseline", () => {
  it("blocks anonymous access to protected dashboard route", () => {
    const canActivate = canActivateProtectedRoute(
      { isAuthenticated: false },
      "/dashboard"
    );
    // RED: currently guard allows all routes, so this should fail.
    expect(canActivate).toBe(false);
  });
});
