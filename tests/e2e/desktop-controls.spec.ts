import { expect, test } from "@playwright/test";

test("desktop control inputs change heading and chute", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByTestId("debug-heading")).toHaveText(/0/);
  await page.locator("main").click();
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("KeyQ");

  await expect(page.getByTestId("debug-heading")).toHaveText(/-1/);
  await expect(page.getByTestId("debug-chute")).toHaveText(/1/);
});
