// Accessibility check in a real browser: axe-core, with colour contrast on, over the built app.
//
// jsdom (the unit tests) has no layout and no real colours, so it cannot measure contrast. This
// script serves `dist` (run `pnpm build` first), opens each screen in Chromium with the in-memory
// fake of the commands (the same as `pnpm dev`), and checks it at a desktop and a phone width,
// in the light and the dark theme. Any violation prints and the exit code is 1.
//
// `CHROMIUM_PATH` picks the browser binary; without it Playwright's own (`playwright install`).
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { chromium } from "playwright";
import { preview } from "vite";

const require = createRequire(import.meta.url);
const axeSource = readFileSync(require.resolve("axe-core/axe.min.js"), "utf8");

const out = (text) => process.stdout.write(`${text}\n`);

const WIDTHS = [
  { name: "desktop", width: 1280, height: 800 },
  { name: "phone", width: 390, height: 844 },
];
const THEMES = ["light", "dark"];

/** Study marks on, a word chosen, and its entry on show (docked under the text). */
async function openWord(page) {
  await page.getByRole("button", { name: "Study marks" }).click();
  await page.getByRole("button", { name: "again" }).click();
  await page.getByText("ἄνωθεν").first().waitFor();
}

/** Accept the notice and wait for what the repositories offer. */
async function getLists(page) {
  await page.getByRole("button", { name: "Get the lists" }).click();
  await page.getByRole("button", { name: "Continue" }).click();
  await page.getByText("American Standard Version").waitFor();
}

