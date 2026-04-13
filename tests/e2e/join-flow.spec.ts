import { expect, test } from "@playwright/test";

test("join flow reaches the live game shell", async ({ page }) => {
  await page.goto("/");

  await expect(page.getByText(/jump in now/i)).toBeVisible();
});
