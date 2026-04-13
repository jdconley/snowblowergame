import { expect, test } from "@playwright/test";

test("mobile controls render dual-stick overlays", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("/");

  await expect(page.getByTestId("mobile-heading-stick")).toBeVisible();
  await expect(page.getByTestId("mobile-chute-stick")).toBeVisible();
});