/** Each screen: where to go, and what to do to show the state to check. */
const SCREENS = [
  { name: "Reader", hash: "#/read/BSB/John/3?v=2" },
  {
    name: "Reader with Study marks",
    hash: "#/read/BSB/John/3",
    act: (page) => page.getByRole("button", { name: "Study marks" }).click(),
  },
  {
    name: "Verse menu over marked verses",
    hash: "#/read/BSB/John/3",
    act: async (page) => {
      for (const [verse, colour] of ["yellow", "green", "blue", "pink"].entries()) {
        await page.getByRole("button", { name: `Verse ${verse + 1}`, exact: true }).click();
        await page.locator(`[aria-label="Highlight ${colour}"]`).click();
      }
      await page.getByRole("button", { name: "Verse 3", exact: true }).click();
    },
    wait: "[aria-label='Remove highlight']",
  },
  {
    name: "Notes, with a note open",
    hash: "#/notes",
    act: async (page) => {
      await page.getByRole("button", { name: "New note" }).click();
      await page.getByRole("textbox", { name: "Reference" }).fill("John 3:3");
      await page.keyboard.press("Enter");
      await page.getByRole("textbox", { name: "Your note" }).fill("Born again");
      await page.getByRole("button", { name: "Save", exact: true }).click();
    },
    // Only a saved note has it; a phone hides the list once a note is open.
    wait: "button:has-text('Delete note')",
  },
  {
    name: "Cross-references with a preview",
    hash: "#/read/BSB/John/3",
    act: async (page) => {
      await page.getByRole("button", { name: "Verse 3", exact: true }).click();
      // A menu item, or on a phone a button of the sheet.
      await page.getByText("Cross-references", { exact: true }).click();
      await page.getByRole("button", { name: /^Matthew 4:4/ }).click();
    },
    wait: "text=Open passage",
  },
  {
    name: "Go to passage",
    hash: "#/read/BSB/John/3?v=16",
    act: (page) => page.getByRole("button", { name: /Go to a passage/ }).click(),
    wait: "[role=dialog] input",
  },
  {
    name: "Version dialog",
    hash: "#/read/BSB/John/3",
    act: (page) => page.getByRole("button", { name: /Change version/ }).click(),
    wait: "[role=dialog]",
  },
  {
    name: "Word study, Lexicon",
    hash: "#/read/BSB/John/3",
    act: openWord,
  },
  {
    name: "Word study, Morphology",
    hash: "#/read/BSB/John/3",
    act: async (page) => {
      await openWord(page);
      await page.getByRole("tab", { name: "Morphology" }).click();
      await page.getByText("An invented", { exact: true }).waitFor();
    },
  },
  {
    name: "Word study, pointer on Search",
    hash: "#/read/BSB/John/3",
    act: async (page) => {
      await openWord(page);
      await page.getByRole("link", { name: /^Search G/ }).hover();
    },
  },
  {
    // A real click: a style that turns the pointer off on a word only shows in a browser.
    name: "Parallel, word study",
    hash: "#/read/BSB/John/3?with=KJV",
    act: async (page) => {
      await page.getByRole("button", { name: "Study marks" }).click();
      await page.locator(".ml-sw[role=button]").first().click({ timeout: 5000 });
      await page.getByRole("region", { name: "Word study" }).waitFor();
    },
    wide: true,
  },
  // Side by side is for wide windows; on a phone the address opens the Reader (design: M4).
  { name: "Parallel", hash: "#/read/BSB/John/3?with=KJV&v=2" },
  {
    name: "Interleaved, View menu",
    hash: "#/read/BSB/John/3?with=KJV&view=interleaved&diff=1",
    act: async (page) => {
      await page.getByRole("button", { name: /^View:/ }).click();
      await page.getByRole("menu").waitFor();
    },
    wide: true,
  },
  {
    name: "Parallel with Study marks",
    hash: "#/read/BSB/John/3?with=KJV",
    act: (page) => page.getByRole("button", { name: "Study marks" }).click(),
  },
  {
    name: "Parallel, change a version",
    hash: "#/read/BSB/John/3?with=KJV",
    act: (page) => page.getByRole("button", { name: /^Pane 2/ }).click(),
    wait: "[role=dialog]",
    wide: true,
  },
  { name: "Search, nothing typed", hash: "#/search" },
  { name: "Search, results", hash: "#/search?q=born+again&mode=phrase" },
  { name: "Search, a number", hash: "#/search?q=G509&mode=strongs" },
  { name: "Search, several Bibles", hash: "#/search?q=born&in=BSB,KJV" },
  { name: "Search, nothing found", hash: "#/search?q=zebra" },
  { name: "Search, pages", hash: "#/search?q=light&page=3", wait: ".ml-pages" },
  { name: "Search, a reference", hash: "#/search?q=John+3%3A3", wait: "text=Go to John 3:3" },
  {
    name: "Search, a menu open",
    hash: "#/search?q=born",
    act: (page) => page.getByRole("combobox", { name: "Part of the Bible" }).click(),
    wait: "[role=listbox]",
  },
  {
    name: "Search, range not understood",
    hash: "#/search?q=born&scope=nowhere",
    wait: "[aria-invalid]",
  },
  { name: "Search, a subject not typed", hash: "#/search?mode=subject" },
  {
    name: "Search, a subject",
    hash: "#/search?q=birth&mode=subject&in=KJV&open=0",
    wait: "text=Headings in KJV",
  },
  {
    name: "Search, many topics",
    hash: "#/search?q=lamp&mode=subject",
    wait: ".ml-pages",
  },
  { name: "Search, not a number", hash: "#/search?q=509&mode=strongs", wait: ".ml-banner" },
  {
    name: "Search, words suggested",
    hash: "#/search?mode=word&lang=el",
    act: (page) => page.getByRole("combobox", { name: "Search for" }).pressSequentially("gennao"),
    wait: "[role=option]",
  },
  {
    name: "Search, a word",
    hash: "#/search?q=G1080+G509&mode=word&lang=el&of=G1080&in=KJV",
    wait: "text=Forms",
  },
  {
    name: "Search, no such word",
    hash: "#/search?mode=word&lang=he",
    act: (page) => page.getByRole("combobox", { name: "Search for" }).pressSequentially("tovx"),
    wait: "text=matches",
  },
  { name: "Library", hash: "#/library" },
  {
    name: "Library, before connecting",
    hash: "#/library",
    act: (page) => page.getByRole("button", { name: "Get the lists" }).click(),
    wait: "[role=dialog]",
  },
  { name: "Library, available", hash: "#/library", act: getLists },
  {
    name: "Library, update",
    hash: "#/library",
    act: async (page) => {
      await getLists(page);
      await page.getByRole("button", { name: "Update King James Version" }).click();
    },
    wait: "[role=dialog]",
  },
  {
    name: "Library, add repository",
    hash: "#/library",
    act: (page) => page.getByRole("button", { name: "Add repository" }).click(),
    wait: "[role=dialog]",
  },
  {
    name: "Library, toast",
    hash: "#/library",
    act: (page) => page.getByRole("button", { name: "Choose zip file…" }).click(),
    wait: ".ml-toast",
  },
  {
    // Side by side is for wide windows.
    name: "Parallel, why no more versions",
    hash: "#/read/BSB/John/3?with=KJV,WEB,ASV",
    act: (page) => page.getByRole("button", { name: "Why no version can be added" }).click(),
    wait: ".ml-popover",
    wide: true,
  },
  {
    name: "Reader, grammar",
    hash: "#/read/BSB/John/3",
    act: (page) => page.getByRole("button", { name: "Grammar" }).click(),
    wait: "[aria-label='Grammar key']",
  },
  {
    name: "Parallel, grammar",
    hash: "#/read/BSB/John/3?with=KJV",
    act: (page) => page.getByRole("button", { name: "Grammar" }).click(),
    wait: "[aria-label='Grammar key']",
  },
  {
    name: "Reader, grammar marks",
    hash: "#/read/BSB/John/3",
    act: async (page) => {
      await page.getByRole("button", { name: "Grammar" }).click();
      await page.getByRole("button", { name: "Change marks" }).click();
      await page
        .getByRole("button", { name: "Voice and swap…" })
        .or(page.getByRole("button", { name: "Voice", exact: true }))
        .click();
      await page.getByRole("switch", { name: "Passive tint" }).click();
      await page.getByRole("button", { name: "Nouns", exact: true }).click();
      await page.getByRole("switch", { name: "Colour nouns by gender" }).click();
    },
    wait: "[role=dialog]",
  },
  {
    name: "Reader, colour picker",
    hash: "#/read/BSB/John/3",
    act: async (page) => {
      await page.getByRole("button", { name: "Grammar" }).click();
      await page.getByRole("button", { name: "Change marks" }).click();
      // A wide window shows the colours beside the lines; a phone has a tab for them.
      const colours = page.getByRole("button", { name: "Colours", exact: true });
      if (await colours.count()) await colours.click();
      await page.getByRole("button", { name: "Indicative colour: Ink" }).click();
      await page.getByRole("button", { name: "Custom colour…" }).click();
    },
    wait: "[data-scope=color-picker][data-part=area]",
  },
  { name: "Settings", hash: "#/settings" },
  { name: "Help", hash: "#/help" },
];

