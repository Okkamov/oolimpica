import { describe, expect, it } from "vitest";
import { getTopicName } from "~/services/realtime/topic-router";

describe("realtime topic router", () => {
  it("generates scoped topic names", () => {
    expect(getTopicName("tracking", "sess-1")).toBe("tracking:sess-1");
  });
});
