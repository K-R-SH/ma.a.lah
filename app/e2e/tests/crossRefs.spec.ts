import { expect, test } from "@playwright/test";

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
