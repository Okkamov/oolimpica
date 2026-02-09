export type AuthResponse = {
  user: {
    id: string;
    email: string;
  };
  accessToken: string;
};

export type ActivityState = "draft" | "published" | "deprecated";

export type ActivityItem = {
  id: string;
  title: string;
  sport: string;
  state: ActivityState;
};

export type DesignerDraft = {
  name: string;
  sport: string;
  rules: string;
};

export type TrackingSession = {
  id: string;
  activityId: string;
  status: "active" | "completed";
};

export type TrackingPoint = {
  lat: number;
  lng: number;
  ts: number;
};

export type FeedItem = {
  id: string;
  title: string;
};

export type ForumThread = {
  id: string;
  title: string;
  body: string;
};

export type MessagePayload = {
  id: string;
  threadId: string;
  text: string;
};
