import { defineConfig, devices } from "@playwright/test";

// End-to-end tests: real clicks in a real browser over the built app, with the in-memory fake of
// the commands (the same as `pnpm dev`). Run `pnpm build` first. The unit tests run in jsdom,
// which has no styles or layout, so a style that stops a click only shows here.
//
// `CHROMIUM_PATH` picks the browser binary; without it Playwright's own (`playwright install`).
const executablePath = process.env["CHROMIUM_PATH"];

export default defineConfig({
  testDir: "e2e/tests",
  fullyParallel: true,
  forbidOnly: !!process.env["CI"],
  reporter: "list",
  use: {
    ...devices["Desktop Chrome"],
    baseURL: "http://127.0.0.1:4175/",
    launchOptions: executablePath ? { executablePath } : {},
  },
  webServer: {
    command: "pnpm preview --host 127.0.0.1 --port 4175 --strictPort",
    url: "http://127.0.0.1:4175/",
    reuseExistingServer: !process.env["CI"],
  },
});
