import type { ApiClient } from "./client";
import type { AuthResponse } from "./contracts";
import { mockBackend } from "./mock-backend";
import { useMockApiMode } from "./runtime";

export class AuthApi {
  constructor(private readonly client: ApiClient) {}

  async register(email: string, password: string): Promise<AuthResponse> {
    if (useMockApiMode()) {
      return mockBackend.register(email, password);
    }

    return this.client.request<AuthResponse>("/auth/register", {
      method: "POST",
      bodyJson: { email, password }
    });
  }

  async login(email: string, password: string): Promise<AuthResponse> {
    if (useMockApiMode()) {
      return mockBackend.login(email, password);
    }

    return this.client.request<AuthResponse>("/auth/login", {
      method: "POST",
      bodyJson: { email, password }
    });
  }

  async refresh(accessToken: string): Promise<AuthResponse> {
    if (useMockApiMode()) {
      return mockBackend.refresh(accessToken);
    }

    return this.client.request<AuthResponse>("/auth/refresh", {
      method: "POST",
      bodyJson: { accessToken }
    });
  }
}
