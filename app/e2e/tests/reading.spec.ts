import { expect, type Page, test } from "@playwright/test";

// A short window, so that a short chapter of the fake can be scrolled.
test.use({ viewport: { width: 1000, height: 320 } });

const scrollTop = (page: Page) => page.locator("main").evaluate((m) => m.scrollTop);

/** Scroll, once the chapter has settled, and say where the page ended up. */
async function scrollTo(page: Page, top: number) {
  await page.waitForTimeout(800);
  await page.locator("main").evaluate((m, t) => {
    m.scrollTop = t;
  }, top);
  await page.waitForTimeout(300);
  return scrollTop(page);
}

test("Back returns to where the chapter was scrolled", async ({ page }) => {
  await page.goto("#/read/BSB/John/3");
  const before = await scrollTo(page, 150);
  expect(before).toBeGreaterThan(0);
  await page.getByRole("button", { name: "Next chapter" }).first().click();
  await expect(page.getByRole("button", { name: "John 4. Go to a passage" })).toBeVisible();
  await page.waitForTimeout(500);
  await page.goBack();
  await expect(page.getByRole("button", { name: "John 3. Go to a passage" })).toBeVisible();
  await expect.poll(() => scrollTop(page)).toBe(before);
});

/** Scroll the chapter, turn the page, go Back: the chapter is where it was left. */
async function turnAndGoBack(page: Page, chapter: number) {
  const name = (n: number) => page.getByRole("button", { name: `John ${n}. Go to a passage` });
  await expect(name(chapter)).toBeVisible();
  const before = await scrollTo(page, 150);
  expect(before).toBeGreaterThan(100);
  await page.getByRole("button", { name: "Next chapter" }).first().click();
  await expect(name(chapter + 1)).toBeVisible();
  await page.waitForTimeout(500);
  await page.goBack();
  await expect(name(chapter)).toBeVisible();
  await expect.poll(() => scrollTop(page)).toBe(before);
}

test("Back returns to a chapter opened by the app's start", async ({ page }) => {
  await page.goto("#/read");
  await turnAndGoBack(page, 1);
});

test("Back returns to a chapter opened with Read in the navigation", async ({ page }) => {
  await page.goto("#/read/BSB/John/3");
  await expect(page.getByRole("button", { name: "John 3. Go to a passage" })).toBeVisible();
  await page.waitForTimeout(800);
  const nav = page.getByRole("navigation", { name: "Main" }).first();
  await nav.getByRole("link", { name: "Library" }).click();
  await nav.getByRole("link", { name: "Read" }).click();
  await turnAndGoBack(page, 3);
});

test("an open introduction shows the same verse on coming back", async ({ page }) => {
  await page.goto("#/read/BSB/John/1");
  await page.getByRole("button", { name: "About John" }).click();
  await scrollTo(page, 180);
  const y = async () => (await page.locator("#v5").boundingBox())?.y ?? Number.NaN;
  const before = await y();
  const nav = page.getByRole("navigation", { name: "Main" }).first();
  await nav.getByRole("link", { name: "Library" }).click();
  await expect(page.getByRole("heading", { level: 1, name: "Library" })).toBeVisible();
  await nav.getByRole("link", { name: "Read" }).click();
  await expect.poll(async () => Math.abs((await y()) - before)).toBeLessThan(2);
});

test("Back twice reaches each step's own place when two steps share a chapter", async ({
  page,
}) => {
  const name = (n: number) => page.getByRole("button", { name: `John ${n}. Go to a passage` });
  await page.goto("#/read/BSB/John/3");
  const first = await scrollTo(page, 150);
  // Go to the same chapter again, from the dialog.
  await name(3).click();
  const dialog = page.getByRole("dialog", { name: "Go to passage" });
  await dialog.getByRole("button", { name: /Go to John 3/ }).click();
  const second = await scrollTo(page, 60);
  await page.getByRole("button", { name: "Next chapter" }).first().click();
  await expect(name(4)).toBeVisible();
  await page.waitForTimeout(500);
  await page.goBack();
  await expect(name(3)).toBeVisible();
  await expect.poll(() => scrollTop(page)).toBe(second);
  await page.waitForTimeout(800);
  await page.goBack();
  await expect.poll(() => scrollTop(page)).toBe(first);
});
