import { ApiClient } from "./client";
import { ActivitiesApi } from "./activities.api";
import { AuthApi } from "./auth.api";
import { DesignerApi } from "./designer.api";
import { SocialApi } from "./social.api";
import { TrackingApi } from "./tracking.api";

/**
 * Resolve the API base URL.
 *
 * 1. Prefer the Nuxt runtimeConfig global set by `plugins/api-client.ts`.
 * 2. Fall back to env var (useful in non-Nuxt contexts like unit tests).
 * 3. Default to localhost.
 */
function resolveBaseUrl(): string {
  try {
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    const url = (globalThis as any).__nuxt_runtimeConfig?.public?.apiBaseUrl;
    if (typeof url === "string" && url.length > 0) {
      return url;
    }
  } catch {
    // Not in Nuxt context — fall through
  }

  if (typeof process !== "undefined" && process.env?.NUXT_PUBLIC_API_BASE_URL) {
    return process.env.NUXT_PUBLIC_API_BASE_URL;
  }

  return "http://127.0.0.1:8080";
}

export function createApiClient(accessTokenProvider?: () => string | null): ApiClient {
  return new ApiClient({
    baseUrl: resolveBaseUrl(),
    getAccessToken: accessTokenProvider
  });
}

export function createAuthApi(accessTokenProvider?: () => string | null): AuthApi {
  return new AuthApi(createApiClient(accessTokenProvider));
}

export function createActivitiesApi(accessTokenProvider?: () => string | null): ActivitiesApi {
  return new ActivitiesApi(createApiClient(accessTokenProvider));
}

export function createDesignerApi(accessTokenProvider?: () => string | null): DesignerApi {
  return new DesignerApi(createApiClient(accessTokenProvider));
}

export function createTrackingApi(accessTokenProvider?: () => string | null): TrackingApi {
  return new TrackingApi(createApiClient(accessTokenProvider));
}

export function createSocialApi(accessTokenProvider?: () => string | null): SocialApi {
  return new SocialApi(createApiClient(accessTokenProvider));
}
