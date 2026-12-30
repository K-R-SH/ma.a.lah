import { expect, test } from "@playwright/test";

test.describe("on a phone", () => {
  test.use({ viewport: { width: 390, height: 844 }, hasTouch: true });

  test("Add note from the verse sheet leaves the cursor in the note", async ({ page }) => {
    await page.goto("#/read/BSB/John/3");
    await page.getByRole("button", { name: "Verse 3", exact: true }).tap();
    await page.getByRole("button", { name: "Add note" }).tap();
    await expect(page.getByLabel("Your note")).toBeFocused();
  });
});

test("control: on a desktop the cursor is in the note", async ({ page }) => {
  await page.goto("#/read/BSB/John/3");
  await page.getByRole("button", { name: "Verse 3", exact: true }).click();
  await page.getByRole("menuitem", { name: "Add note" }).click();
  await expect(page.getByLabel("Your note")).toBeFocused();
});
