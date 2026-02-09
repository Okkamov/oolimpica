import { defineStore } from "pinia";
import { createAuthApi } from "~/services/api/factory";

export type AuthUser = {
  id: string;
  email: string;
};

type AuthState = {
  user: AuthUser | null;
  accessToken: string | null;
};

export const useAuthStore = defineStore("auth", {
  state: (): AuthState => ({
    user: null,
    accessToken: null
  }),
  getters: {
    isAuthenticated: (state) => state.user !== null && state.accessToken !== null
  },
  actions: {
    async register(email: string, password: string) {
      const authApi = createAuthApi(() => this.accessToken);
      const response = await authApi.register(email, password);
      this.setSession(response.user, response.accessToken);
    },
    async login(email: string, password: string) {
      const authApi = createAuthApi(() => this.accessToken);
      const response = await authApi.login(email, password);
      this.setSession(response.user, response.accessToken);
    },
    async refreshSession() {
      if (!this.accessToken) {
        this.clearSession();
        return;
      }

      const authApi = createAuthApi(() => this.accessToken);
      const response = await authApi.refresh(this.accessToken);
      this.setSession(response.user, response.accessToken);
    },
    setSession(user: AuthUser, accessToken: string) {
      this.user = user;
      this.accessToken = accessToken;
    },
    clearSession() {
      this.user = null;
      this.accessToken = null;
    }
  }
});
