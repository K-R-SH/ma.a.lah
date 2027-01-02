import { expect, test } from "@playwright/test";

const go = (page: import("@playwright/test").Page, hash: string) =>
  page.evaluate((h) => {
    location.hash = h;
  }, hash);

test("the mark of a linked verse stops above the grammar line", async ({ page }) => {
  // With reduced motion the mark never fades.
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("#/read/BSB/John/3");
  await page.getByRole("button", { name: "Grammar", exact: true }).click();
  await go(page, "#/read/BSB/John/3?v=1");
  const verb = page.locator(".ml-sw[data-line]").first();
  const mark = verb.locator("mark");
  await expect(mark).toBeVisible();
  await expect(mark).toHaveCSS("background-color", "rgba(0, 0, 0, 0)");
  await expect(mark).toHaveCSS("background-size", "100% calc(100% - 6px)");
});

test("Grammar is dimmed in the interlinear view and says why", async ({ page }) => {
  await page.goto("#/read/KJV/John/3?view=interlinear");
  const button = page.getByRole("button", { name: "Grammar", exact: true });
  await expect(button).toHaveAttribute("aria-disabled", "true");
  await button.click({ force: true });
  await expect(
    page.getByText("The interlinear view shows grammar in a row of its own"),
  ).toBeVisible();
});

test("a hovered word of a linked verse keeps its grammar line clear", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("#/read/BSB/John/3");
  await page.getByRole("button", { name: "Grammar", exact: true }).click();
  await go(page, "#/read/BSB/John/3?v=1");
  const verb = page.locator(".ml-sw[data-line]").first();
  await expect(verb.locator("mark")).toBeVisible();
  await verb.hover();
  await expect(verb.locator("mark")).toHaveCSS("background-size", "100% calc(100% - 6px)");
});

test("highlights keep their colour, on the swatches and under a tagged word", async ({ page }) => {
  await page.goto("#/read/BSB/John/3");
  await page.getByRole("button", { name: "Grammar", exact: true }).click();
  await page.getByRole("button", { name: "Verse 1", exact: true }).click();
  const swatches = page.locator('.ml-swatch[class*="ml-hl--"]');
  await expect(swatches).toHaveCount(4);
  for (const swatch of await swatches.all()) {
    await expect(swatch).not.toHaveCSS("background-color", "rgba(0, 0, 0, 0)");
  }
  const green = page.locator(".ml-swatch.ml-hl--green");
  const colour = await green.evaluate((e) => getComputedStyle(e).backgroundColor);
  await green.click();
  await page.mouse.move(0, 0);
  const word = page.locator(".ml-sw .ml-hl--green").first();
  await expect(word).toHaveCSS("background-image", `linear-gradient(${colour}, ${colour})`);
});
