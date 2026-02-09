import { describe, expect, it, vi } from "vitest";
import { ApiClient, ApiClientError } from "~/services/api/client";

describe("F1 api client", () => {
  it("injects bearer token for authenticated requests", async () => {
    const fetchMock = vi.fn().mockResolvedValue({
      ok: true,
      status: 200,
      json: async () => ({ ok: true })
    });
    vi.stubGlobal("fetch", fetchMock);

    const client = new ApiClient({
      baseUrl: "http://api.local",
      getAccessToken: () => "token-123"
    });

    await client.request("/status", { method: "GET" });
    const [, init] = fetchMock.mock.calls[0] as [string, RequestInit];
    const headers = new Headers(init.headers);
    expect(headers.get("Authorization")).toBe("Bearer token-123");
  });

  it("throws mapped error for unauthorized responses", async () => {
    const fetchMock = vi.fn().mockResolvedValue({
      ok: false,
      status: 401,
      json: async () => ({ error: "TokenExpired" })
    });
    vi.stubGlobal("fetch", fetchMock);

    const client = new ApiClient({ baseUrl: "http://api.local" });

    await expect(client.request("/protected")).rejects.toBeInstanceOf(ApiClientError);
  });
});
