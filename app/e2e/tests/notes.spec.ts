import { expect, test } from "@playwright/test";

test("a note started on the Notes screen is listed and opens in the Reader", async ({ page }) => {
  await page.goto("#/notes");
  await page.getByRole("button", { name: "New note" }).click();
  await page.getByRole("textbox", { name: "Reference" }).fill("John 3:3");
  await page.keyboard.press("Enter");
  await page.getByRole("textbox", { name: "Your note" }).fill("Born again");
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect(page.locator(".notes__list li")).toHaveCount(1);
  await page.getByRole("button", { name: "Open in reader" }).click();
  await expect(page.getByRole("img", { name: "Has a note" })).toBeVisible();
});
