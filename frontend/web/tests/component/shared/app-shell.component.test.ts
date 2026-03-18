// @vitest-environment happy-dom
import { describe, expect, it } from "vitest";
import { mount } from "@vue/test-utils";
import { defineComponent } from "vue";
import { useAppShell } from "~/composables/useAppShell";

describe("app shell component", () => {
  it("renders Oolimpica title", () => {
    const component = defineComponent({
      template: '<h1 data-testid="title">{{ title }}</h1>',
      setup() {
        return useAppShell();
      }
    });

    const wrapper = mount(component);
    expect(wrapper.get('[data-testid="title"]').text()).toBe("Oolimpica");
  });
});
