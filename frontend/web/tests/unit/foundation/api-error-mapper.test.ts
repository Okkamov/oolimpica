import { describe, expect, it } from "vitest";
import { mapApiError } from "~/services/api/client";

describe("api error mapper", () => {
  it("maps backend unauthorized error payload to login message", () => {
    const message = mapApiError({
      status: 401,
      payload: { error: "TokenExpired" }
    });
    expect(message).toBe("Your session has expired. Please sign in again.");
  });
});
