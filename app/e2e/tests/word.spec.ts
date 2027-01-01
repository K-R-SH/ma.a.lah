import { expect, test } from "@playwright/test";

test("a word typed letter by letter is chosen with the keyboard, and the field keeps focus", async ({
  page,
}) => {
  await page.goto("#/search?mode=word&lang=el");
  const field = page.getByRole("combobox", { name: "Search for" });
  await field.pressSequentially("gennao");
  await expect(field).toHaveValue("gennao");
  await expect(page.getByRole("option", { name: /gennaō etc\./ })).toBeVisible();
  await field.press("Enter");
  await expect(field).toHaveValue("gennaō etc.");
  await expect(field).toBeFocused();
  await expect(page.getByRole("region", { name: "Word searched" })).toBeVisible();
});

test("following a related word leaves the focus on its card", async ({ page }) => {
  await page.goto("#/search?mode=word&lang=el&q=G509&of=G509");
  const card = page.getByRole("region", { name: "Word searched" });
  await card.getByRole("button", { name: /to beget/ }).press("Enter");
  await expect(card).toContainText("gennaō");
  await expect(page.getByRole("combobox", { name: "Search for" })).toHaveValue("gennaō etc.");
  await expect.poll(() => page.evaluate(() => document.activeElement?.tagName)).toBe("DIV");
});
