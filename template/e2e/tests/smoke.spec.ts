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

test("nginx sends the security headers", async ({ request }) => {
  test.skip(!process.env["BASE_URL"], "only nginx sends them, ng serve doesn't");
  const headers = (await request.get("/")).headers();
  expect(headers["content-security-policy"]).toContain("script-src 'self'");
  expect(headers["strict-transport-security"]).toBe("max-age=31536000");
});

test("hidden files are a 404, not the home page", async ({ request }) => {
  test.skip(!process.env["BASE_URL"], "only nginx refuses them, ng serve doesn't");
  for (const path of ["/.env", "/.git/config", "/techniques/.env"]) {
    expect((await request.get(path)).status(), path).toBe(404);
  }
});
