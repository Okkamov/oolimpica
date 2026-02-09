import { describe, expect, it } from "vitest";
import { mockBackend } from "~/services/api/mock-backend";

describe("backend dto contract snapshots", () => {
  it("auth register response matches expected shape", async () => {
    mockBackend.reset();
    const response = await mockBackend.register("contract-auth@example.com", "pass-1234");
    expect(response).toMatchInlineSnapshot(`
      {
        "accessToken": "mock-token-user-1",
        "user": {
          "email": "contract-auth@example.com",
          "id": "user-1",
        },
      }
    `);
  });

  it("activities list response preserves key fields", async () => {
    const activities = await mockBackend.listActivities();
    expect(activities[0]).toMatchObject({
      id: expect.any(String),
      title: expect.any(String),
      sport: expect.any(String),
      state: expect.stringMatching(/draft|published|deprecated/)
    });
  });
});
