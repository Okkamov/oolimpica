export type ApiErrorInput = {
  status: number;
  payload?: Record<string, unknown>;
};

export class ApiClientError extends Error {
  status: number;
  payload?: Record<string, unknown>;

  constructor(status: number, message: string, payload?: Record<string, unknown>) {
    super(message);
    this.name = "ApiClientError";
    this.status = status;
    this.payload = payload;
  }
}

export function mapApiError(input: ApiErrorInput): string {
  if (input.status === 401) {
    return "Your session has expired. Please sign in again.";
  }

  if (input.status === 403) {
    return "You do not have permission to perform this action.";
  }

  if (input.status === 409) {
    return "Your data conflicts with a newer version. Please review and retry.";
  }

  if (input.status === 422 || input.status === 400) {
    return "Please check the highlighted form fields.";
  }

  const payloadMessage = input.payload?.message;
  if (typeof payloadMessage === "string" && payloadMessage.length > 0) {
    return payloadMessage;
  }

  return "Unknown API error";
}

/** Statuses considered transient and safe to retry. */
const RETRYABLE_STATUSES = new Set([502, 503, 504, 429]);

/** Default number of retry attempts for transient failures. */
const DEFAULT_MAX_RETRIES = 2;

/** Base delay (ms) for exponential backoff. */
const BASE_DELAY_MS = 500;

export type ApiClientOptions = {
  baseUrl: string;
  getAccessToken?: () => string | null;
  onUnauthorized?: () => Promise<void> | void;
  /** Maximum number of retries on transient errors. Defaults to 2. */
  maxRetries?: number;
};

export class ApiClient {
  private readonly baseUrl: string;
  private readonly getAccessToken?: () => string | null;
  private readonly onUnauthorized?: () => Promise<void> | void;
  private readonly maxRetries: number;

  constructor(options: ApiClientOptions) {
    this.baseUrl = options.baseUrl;
    this.getAccessToken = options.getAccessToken;
    this.onUnauthorized = options.onUnauthorized;
    this.maxRetries = options.maxRetries ?? DEFAULT_MAX_RETRIES;
  }

  async request<TResponse>(
    path: string,
    init?: RequestInit & { bodyJson?: unknown }
  ): Promise<TResponse> {
    const headers = new Headers(init?.headers ?? {});

    // Only set Content-Type for requests that carry a body
    const method = (init?.method ?? "GET").toUpperCase();
    if (method !== "GET" && method !== "HEAD") {
      headers.set("Content-Type", "application/json");
    }

    const token = this.getAccessToken?.();
    if (token) {
      headers.set("Authorization", `Bearer ${token}`);
    }

    const requestInit: RequestInit = {
      ...init,
      headers,
      body: init?.bodyJson === undefined ? init?.body : JSON.stringify(init.bodyJson)
    };

    let lastError: unknown;

    for (let attempt = 0; attempt <= this.maxRetries; attempt++) {
      if (attempt > 0) {
        // Exponential backoff with jitter
        const delay = BASE_DELAY_MS * Math.pow(2, attempt - 1) + Math.random() * 100;
        await new Promise((resolve) => setTimeout(resolve, delay));
      }

      try {
        const response = await fetch(`${this.baseUrl}${path}`, requestInit);

        // Retry on transient HTTP errors (only if we have retries left)
        if (RETRYABLE_STATUSES.has(response.status) && attempt < this.maxRetries) {
          lastError = new ApiClientError(
            response.status,
            mapApiError({ status: response.status }),
            undefined
          );
          continue;
        }

        const payload = (await response.json().catch(() => undefined)) as
          | Record<string, unknown>
          | undefined;

        if (!response.ok) {
          if (response.status === 401 && this.onUnauthorized) {
            await this.onUnauthorized();
          }

          throw new ApiClientError(
            response.status,
            mapApiError({ status: response.status, payload }),
            payload
          );
        }

        return (payload as TResponse | undefined) ?? ({} as TResponse);
      } catch (error: unknown) {
        // Network errors (TypeError from fetch) are retryable
        if (error instanceof TypeError && attempt < this.maxRetries) {
          lastError = error;
          continue;
        }
        throw error;
      }
    }

    // Should not normally reach here — but just in case
    throw lastError;
  }
}
