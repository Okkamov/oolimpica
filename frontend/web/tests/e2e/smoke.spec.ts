import { expect, test, type Page } from "@playwright/test";

function uniqueEmail(prefix: string): string {
  return `${prefix}-${Date.now()}-${Math.round(Math.random() * 10000)}@example.com`;
}

async function waitForAppReady(page: Page) {
  await expect(page.getByTestId("app-ready")).toHaveAttribute("data-hydrated", "true");
}

async function registerAndOpenDashboard(page: Page, prefix: string) {
  await page.goto("/auth/register");
  await waitForAppReady(page);
  await page.getByTestId("register-email").fill(uniqueEmail(prefix));
  await page.getByTestId("register-password").fill("pass-1234");
  await page.getByTestId("register-submit").click();
  await page.waitForURL("**/dashboard");
  await expect(page.getByTestId("dashboard-title")).toHaveText("Dashboard");
}

test("home page shows production-ready title", async ({ page }) => {
  await page.goto("/");
  await waitForAppReady(page);
  await expect(page.getByTestId("app-title")).toHaveText("Oolimpica");
});

test("register -> login -> dashboard", async ({ page }) => {
  await registerAndOpenDashboard(page, "e2e-user");
});

test("create activity via designer and publish", async ({ page }) => {
  await registerAndOpenDashboard(page, "designer-user");

  await page.getByRole("link", { name: "Designer" }).click();
  await page.getByTestId("designer-name").fill("Night Run");
  await page.getByTestId("designer-sport").fill("running");
  await page.getByTestId("designer-rules").fill("checkpoint A\ncheckpoint B");
  await page.getByTestId("designer-publish").click();
  await expect(page.getByTestId("designer-result")).toContainText("Published Night Run");
});

test("start tracking -> offline -> reconnect -> complete", async ({ page }) => {
  await registerAndOpenDashboard(page, "tracking-user");

  await page.getByRole("link", { name: "Tracking" }).click();
  await page.getByTestId("tracking-start").click();
  await page.getByTestId("tracking-offline").click();
  await page.getByTestId("tracking-point").click();
  await page.getByTestId("tracking-online").click();
  await page.getByTestId("tracking-complete").click();
  await expect(page.getByTestId("tracking-queue")).toContainText("Queued: 0");
});

test("view feed and open forum thread", async ({ page }) => {
  await registerAndOpenDashboard(page, "social-user");

  await page.getByRole("link", { name: "Social" }).click();
  await page.getByTestId("social-load-feed").click();
  await page.getByTestId("social-open-thread").click();
  await expect(page.getByTestId("social-thread-title")).toContainText("Training tips");
});
