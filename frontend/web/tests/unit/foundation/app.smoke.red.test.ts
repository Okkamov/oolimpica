import { describe, expect, it } from "vitest";
import { useAppShell } from "../../../composables/useAppShell";

describe("F0 RED: app shell smoke", () => {
  it("exposes the final app title", () => {
    const shell = useAppShell();
    // RED: this must fail until title wiring is implemented.
    expect(shell.title).toBe("Oolimpica");
  });
});
