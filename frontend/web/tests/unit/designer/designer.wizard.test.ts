import { beforeEach, describe, expect, it } from "vitest";
import { createPinia, setActivePinia } from "pinia";
import { mockBackend } from "~/services/api/mock-backend";
import { useDesignerStore } from "~/stores/designer.store";

describe("F3 designer wizard", () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    process.env.NUXT_PUBLIC_API_MODE = "mock";
    mockBackend.reset();
  });

  it("advances steps only when current step is valid", () => {
    const designerStore = useDesignerStore();
    expect(designerStore.nextStep()).toBe(false);

    designerStore.setField("name", "City Marathon");
    expect(designerStore.nextStep()).toBe(true);

    designerStore.setField("sport", "running");
    expect(designerStore.nextStep()).toBe(true);
  });

  it("compiles draft to deterministic IR payload", () => {
    const designerStore = useDesignerStore();
    designerStore.setField("name", "Trail Run");
    designerStore.setField("sport", "running");
    designerStore.setField("rules", "checkpoint A\ncheckpoint B");

    expect(designerStore.toIrPayload()).toEqual({
      metadata: { name: "Trail Run", sport: "running" },
      rules: ["checkpoint A", "checkpoint B"]
    });
  });
});
