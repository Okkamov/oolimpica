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

export type ApiClientOptions = {
  baseUrl: string;
  getAccessToken?: () => string | null;
  onUnauthorized?: () => Promise<void> | void;
};

export class ApiClient {
  private readonly baseUrl: string;
  private readonly getAccessToken?: () => string | null;
  private readonly onUnauthorized?: () => Promise<void> | void;

  constructor(options: ApiClientOptions) {
    this.baseUrl = options.baseUrl;
    this.getAccessToken = options.getAccessToken;
    this.onUnauthorized = options.onUnauthorized;
  }

  async request<TResponse>(
    path: string,
    init?: RequestInit & { bodyJson?: unknown }
  ): Promise<TResponse> {
    const headers = new Headers(init?.headers ?? {});
    headers.set("Content-Type", "application/json");

    const token = this.getAccessToken?.();
    if (token) {
      headers.set("Authorization", `Bearer ${token}`);
    }

    const response = await fetch(`${this.baseUrl}${path}`, {
      ...init,
      headers,
      body: init?.bodyJson === undefined ? init?.body : JSON.stringify(init.bodyJson)
    });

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
  }
}
