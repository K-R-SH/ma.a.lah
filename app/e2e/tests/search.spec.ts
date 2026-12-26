import { expect, test } from "@playwright/test";

test("a menu is chosen from with the keyboard", async ({ page }) => {
  await page.goto("#/search?q=born");
  const part = page.getByRole("combobox", { name: "Part of the Bible" });
  await part.focus();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("listbox")).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(page.getByRole("listbox")).toBeHidden();
  await expect(part).toHaveText("Old Testament");
  await expect(part).toBeFocused();
});

test("coming back to Search keeps the page and how far it was scrolled", async ({ page }) => {
  await page.goto("#/search?q=light");
  await page.getByRole("button", { name: "Next page" }).click();
  await expect(page.getByText("Page 2 of 6")).toBeVisible();
  const main = page.locator("#main");
  await main.evaluate((e) => e.scrollTo({ top: 600 }));
  await page.getByRole("link", { name: "Library" }).first().click();
  await page.getByRole("link", { name: "Search" }).first().click();
  await expect(page.getByText("Page 2 of 6")).toBeVisible();
  await expect.poll(() => main.evaluate((e) => e.scrollTop)).toBe(600);
});

test("the grip of a pane handle is in the middle of what is seen of its line", async ({ page }) => {
  await page.goto("#/read/BSB/John/3?with=KJV");
  const handle = page.getByRole("separator", { name: "Resize BSB and KJV" });
  const off = () =>
    handle.evaluate((line) => {
      const grip = line.querySelector(".ml-grip") as Element;
      const bar = document.querySelector("#main header") as Element;
      const box = line.getBoundingClientRect();
      const top = Math.max(box.top, bar.getBoundingClientRect().bottom);
      const bottom = Math.min(box.bottom, window.innerHeight);
      const at = grip.getBoundingClientRect();
      return Math.abs(at.top + at.height / 2 - (top + bottom) / 2);
    });
  await expect.poll(off).toBeLessThan(2);
  await page.locator("#main").evaluate((e) => e.scrollTo({ top: 300 }));
  await expect.poll(off).toBeLessThan(2);
});
