import { describe, expect, it } from "vitest";
import { useAppShell } from "~/composables/useAppShell";

describe("app shell smoke", () => {
  it("exposes the final app title", () => {
    const shell = useAppShell();
    expect(shell.title).toBe("Oolimpica");
  });
});
