import { ApiClient } from "./client";
import { ActivitiesApi } from "./activities.api";
import { AuthApi } from "./auth.api";
import { SocialApi } from "./social.api";
import { TrackingApi } from "./tracking.api";

export function createApiClient(accessTokenProvider?: () => string | null): ApiClient {
  const baseUrl = process.env.NUXT_PUBLIC_API_BASE_URL ?? "http://127.0.0.1:8080";
  return new ApiClient({
    baseUrl,
    getAccessToken: accessTokenProvider
  });
}

export function createAuthApi(accessTokenProvider?: () => string | null): AuthApi {
  return new AuthApi(createApiClient(accessTokenProvider));
}

export function createActivitiesApi(accessTokenProvider?: () => string | null): ActivitiesApi {
  return new ActivitiesApi(createApiClient(accessTokenProvider));
}

export function createTrackingApi(accessTokenProvider?: () => string | null): TrackingApi {
  return new TrackingApi(createApiClient(accessTokenProvider));
}

export function createSocialApi(accessTokenProvider?: () => string | null): SocialApi {
  return new SocialApi(createApiClient(accessTokenProvider));
}
