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

// Here and not in jsdom: the tabs move the focus and select on animation frames.
test("the arrow keys move between the tabs", async ({ page }) => {
  await studyMarks(page, "#/read/BSB/John/3");
  await page.getByRole("button", { name: "again" }).click();
  const lexicon = panel(page).getByRole("tab", { name: "Lexicon" });
  const morphology = panel(page).getByRole("tab", { name: "Morphology" });
  const verses = panel(page).getByRole("tab", { name: "Verses" });
  await lexicon.focus();
  for (const [key, tab] of [
    ["ArrowRight", morphology],
    ["ArrowRight", verses],
    ["ArrowRight", lexicon],
    ["ArrowLeft", verses],
  ] as const) {
    await page.keyboard.press(key);
    await expect(tab).toBeFocused();
    await expect(tab).toHaveAttribute("aria-selected", "true");
    // The panel left behind goes a frame later.
    await expect(panel(page).getByRole("tabpanel")).toHaveCount(1);
  }
});

// The focus is held inside an open dialog and given back to what opened it.
test("a dialog holds the focus and gives it back", async ({ page }) => {
  await page.goto("#/read/BSB/John/3");
  const opener = page.getByRole("button", { name: /Change version/ });
  await opener.focus();
  await page.keyboard.press("Enter");
  const dialog = page.getByRole("dialog", { name: "Choose a version" });
  await expect(dialog).toBeFocused();
  for (let i = 0; i < 12; i++) await page.keyboard.press("Tab");
  await expect(dialog.locator(":focus")).toHaveCount(1);
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
  await expect(opener).toBeFocused();
  await opener.click();
  await expect(dialog).toBeFocused();
  // Ark UI starts to listen for a click outside a moment after the dialog opens, later than any
  // person could click, so the click is tried until it is heard.
  await expect(async () => {
    await page.mouse.click(10, 400);
    await expect(dialog).toBeHidden({ timeout: 500 });
  }).toPass();
});
