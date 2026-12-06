import { expect, test } from "@playwright/test";

test("a note added on the home page is listed", async ({ page }) => {
  // Unique: the desktop and phone runs go in parallel against one database.
  const title = `e2e note ${crypto.randomUUID()}`;
  await page.goto("/");
  await page.getByLabel("New note").fill(title);
  await page.getByRole("button", { name: "Add" }).click();
  await expect(page.getByRole("listitem").filter({ hasText: title })).toBeVisible();
  await page.reload();
  await expect(page.getByRole("listitem").filter({ hasText: title })).toBeVisible();
});
