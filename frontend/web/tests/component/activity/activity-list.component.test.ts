// @vitest-environment happy-dom
import { describe, expect, it } from "vitest";
import { mount } from "@vue/test-utils";
import ActivityList from "~/components/activity/ActivityList.vue";
import type { ActivityItem } from "~/services/api/contracts";

const items: ActivityItem[] = [
  { id: "act-1", title: "City Run 5K", sport: "running", state: "draft" },
  { id: "act-2", title: "Weekend Ride", sport: "cycling", state: "published" }
];

describe("ActivityList component", () => {
  it("renders all activity items", () => {
    const wrapper = mount(ActivityList, { props: { items } });
    expect(wrapper.findAll("li")).toHaveLength(2);
  });

  it("shows title and state for each item", () => {
    const wrapper = mount(ActivityList, { props: { items } });
    const first = wrapper.find('[data-testid="activity-act-1"]');
    expect(first.text()).toContain("City Run 5K");
    expect(first.text()).toContain("draft");
  });

  it("emits publish event with the item id", async () => {
    const wrapper = mount(ActivityList, { props: { items } });
    await wrapper.find('[data-testid="publish-act-1"]').trigger("click");
    expect(wrapper.emitted("publish")).toEqual([["act-1"]]);
  });

  it("emits deprecate event with the item id", async () => {
    const wrapper = mount(ActivityList, { props: { items } });
    await wrapper.find('[data-testid="deprecate-act-2"]').trigger("click");
    expect(wrapper.emitted("deprecate")).toEqual([["act-2"]]);
  });

  it("renders an empty list when no items", () => {
    const wrapper = mount(ActivityList, { props: { items: [] } });
    expect(wrapper.findAll("li")).toHaveLength(0);
  });
});
