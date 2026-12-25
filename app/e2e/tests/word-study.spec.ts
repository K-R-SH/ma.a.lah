import { expect, type Page, test } from "@playwright/test";

const panel = (page: Page) => page.getByRole("region", { name: "Word study" });

async function studyMarks(page: Page, hash: string) {
  await page.goto(hash);
  await page.getByRole("button", { name: "Study marks" }).click();
}

test("a tapped word opens its entry", async ({ page }) => {
  await studyMarks(page, "#/read/BSB/John/3");
  await page.getByRole("button", { name: "again" }).click();
  await expect(panel(page).getByText("ἄνωθεν")).toBeVisible();
});

test("a word opens with the keyboard", async ({ page }) => {
  await studyMarks(page, "#/read/BSB/John/3");
  for (const key of ["Enter", "Space"]) {
    await page.getByRole("button", { name: "again" }).press(key);
    await expect(panel(page)).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(panel(page)).toBeHidden();
  }
});

test("a word opens in either pane of Parallel", async ({ page }) => {
  await studyMarks(page, "#/read/BSB/John/3?with=KJV");
  // Every verse is a row of two cells, so the first and second words of a row are in both panes.
  for (const pane of [0, 1]) {
    await page.locator("[data-row='1']").nth(pane).locator(".ml-sw[role=button]").first().click();
    await expect(panel(page)).toBeVisible();
    await panel(page).getByRole("button", { name: /Close/ }).click();
  }
});

test("Search from the word study lists the verses", async ({ page }) => {
  await studyMarks(page, "#/read/BSB/John/3");
  await page.getByRole("button", { name: "again" }).click();
  await panel(page).getByRole("link", { name: "Search G509" }).click();
  await expect(page.getByRole("list", { name: "Results" })).toBeVisible();
});
