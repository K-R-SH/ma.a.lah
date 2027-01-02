import { expect, type Locator, type Page, test } from "@playwright/test";

async function switchOn(page: Page) {
  await page.goto("#/settings");
  await page.getByRole("switch", { name: /Dyslexia-friendly font/ }).click();
  await expect(page.locator("html")).toHaveAttribute("data-dyslexia", "");
}

const go = async (page: Page, hash: string) => {
  await page.evaluate((h) => {
    location.hash = h;
  }, hash);
  await page.waitForTimeout(500);
  await page.evaluate(() => document.fonts.ready);
};

/** The element whose text is cut or spills: its content is wider than its box. */
const overflows = (el: Locator) => el.evaluate((e) => e.scrollWidth - e.clientWidth);

test("Hebrew text keeps its own font", async ({ page }) => {
  await page.goto("#/read/BSB/John/3");
  await expect(page.locator("#v1")).toBeVisible();
  // The fake has no Hebrew Bible: draw Hebrew the way a pane of OSHB does (`lang="he"`).
  await page.evaluate(() => {
    document
      .querySelector(".ml-scripture")
      ?.insertAdjacentHTML(
        "beforeend",
        '<div lang="he" dir="rtl"><span id="he">בְּרֵאשִׁית</span></div>',
      );
  });
  const family = () => page.locator("#he").evaluate((e) => getComputedStyle(e).fontFamily);
  const before = await family();
  await page.evaluate(() => document.documentElement.toggleAttribute("data-dyslexia", true));
  expect(await family()).toBe(before);
});

test.describe("on a 390 px phone, with the font on", () => {
  test.use({ viewport: { width: 390, height: 844 } });

  test("each search tab holds its own word", async ({ page }) => {
    await switchOn(page);
    await go(page, "#/search");
    for (const name of ["Phrase", "Strong", "Subject"]) {
      const tab = page.locator(".ml-seg__btn", { hasText: name });
      expect(await overflows(tab), name).toBeLessThanOrEqual(0);
    }
  });
});

test.describe("at the window's smallest width, 360 px, with the font on", () => {
  test.use({ viewport: { width: 360, height: 800 } });

  test("the passage button shows John 3 whole", async ({ page }) => {
    await switchOn(page);
    await go(page, "#/read/BSB/John/3");
    const label = page.locator(".reader-bar").getByText("John 3", { exact: true });
    expect(await overflows(label)).toBeLessThanOrEqual(0);
  });

  test("the Library's Remove buttons are inside the window", async ({ page }) => {
    await switchOn(page);
    await go(page, "#/library");
    for (const button of await page.getByRole("button", { name: /^Remove/ }).all()) {
      const box = await button.boundingBox();
      expect(box && box.x + box.width).toBeLessThanOrEqual(360);
    }
  });

  test("the Library's Remove buttons are inside their card", async ({ page }) => {
    await switchOn(page);
    await go(page, "#/library");
    for (const button of await page.getByRole("button", { name: /^Remove/ }).all()) {
      // How far the button reaches past the nearest box that cuts off what spills out of it.
      const cut = await button.evaluate((b) => {
        let box = b.parentElement;
        while (box && getComputedStyle(box).overflowX === "visible") box = box.parentElement;
        return box ? b.getBoundingClientRect().right - box.getBoundingClientRect().right : 0;
      });
      expect(cut).toBeLessThanOrEqual(0.5);
    }
  });
});

test("the Library's Remove buttons are inside their card at wider windows", async ({ page }) => {
  await switchOn(page);
  await go(page, "#/library");
  // 640 px and up has the side rail and the desktop row, which has the least room just past it.
  for (const width of [640, 700, 800, 900, 1024, 1280]) {
    await page.setViewportSize({ width, height: 800 });
    for (const button of await page.getByRole("button", { name: /^Remove/ }).all()) {
      const cut = await button.evaluate((b) => {
        let box = b.parentElement;
        while (box && getComputedStyle(box).overflowX === "visible") box = box.parentElement;
        return box ? b.getBoundingClientRect().right - box.getBoundingClientRect().right : 0;
      });
      expect(cut, `at ${width} px`).toBeLessThanOrEqual(0.5);
    }
  }
});

test("each search tab holds its own word past the phone width", async ({ page }) => {
  await switchOn(page);
  await go(page, "#/search");
  for (let width = 640; width <= 736; width += 8) {
    await page.setViewportSize({ width, height: 800 });
    for (const tab of await page.locator(".ml-seg__btn:visible").all()) {
      expect(await overflows(tab), `${await tab.textContent()} at ${width} px`).toBeLessThanOrEqual(
        0,
      );
    }
  }
});

const size = async (el: Locator) => (await el.boundingBox())?.width ?? 0;

test("the search tabs stay inside their box at 360 px", async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 800 });
  await switchOn(page);
  await go(page, "#/search");
  // How far the last tab reaches past the control, which cuts off what spills out of it.
  const cut = await page
    .locator(".ml-seg__btn", { hasText: /^Word$/ })
    .evaluate(
      (b) =>
        b.getBoundingClientRect().right - (b.parentElement?.getBoundingClientRect().right ?? 0),
    );
  expect(cut).toBeLessThanOrEqual(0.5);
});

test("the Single and Parallel buttons stay 44 px wide", async ({ page }) => {
  await page.setViewportSize({ width: 680, height: 800 });
  await switchOn(page);
  await go(page, "#/read/BSB/John/3");
  for (const name of ["Single", "Parallel"]) {
    const button = page.locator(".reader-bar").getByRole("button", { name, exact: true });
    expect(await size(button), name).toBeGreaterThanOrEqual(43.5);
  }
});

test("the Library's All filter stays 44 px wide", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await switchOn(page);
  await go(page, "#/library");
  await page.getByRole("button", { name: /Check for updates/ }).click();
  await page.getByRole("dialog").getByRole("button").last().click();
  const all = page.getByRole("button", { name: "All", exact: true });
  await expect(all).toBeVisible();
  expect(await size(all)).toBeGreaterThanOrEqual(43.5);
});
