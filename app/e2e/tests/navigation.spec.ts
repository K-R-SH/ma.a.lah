import { expect, test } from "@playwright/test";

test("go to a passage", async ({ page }) => {
  await page.goto("#/read/BSB/John/3");
  await page.getByRole("button", { name: /Go to a passage/ }).click();
  const dialog = page.getByRole("dialog", { name: "Go to passage" });
  await dialog.getByRole("button", { name: "Chapter 5" }).click();
  await dialog.getByRole("button", { name: /Go to John 5/ }).click();
  await expect(page.getByRole("button", { name: "John 5. Go to a passage" })).toBeVisible();
});

test("search, then open a verse", async ({ page }) => {
  await page.goto("#/search");
  await page.getByRole("textbox", { name: "Search for" }).fill("born again");
  await page.keyboard.press("Enter");
  await page.getByRole("list", { name: "Results" }).getByRole("link").first().click();
  await expect(page.getByRole("button", { name: /Go to a passage/ })).toBeVisible();
});

test("a removed Bible is not read again", async ({ page }) => {
  await page.goto("#/read/KJV/John/3");
  await expect(page.getByRole("button", { name: "Version KJV. Change version" })).toBeVisible();
  const main = page.getByRole("navigation", { name: "Main" });
  await main.getByRole("link", { name: "Library" }).click();
  await page.getByRole("button", { name: "Remove King James Version" }).click();
  await page.getByRole("dialog").getByRole("button", { name: "Remove" }).click();
  await expect(page.getByText("King James Version")).toBeHidden();
  await main.getByRole("link", { name: "Read" }).click();
  await expect(page.getByRole("button", { name: "Version BSB. Change version" })).toBeVisible();
});

test("a hidden sidebar comes back on other screens", async ({ page }) => {
  await page.goto("#/read/BSB/John/3");
  const rail = page.locator(".ml-rail");
  await page.getByRole("button", { name: "Hide sidebar" }).click();
  await expect(rail).toBeHidden();
  await page.getByRole("link", { name: "Text and display settings" }).click();
  await expect(rail).toBeVisible();
});

test("a pane handle drags the line between two versions", async ({ page }) => {
  await page.goto("#/read/BSB/John/3?with=KJV");
  const handle = page.getByRole("separator", { name: "Resize BSB and KJV" });
  await expect(handle).toHaveAttribute("aria-valuenow", "50");
  const box = await handle.boundingBox();
  if (!box) throw new Error("the handle is not on screen");
  await page.mouse.move(box.x + box.width / 2, box.y + 200);
  await page.mouse.down();
  await page.mouse.move(box.x + 160, box.y + 200, { steps: 5 });
  await page.mouse.up();
  await expect(handle).not.toHaveAttribute("aria-valuenow", "50");
});

test("a verse far down is brought into view in Parallel", async ({ page }) => {
  await page.goto("#/read/BSB/Ps/119?with=KJV&v=100");
  const verse = page.locator("#v100");
  await expect(verse).toBeInViewport();
  const main = page.getByRole("navigation", { name: "Main" });
  await main.getByRole("link", { name: "Search" }).click();
  await main.getByRole("link", { name: "Read" }).click();
  await expect(verse).toBeInViewport();
});

// So narrow that only one of the two versions fits: the panes are drawn again after measuring.
test("coming back to Parallel in a narrow window shows the verse", async ({ page }) => {
  await page.setViewportSize({ width: 800, height: 600 });
  await page.goto("#/read/BSB/Ps/119?with=KJV&v=100");
  const verse = page.locator("#v100");
  await expect(verse).toBeInViewport();
  const main = page.getByRole("navigation", { name: "Main" });
  await main.getByRole("link", { name: "Search" }).click();
  await main.getByRole("link", { name: "Read" }).click();
  await expect(verse).toBeInViewport();
});
