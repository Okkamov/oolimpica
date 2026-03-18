// @vitest-environment happy-dom
import { describe, expect, it } from "vitest";
import { mount } from "@vue/test-utils";
import DesignerWizard from "~/components/designer/DesignerWizard.vue";
import type { DesignerDraft } from "~/services/api/contracts";

const draft: DesignerDraft = { name: "Trail Run", sport: "running", rules: "Rule 1\nRule 2" };

describe("DesignerWizard component", () => {
  it("shows the current step", () => {
    const wrapper = mount(DesignerWizard, { props: { step: 2, draft } });
    expect(wrapper.find('[data-testid="designer-step"]').text()).toContain("Step 2");
  });

  it("renders draft field values", () => {
    const wrapper = mount(DesignerWizard, { props: { step: 1, draft } });
    const nameInput = wrapper.find('[data-testid="designer-name"]').element as HTMLInputElement;
    expect(nameInput.value).toBe("Trail Run");
  });

  it("emits save event on save button click", async () => {
    const wrapper = mount(DesignerWizard, { props: { step: 1, draft } });
    await wrapper.find('[data-testid="designer-save"]').trigger("click");
    expect(wrapper.emitted("save")).toHaveLength(1);
  });

  it("emits next event on next button click", async () => {
    const wrapper = mount(DesignerWizard, { props: { step: 1, draft } });
    await wrapper.find('[data-testid="designer-next"]').trigger("click");
    expect(wrapper.emitted("next")).toHaveLength(1);
  });

  it("emits publish event on publish button click", async () => {
    const wrapper = mount(DesignerWizard, { props: { step: 3, draft } });
    await wrapper.find('[data-testid="designer-publish"]').trigger("click");
    expect(wrapper.emitted("publish")).toHaveLength(1);
  });
});
