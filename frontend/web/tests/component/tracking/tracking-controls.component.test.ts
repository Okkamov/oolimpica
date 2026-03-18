// @vitest-environment happy-dom
import { describe, expect, it } from "vitest";
import { mount } from "@vue/test-utils";
import TrackingControls from "~/components/tracking/TrackingControls.vue";

describe("TrackingControls component", () => {
  const baseProps = { sessionId: "sess-1", queuedCount: 3, markersCount: 5 };

  it("displays the session id", () => {
    const wrapper = mount(TrackingControls, { props: baseProps });
    expect(wrapper.find('[data-testid="tracking-session"]').text()).toBe("sess-1");
  });

  it("displays the queued count", () => {
    const wrapper = mount(TrackingControls, { props: baseProps });
    expect(wrapper.find('[data-testid="tracking-queue"]').text()).toContain("3");
  });

  it("displays the markers count", () => {
    const wrapper = mount(TrackingControls, { props: baseProps });
    expect(wrapper.find('[data-testid="tracking-markers"]').text()).toContain("5");
  });

  it("emits start event", async () => {
    const wrapper = mount(TrackingControls, { props: baseProps });
    await wrapper.find('[data-testid="tracking-start"]').trigger("click");
    expect(wrapper.emitted("start")).toHaveLength(1);
  });

  it("emits go-offline event", async () => {
    const wrapper = mount(TrackingControls, { props: baseProps });
    await wrapper.find('[data-testid="tracking-offline"]').trigger("click");
    expect(wrapper.emitted("go-offline")).toHaveLength(1);
  });

  it("emits go-online event", async () => {
    const wrapper = mount(TrackingControls, { props: baseProps });
    await wrapper.find('[data-testid="tracking-online"]').trigger("click");
    expect(wrapper.emitted("go-online")).toHaveLength(1);
  });

  it("emits add-point event", async () => {
    const wrapper = mount(TrackingControls, { props: baseProps });
    await wrapper.find('[data-testid="tracking-point"]').trigger("click");
    expect(wrapper.emitted("add-point")).toHaveLength(1);
  });

  it("emits complete event", async () => {
    const wrapper = mount(TrackingControls, { props: baseProps });
    await wrapper.find('[data-testid="tracking-complete"]').trigger("click");
    expect(wrapper.emitted("complete")).toHaveLength(1);
  });
});