/** Wait until nothing is animating, so that a fading dialog is not measured half transparent. */
// A finished transition stays listed on a row that is off screen (`content-visibility`).
const still = (page) =>
  page.waitForFunction(
    () => document.getAnimations().every((a) => a.playState === "finished"),
    undefined,
    { timeout: 10000 },
  );

async function check(browser, url, size, theme, screen) {
  const context = await browser.newContext({
    viewport: { width: size.width, height: size.height },
    colorScheme: theme,
  });
  const page = await context.newPage();
  try {
    await page.goto(url + screen.hash);
    await page.waitForSelector("main");
    if (/^(Reader|Parallel)/.test(screen.name)) await page.waitForSelector("article");
    if (screen.act) await screen.act(page);
    if (screen.wait) await page.waitForSelector(screen.wait);
    await still(page);
    await page.addScriptTag({ content: axeSource });
    return await page.evaluate(async () => {
      const result = await window.axe.run(document);
      return result.violations.flatMap((v) =>
        v.nodes.map((n) => `${v.id}: ${n.html.slice(0, 100)} => ${n.failureSummary}`),
      );
    });
  } finally {
    await context.close();
  }
}

const server = await preview({ preview: { port: 4173, strictPort: true, host: "127.0.0.1" } });
const url = "http://127.0.0.1:4173/";
const browser = await chromium.launch({ executablePath: process.env.CHROMIUM_PATH || undefined });
let failed = 0;
let checked = 0;
try {
  for (const size of WIDTHS) {
    for (const theme of THEMES) {
      for (const screen of SCREENS) {
        if (screen.wide && size.width < 640) continue;
        const found = await check(browser, url, size, theme, screen);
        checked += 1;
        const label = `${size.name} ${size.width}px, ${theme}, ${screen.name}`;
        if (found.length === 0) {
          out(`ok    ${label}`);
        } else {
          failed += found.length;
          out(`FAIL  ${label}`);
          for (const line of found) out(`        ${line}`);
        }
      }
    }
  }
} finally {
  await browser.close();
  await new Promise((resolve) => server.httpServer.close(resolve));
}
out(`${checked} screens checked, ${failed} violations`);
process.exit(failed === 0 ? 0 : 1);
