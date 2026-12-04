import { expect, test } from "@playwright/test";

test("a note added on the home page is listed", async ({ page }) => {
  const title = `e2e note ${Date.now()}`;
  await page.goto("/");
  await page.getByLabel("New note").fill(title);
  await page.getByRole("button", { name: "Add" }).click();
  await expect(page.getByRole("listitem").filter({ hasText: title })).toBeVisible();
  await page.reload();
  await expect(page.getByRole("listitem").filter({ hasText: title })).toBeVisible();
});
