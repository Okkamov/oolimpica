import { describe, expect, it } from "vitest";
import { mapApiError } from "../../../services/api/client";

describe("F0 RED: api error mapper baseline", () => {
  it("maps backend unauthorized error payload to login message", () => {
    const message = mapApiError({
      status: 401,
      payload: { error: "TokenExpired" }
    });
    // RED: mapper is currently stubbed, so this should fail.
    expect(message).toBe("Your session has expired. Please sign in again.");
  });
});
