import type {
  ActivityItem,
  AuthResponse,
  DesignerDraft,
  FeedItem,
  ForumThread,
  MessagePayload,
  TrackingPoint,
  TrackingSession
} from "./contracts";

type UserRecord = { id: string; email: string; password: string };

const state = {
  users: [] as UserRecord[],
  activities: [
    { id: "act-1", title: "City Run 5K", sport: "running", state: "draft" },
    { id: "act-2", title: "Weekend Ride", sport: "cycling", state: "published" }
  ] as ActivityItem[],
  designerDraft: null as DesignerDraft | null,
  trackingSessions: [] as TrackingSession[],
  trackingPoints: new Map<string, TrackingPoint[]>(),
  feed: [{ id: "feed-1", title: "Community updates" }] as FeedItem[],
  forumThreads: [{ id: "thread-1", title: "Training tips", body: "Stay consistent." }] as ForumThread[],
  messages: [] as MessagePayload[]
};

function tokenForUser(userId: string): string {
  return `mock-token-${userId}`;
}

function userIdFromToken(accessToken: string): string | null {
  const prefix = "mock-token-";
  if (!accessToken.startsWith(prefix)) {
    return null;
  }
  return accessToken.slice(prefix.length);
}

export const mockBackend = {
  reset() {
    state.users = [];
    state.activities = [
      { id: "act-1", title: "City Run 5K", sport: "running", state: "draft" },
      { id: "act-2", title: "Weekend Ride", sport: "cycling", state: "published" }
    ];
    state.designerDraft = null;
    state.trackingSessions = [];
    state.trackingPoints = new Map<string, TrackingPoint[]>();
    state.feed = [{ id: "feed-1", title: "Community updates" }];
    state.forumThreads = [{ id: "thread-1", title: "Training tips", body: "Stay consistent." }];
    state.messages = [];
  },
  async register(email: string, password: string): Promise<AuthResponse> {
    const existing = state.users.find((item) => item.email === email);
    if (existing) {
      throw new Error("User already exists");
    }

    const user = { id: `user-${state.users.length + 1}`, email, password };
    state.users.push(user);
    return {
      user: { id: user.id, email: user.email },
      accessToken: tokenForUser(user.id)
    };
  },
  async login(email: string, password: string): Promise<AuthResponse> {
    const user = state.users.find((item) => item.email === email && item.password === password);
    if (!user) {
      throw new Error("Invalid credentials");
    }

    return {
      user: { id: user.id, email: user.email },
      accessToken: tokenForUser(user.id)
    };
  },
  async refresh(accessToken: string): Promise<AuthResponse> {
    const userId = userIdFromToken(accessToken);
    if (!userId) {
      throw new Error("TokenExpired");
    }
    const user = state.users.find((item) => item.id === userId);
    if (!user) {
      throw new Error("TokenExpired");
    }

    return {
      user: { id: user.id, email: user.email },
      accessToken: tokenForUser(user.id)
    };
  },
  async listActivities(filter?: { state?: string; search?: string }): Promise<ActivityItem[]> {
    return state.activities.filter((item) => {
      const byState = !filter?.state || item.state === filter.state;
      const bySearch =
        !filter?.search || item.title.toLowerCase().includes(filter.search.toLowerCase());
      return byState && bySearch;
    });
  },
  async transitionActivity(id: string, transition: "publish" | "deprecate"): Promise<ActivityItem> {
    const item = state.activities.find((activity) => activity.id === id);
    if (!item) {
      throw new Error("Not found");
    }

    item.state = transition === "publish" ? "published" : "deprecated";
    return item;
  },
  async saveDesignerDraft(draft: DesignerDraft): Promise<void> {
    state.designerDraft = draft;
  },
  async loadDesignerDraft(): Promise<DesignerDraft | null> {
    return state.designerDraft;
  },
  async publishDesignerDraft(draft: DesignerDraft): Promise<ActivityItem> {
    const activity: ActivityItem = {
      id: `act-${state.activities.length + 1}`,
      title: draft.name,
      sport: draft.sport,
      state: "published"
    };
    state.activities.push(activity);
    state.designerDraft = null;
    return activity;
  },
  async startTrackingSession(activityId: string): Promise<TrackingSession> {
    const session = { id: `sess-${state.trackingSessions.length + 1}`, activityId, status: "active" as const };
    state.trackingSessions.push(session);
    state.trackingPoints.set(session.id, []);
    return session;
  },
  async ingestTrackingPoints(sessionId: string, points: TrackingPoint[]): Promise<void> {
    const existing = state.trackingPoints.get(sessionId) ?? [];
    state.trackingPoints.set(sessionId, [...existing, ...points]);
  },
  async completeTrackingSession(sessionId: string): Promise<void> {
    const session = state.trackingSessions.find((item) => item.id === sessionId);
    if (session) {
      session.status = "completed";
    }
  },
  async getFeed(): Promise<FeedItem[]> {
    return state.feed;
  },
  async getForumThread(threadId: string): Promise<ForumThread | null> {
    return state.forumThreads.find((item) => item.id === threadId) ?? null;
  },
  async sendMessage(payload: MessagePayload): Promise<void> {
    state.messages.push(payload);
  }
};
