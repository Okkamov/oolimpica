import { expect, test } from "@playwright/test";

function uniqueEmail(prefix: string): string {
  return `${prefix}-${Date.now()}-${Math.round(Math.random() * 10000)}@example.com`;
}

test("home page shows production-ready title", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByTestId("app-title")).toHaveText("Oolimpica");
});

test("register -> login -> dashboard", async ({ page }) => {
  await page.goto("/auth/register");
  await page.getByTestId("register-email").fill(uniqueEmail("e2e-user"));
  await page.getByTestId("register-password").fill("pass-1234");
  await page.getByTestId("register-submit").click();
  await expect(page.getByTestId("dashboard-title")).toHaveText("Dashboard");
});

test("create activity via designer and publish", async ({ page }) => {
  await page.goto("/auth/register");
  await page.getByTestId("register-email").fill(uniqueEmail("designer-user"));
  await page.getByTestId("register-password").fill("pass-1234");
  await page.getByTestId("register-submit").click();
  await expect(page.getByTestId("dashboard-title")).toHaveText("Dashboard");

  await page.getByRole("link", { name: "Designer" }).click();
  await page.getByTestId("designer-name").fill("Night Run");
  await page.getByTestId("designer-sport").fill("running");
  await page.getByTestId("designer-rules").fill("checkpoint A\ncheckpoint B");
  await page.getByTestId("designer-publish").click();
  await expect(page.getByTestId("designer-result")).toContainText("Published Night Run");
});

test("start tracking -> offline -> reconnect -> complete", async ({ page }) => {
  await page.goto("/auth/register");
  await page.getByTestId("register-email").fill(uniqueEmail("tracking-user"));
  await page.getByTestId("register-password").fill("pass-1234");
  await page.getByTestId("register-submit").click();
  await expect(page.getByTestId("dashboard-title")).toHaveText("Dashboard");

  await page.getByRole("link", { name: "Tracking" }).click();
  await page.getByTestId("tracking-start").click();
  await page.getByTestId("tracking-offline").click();
  await page.getByTestId("tracking-point").click();
  await page.getByTestId("tracking-online").click();
  await page.getByTestId("tracking-complete").click();
  await expect(page.getByTestId("tracking-queue")).toContainText("Queued: 0");
});

test("view feed and open forum thread", async ({ page }) => {
  await page.goto("/auth/register");
  await page.getByTestId("register-email").fill(uniqueEmail("social-user"));
  await page.getByTestId("register-password").fill("pass-1234");
  await page.getByTestId("register-submit").click();
  await expect(page.getByTestId("dashboard-title")).toHaveText("Dashboard");

  await page.getByRole("link", { name: "Social" }).click();
  await page.getByTestId("social-load-feed").click();
  await page.getByTestId("social-open-thread").click();
  await expect(page.getByTestId("social-thread-title")).toContainText("Training tips");
});
