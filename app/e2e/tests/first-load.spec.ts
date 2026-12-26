import { expect, test } from "@playwright/test";

// One pane fits, and verses wrap to more lines once the text font has arrived.
test.use({ viewport: { width: 640, height: 600 } });

test("the first open in a narrow window shows the verse", async ({ page }) => {
  // The fonts arrive after the chapter is drawn, as they can on a first open.
  await page.route(/\.(woff2?|ttf|otf)$/, async (route) => {
    await new Promise((done) => setTimeout(done, 1000));
    await route.continue();
  });
  await page.goto("#/read/BSB/Ps/119?with=KJV&v=100");
  await page.waitForTimeout(3000); // the fonts and the smooth scroll are done
  await expect(page.locator("#v100")).toBeInViewport({ timeout: 100 });
});
