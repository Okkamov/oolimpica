import { expect, test } from "@playwright/test";

test("F0 RED: home page shows production-ready title", async ({ page }) => {
  await page.goto("/");
  // RED: title is not implemented yet, this should fail.
  await expect(page.getByTestId("app-title")).toHaveText("Oolimpica");
});
