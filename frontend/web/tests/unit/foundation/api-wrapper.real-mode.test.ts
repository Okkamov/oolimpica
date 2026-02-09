import { afterEach, describe, expect, it, vi } from "vitest";
import { ActivitiesApi } from "~/services/api/activities.api";
import { AuthApi } from "~/services/api/auth.api";
import { SocialApi } from "~/services/api/social.api";
import { TrackingApi } from "~/services/api/tracking.api";

describe("api wrappers in real mode", () => {
  afterEach(() => {
    process.env.NUXT_PUBLIC_API_MODE = "mock";
  });

  it("delegates auth calls to typed api client", async () => {
    process.env.NUXT_PUBLIC_API_MODE = "real";
    const request = vi.fn().mockResolvedValue({ user: { id: "u1", email: "x" }, accessToken: "t" });
    const api = new AuthApi({ request } as never);
    await api.login("x", "y");
    expect(request).toHaveBeenCalledWith("/auth/login", expect.any(Object));
  });

  it("delegates activity calls to typed api client", async () => {
    process.env.NUXT_PUBLIC_API_MODE = "real";
    const request = vi.fn().mockResolvedValue([]);
    const api = new ActivitiesApi({ request } as never);
    await api.list();
    expect(request).toHaveBeenCalledWith("/activities", expect.any(Object));
  });

  it("delegates tracking calls to typed api client", async () => {
    process.env.NUXT_PUBLIC_API_MODE = "real";
    const request = vi.fn().mockResolvedValue({});
    const api = new TrackingApi({ request } as never);
    await api.completeSession("s1");
    expect(request).toHaveBeenCalledWith("/tracking/sessions/s1/complete", expect.any(Object));
  });

  it("delegates social calls to typed api client", async () => {
    process.env.NUXT_PUBLIC_API_MODE = "real";
    const request = vi.fn().mockResolvedValue([]);
    const api = new SocialApi({ request } as never);
    await api.getFeed();
    expect(request).toHaveBeenCalledWith("/feed", expect.any(Object));
  });
});
