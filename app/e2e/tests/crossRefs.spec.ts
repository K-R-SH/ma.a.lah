import { expect, type Page, test } from "@playwright/test";

test("a preview is dragged, stays open and opens its passage", async ({ page }) => {
  await page.goto("#/read/BSB/John/3");
  await page.getByRole("button", { name: "Verse 3", exact: true }).click();
  await page.getByRole("menuitem", { name: "Cross-references" }).click();
  await page.getByRole("button", { name: /^Matthew 4:4/ }).click();
  const preview = page.getByRole("dialog", { name: "Matthew 4:4" });
  await expect(preview).toBeVisible();

  const from = await preview.boundingBox();
  const title = await preview.getByText("Matthew 4:4").first().boundingBox();
  if (!from || !title) throw new Error("not drawn");
  await page.mouse.move(title.x + 4, title.y + 4);
  await page.mouse.down();
  await page.mouse.move(title.x - 196, title.y + 4, { steps: 5 });
  await page.mouse.up();
  await expect.poll(async () => (await preview.boundingBox())?.x).toBeLessThan(from.x - 100);

  await preview.getByRole("button", { name: "Open passage" }).click();
  await expect(page.getByRole("heading", { level: 1, name: "Matthew 4" })).toBeVisible();
  await expect(preview).toBeVisible();
  await preview.press("Escape");
  await expect(preview).toBeHidden();
  await page.goBack();
  await expect(page.getByRole("heading", { level: 1, name: "John 3" })).toBeVisible();
});

async function references(page: Page, path: string, verse: string) {
  await page.goto(path);
  await page.getByRole("button", { name: verse, exact: true }).first().click();
  await page.getByRole("menuitem", { name: "Cross-references" }).click();
}

test("asking for an open preview brings it to the front", async ({ page }) => {
  await references(page, "#/read/BSB/Gen/1", "Verse 2");
  const rows = page.locator(".ml-ref");
  await rows.nth(0).click();
  await expect(page.locator("[data-preview]")).toHaveCount(1);
  await rows.nth(1).click();
  await expect(page.locator("[data-preview]")).toHaveCount(2);
  const second = await page.locator("[data-preview]").nth(1).boundingBox();
  if (!second) throw new Error("not drawn");
  await rows.nth(0).click();
  // A point both windows cover.
  await expect
    .poll(() =>
      page.evaluate(
        ([x, y]) =>
          document.elementFromPoint(x, y)?.closest("[data-preview]")?.getAttribute("data-preview"),
        [second.x + 100, second.y + 150] as const,
      ),
    )
    .toBe("BSB 2Cor.4.6");
});

test("minimising by keyboard keeps the focus in the preview", async ({ page }) => {
  await references(page, "#/read/BSB/John/3", "Verse 3");
  await page.getByRole("button", { name: /^Matthew 4:4/ }).click();
  const preview = page.locator("[data-preview]");
  await expect(preview).toBeFocused();
  await preview.getByRole("button", { name: "Minimise" }).press("Enter");
  await expect(preview.getByRole("button", { name: "Restore" })).toBeVisible();
  await expect
    .poll(() => page.evaluate(() => !!document.activeElement?.closest("[data-preview]")))
    .toBe(true);
});

test("one Back leaves a passage opened twice from its preview", async ({ page }) => {
  await references(page, "#/read/BSB/John/3", "Verse 3");
  await page.getByRole("button", { name: /^Matthew 4:4/ }).click();
  const open = page.getByRole("button", { name: "Open passage" });
  await open.click();
  await expect(page.getByRole("heading", { level: 1, name: "Matthew 4" })).toBeVisible();
  await open.click();
  await page.goBack();
  await expect(page.getByRole("heading", { level: 1, name: "John 3" })).toBeVisible();
});
