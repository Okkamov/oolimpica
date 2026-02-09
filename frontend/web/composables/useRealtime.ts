import { getTopicName, type RealtimeTopic } from "~/services/realtime/topic-router";

export function useRealtime() {
  return {
    topicName: (topic: RealtimeTopic, scopeId: string) => getTopicName(topic, scopeId)
  };
}
