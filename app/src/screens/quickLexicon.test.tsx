import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { PAUSE } from "@/components/reader/useQuickLexicon";
import { createFakeApi } from "@/ipc/fake";
import { violations } from "@/test/axe";
import { mockColorScheme, renderApp } from "@/test/render";

beforeEach(() => {
  localStorage.clear();
  mockColorScheme(false);
});

const on = { settings: { studyMarks: true } };

const start = async (options: Parameters<typeof createFakeApi>[0] = on) => {
  renderApp(createFakeApi(options), "/read/BSB/John/3");
  return screen.findByRole("button", { name: "again" });
};

const popup = () => screen.findByRole("dialog", { name: "Quick lexicon" }, { timeout: PAUSE * 5 });
const panel = () => screen.queryByRole("region", { name: "Word study" });
const gone = () =>
  waitFor(() => expect(screen.queryByRole("dialog", { name: "Quick lexicon" })).toBeNull());
/** Longer than the popup waits before it shows. */
const pause = () => act(() => new Promise((done) => setTimeout(done, PAUSE * 2)));

/** A finger: the browser says so before the click. */
const tap = (el: HTMLElement) => {
  fireEvent.pointerDown(el, { pointerType: "touch" });
  fireEvent.click(el, { detail: 1 });
};

describe("Quick lexicon", () => {
  it("shows a word the pointer rests on, and More opens the panel", async () => {
    const again = await start();
    await userEvent.hover(again);
    const shown = await popup();
    expect(await within(shown).findByText("ἄνωθεν")).toBeInTheDocument();
    expect(within(shown).getByText("G509")).toBeInTheDocument();
    expect(await within(shown).findByText(/From above/)).toBeInTheDocument();
    expect(panel()).toBeNull();
    expect(await violations(document.body)).toEqual([]);
    await userEvent.click(within(shown).getByRole("button", { name: "More" }));
    expect(panel()).not.toBeNull();
    await gone();
  });

  it("goes when the pointer leaves, and stays while it is inside", async () => {
    const again = await start();
    await userEvent.hover(again);
    const shown = await popup();
    await userEvent.hover(shown);
    await pause();
    expect(shown).toBeInTheDocument();
    await userEvent.unhover(shown);
    await gone();
  });

  it("opens the panel at once on a click", async () => {
    const again = await start();
    await userEvent.click(again);
    expect(panel()).not.toBeNull();
    await pause();
    expect(screen.queryByRole("dialog", { name: "Quick lexicon" })).toBeNull();
  });

  it("shows on a first tap and opens the panel on the second", async () => {
    const again = await start();
    tap(again);
    await popup();
    expect(panel()).toBeNull();
    tap(again);
    expect(panel()).not.toBeNull();
    await gone();
  });

  it("follows the keyboard, closes on Escape and leaves the focus", async () => {
    const again = await start();
    fireEvent.keyDown(document.body, { key: "Tab" });
    act(() => again.focus());
    await popup();
    await userEvent.keyboard("{Escape}");
    await gone();
    expect(again).toHaveFocus();
  });

  it("is off with its switch: one tap opens the panel", async () => {
    const again = await start({ settings: { studyMarks: true, quickLexicon: false } });
    await userEvent.hover(again);
    await pause();
    expect(screen.queryByRole("dialog", { name: "Quick lexicon" })).toBeNull();
    tap(again);
    expect(panel()).not.toBeNull();
  });
});
