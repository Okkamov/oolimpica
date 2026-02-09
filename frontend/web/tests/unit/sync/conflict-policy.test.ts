import { describe, expect, it } from "vitest";
import { resolveDesignerConflict } from "~/services/sync/conflict-policy";

describe("designer conflict policy", () => {
  it("prefers remote when rules are identical", () => {
    expect(
      resolveDesignerConflict(
        { name: "A", sport: "running", rules: "same" },
        { name: "B", sport: "cycling", rules: "same" }
      )
    ).toBe("use_remote");
  });

  it("prefers local when metadata is identical", () => {
    expect(
      resolveDesignerConflict(
        { name: "A", sport: "running", rules: "local" },
        { name: "A", sport: "running", rules: "remote" }
      )
    ).toBe("use_local");
  });

  it("forks on structural conflict", () => {
    expect(
      resolveDesignerConflict(
        { name: "A", sport: "running", rules: "local" },
        { name: "B", sport: "cycling", rules: "remote" }
      )
    ).toBe("fork");
  });
});
