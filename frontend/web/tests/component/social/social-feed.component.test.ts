// @vitest-environment happy-dom
import { describe, expect, it } from "vitest";
import { mount } from "@vue/test-utils";
import SocialFeed from "~/components/social/SocialFeed.vue";

describe("SocialFeed component", () => {
  const baseProps = {
    feed: [{ id: "feed-1", title: "Community updates" }],
    threadTitle: "Training tips",
    messageText: "Hello",
    queuedCount: 2
  };

  it("renders feed items", () => {
    const wrapper = mount(SocialFeed, { props: baseProps });
    expect(wrapper.findAll("li")).toHaveLength(1);
    expect(wrapper.find("li").text()).toContain("Community updates");
  });

  it("displays the thread title", () => {
    const wrapper = mount(SocialFeed, { props: baseProps });
    expect(wrapper.find('[data-testid="social-thread-title"]').text()).toBe("Training tips");
  });

  it("displays the queued count", () => {
    const wrapper = mount(SocialFeed, { props: baseProps });
    expect(wrapper.find('[data-testid="social-queue-size"]').text()).toContain("2");
  });

  it("emits load-feed event", async () => {
    const wrapper = mount(SocialFeed, { props: baseProps });
    await wrapper.find('[data-testid="social-load-feed"]').trigger("click");
    expect(wrapper.emitted("load-feed")).toHaveLength(1);
  });

  it("emits queue-message event", async () => {
    const wrapper = mount(SocialFeed, { props: baseProps });
    await wrapper.find('[data-testid="social-queue-message"]').trigger("click");
    expect(wrapper.emitted("queue-message")).toHaveLength(1);
  });

  it("emits flush event", async () => {
    const wrapper = mount(SocialFeed, { props: baseProps });
    await wrapper.find('[data-testid="social-flush-message"]').trigger("click");
    expect(wrapper.emitted("flush")).toHaveLength(1);
  });
});
