import { expect, test } from "@playwright/test";

test("debug HUD shows fps and player counters", async ({ page }) => {
  await page.goto("/");

  await expect(page.getByText(/120 fps/i)).toBeVisible();
  await expect(page.getByText(/4 players/i)).toBeVisible();
});
