import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";

test("the API and its database are up", async ({ request }) => {
  const response = await request.get("/api/health");
  expect(response.status()).toBe(204);
});

test("the home page loads without errors or CSP violations", async ({ page }) => {
  const errors: string[] = [];
  page.on("console", (message) => {
    if (message.type() === "error") errors.push(message.text());
  });
  page.on("pageerror", (error) => errors.push(error.message));
  await page.goto("/");
  await expect(page.locator("app-root")).not.toBeEmpty();
  expect(errors).toEqual([]);
});

test("the home page has no accessibility violations", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("app-root")).not.toBeEmpty();
  const results = await new AxeBuilder({ page }).analyze();
  expect(results.violations).toEqual([]);
});
