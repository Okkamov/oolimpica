export type RealtimeTopic = "tracking" | "chat" | "notifications" | "feed";

export function getTopicName(topic: RealtimeTopic, scopeId: string): string {
  return `${topic}:${scopeId}`;
}
