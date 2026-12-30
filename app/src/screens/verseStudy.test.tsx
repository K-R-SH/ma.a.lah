import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { createFakeApi, type FakeOptions } from "@/ipc/fake";
import type { HighlightColour, Item, ItemKind } from "@/ipc/types";
import { violations } from "@/test/axe";
import { mockColorScheme, renderApp } from "@/test/render";

beforeEach(() => {
  localStorage.clear();
  mockColorScheme(false);
  // jsdom has no layout: an open menu asks what is under the pointer. Set here and not for every
  // test, because axe asks the same to see whether a dialog is open.
  document.elementFromPoint = () => null;
});
afterEach(() => {
  Reflect.deleteProperty(document, "elementFromPoint");
});

/** The chapter, once it has arrived (the title shows while it loads). */
const opened = async (name = "John 3") => {
  await screen.findByRole("heading", { level: 1, name });
  await waitFor(() => expect(screen.queryByText(/^Loading /)).toBeNull());
};

const item = (kind: ItemKind, verse: number, more: Partial<Item> = {}): Item => ({
  id: "",
  kind,
  module: "BSB",
  v11n: "",
  book: "John",
  chapter: 3,
  verse,
  endVerse: verse,
  text: "",
  refs: [],
  created: 0,
  updated: 0,
  ...more,
});

async function start(items: Item[] = [], options: FakeOptions = {}, route = "/read/BSB/John/3") {
  const api = createFakeApi(options);
  for (const i of items) await api.saveItem(i);
  const view = renderApp(api, route);
  await opened();
  return { api, ...view };
}

const number = (n: number) => screen.getByRole("button", { name: `Verse ${n}` });
const highlights = (container: HTMLElement, colour: HighlightColour) =>
  [...container.querySelectorAll(`.ml-hl--${colour}`)].map((e) => e.textContent).join("");
const all = async (api: Awaited<ReturnType<typeof start>>["api"]) => api.listItems({ query: "" });

describe("Verse marks in the text", () => {
  it("draws a highlight and the signs, and keeps the red letters", async () => {
    const { container } = await start([
      item("highlight", 3, { colour: "green" }),
      item("bookmark", 1),
      item("note", 2, { text: "A thought" }),
    ]);
    expect(await screen.findByRole("img", { name: "Highlighted green" })).toBeInTheDocument();
    expect(screen.getByRole("img", { name: "Bookmarked" })).toBeInTheDocument();
    expect(screen.getByRole("img", { name: "Has a note" })).toBeInTheDocument();
    expect(highlights(container, "green")).toMatch(/Jesus answered him.*born again/);
    expect(highlights(container, "green")).not.toMatch(/Nicodemus/);
    expect(container.querySelector(".ml-hl--green .ml-rl")?.textContent).toMatch(/born again/);
    // A heading is in no verse's highlight.
    expect(container.querySelector("h2 .ml-hl")).toBeNull();
    expect(await violations(container)).toEqual([]);
  });

  it("keeps the marks and takes away the menu while verse numbers are hidden", async () => {
    const { container } = await start([item("highlight", 3, { colour: "pink" })], {
      settings: { verseNumbers: false },
    });
    await waitFor(() => expect(highlights(container, "pink")).toMatch(/born again/));
    expect(screen.queryByRole("button", { name: /^Verse/ })).toBeNull();
  });

  it("marks each line of poetry", async () => {
    const api = createFakeApi();
    await api.saveItem(item("highlight", 4, { book: "Ps", chapter: 23, colour: "blue" }));
    const { container } = renderApp(api, "/read/BSB/Ps/23");
    await opened("Psalms 23");
    await waitFor(() => expect(container.querySelector(".ml-hl--blue")).not.toBeNull());
    expect(await violations(container)).toEqual([]);
  });
});

describe("Verse menu", () => {
  it("adds a bookmark, takes it away and brings it back with Undo", async () => {
    await start();
    await userEvent.click(number(2));
    const menu = await screen.findByRole("menu", { name: "John 3:2" });
    expect(number(2)).toHaveAttribute("aria-expanded", "true");
    await userEvent.click(within(menu).getByRole("menuitem", { name: "Bookmark" }));
    expect(await screen.findByRole("img", { name: "Bookmarked" })).toBeInTheDocument();

    await userEvent.click(number(2));
    await userEvent.click(await screen.findByRole("menuitem", { name: "Remove bookmark" }));
    await waitFor(() => expect(screen.queryByRole("img", { name: "Bookmarked" })).toBeNull());
    await userEvent.click(await screen.findByRole("button", { name: "Undo" }));
    expect(await screen.findByRole("img", { name: "Bookmarked" })).toBeInTheDocument();
  });

  it("highlights, changes the colour and removes the highlight", async () => {
    const { api, container } = await start();
    await userEvent.click(number(3));
    await userEvent.click(await screen.findByRole("menuitemradio", { name: "Highlight yellow" }));
    await waitFor(() => expect(highlights(container, "yellow")).toMatch(/born again/));
    await userEvent.click(number(3));
    expect(await screen.findByRole("menuitemradio", { name: "Highlight yellow" })).toHaveAttribute(
      "aria-checked",
      "true",
    );
    await userEvent.click(screen.getByRole("menuitemradio", { name: "Highlight blue" }));
    await waitFor(() => expect(highlights(container, "blue")).toMatch(/born again/));
    expect(await all(api)).toHaveLength(1);
    await userEvent.click(number(3));
    await userEvent.click(await screen.findByRole("menuitem", { name: "Remove highlight" }));
    await waitFor(() => expect(container.querySelector(".ml-hl")).toBeNull());
  });

  it("works from the keyboard: one tab stop, arrows, Enter and Escape", async () => {
    await start();
    expect(number(1)).not.toHaveAttribute("tabindex");
    expect(number(2)).toHaveAttribute("tabindex", "-1");
    number(1).focus();
    await userEvent.keyboard("{ArrowRight}");
    expect(number(2)).toHaveFocus();
    expect(number(2)).not.toHaveAttribute("tabindex");
    expect(number(1)).toHaveAttribute("tabindex", "-1");
    await userEvent.keyboard("{Enter}");
    const menu = await screen.findByRole("menu", { name: "John 3:2" });
    await waitFor(() => expect(menu).toHaveFocus());
    await userEvent.keyboard("{Escape}");
    await waitFor(() => expect(screen.queryByRole("menu")).toBeNull());
    expect(number(2)).toHaveFocus();
    expect(number(2)).toHaveAttribute("aria-expanded", "false");
  });

  it("is a sheet on a phone", async () => {
    mockColorScheme(false, true);
    Reflect.deleteProperty(document, "elementFromPoint");
    const { container } = await start();
    await userEvent.click(number(2));
    const sheet = await screen.findByRole("dialog", { name: "John 3:2" });
    expect(await violations(document.body)).toEqual([]);
    await userEvent.click(within(sheet).getByRole("button", { name: "Highlight pink" }));
    await waitFor(() => expect(highlights(container, "pink")).toMatch(/He came to Jesus/));
  });
});

describe("Notes from the Reader", () => {
  it("writes a note and changes it", async () => {
    const { api } = await start();
    await userEvent.click(number(3));
    await userEvent.click(await screen.findByRole("menuitem", { name: "Add note" }));
    const dialog = await screen.findByRole("dialog", { name: "John 3:3" });
    expect(dialog).toHaveTextContent("Jesus answered him, “Unless one is born again");
    expect(within(dialog).getByRole("button", { name: "Save" })).toBeDisabled();
    await userEvent.type(within(dialog).getByLabelText("Your note"), "From above");
    await userEvent.click(within(dialog).getByRole("button", { name: "Save" }));
    expect(await screen.findByRole("img", { name: "Has a note" })).toBeInTheDocument();
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    await waitFor(() => expect(number(3)).toHaveFocus());

    await userEvent.click(number(3));
    await userEvent.click(await screen.findByRole("menuitem", { name: "Edit note" }));
    const box = await screen.findByLabelText("Your note");
    expect(box).toHaveValue("From above");
    await userEvent.type(box, " too");
    await userEvent.click(screen.getByRole("button", { name: "Save" }));
    await waitFor(async () => expect((await all(api))[0]?.text).toBe("From above too"));
  });

  it("deletes a note and brings it back with Undo", async () => {
    await start([item("note", 3, { text: "From above" })]);
    await screen.findByRole("img", { name: "Has a note" });
    await userEvent.click(number(3));
    await userEvent.click(await screen.findByRole("menuitem", { name: "Edit note" }));
    await userEvent.click(await screen.findByRole("button", { name: "Delete note" }));
    await waitFor(() => expect(screen.queryByRole("img", { name: "Has a note" })).toBeNull());
    await userEvent.click(await screen.findByRole("button", { name: "Undo" }));
    expect(await screen.findByRole("img", { name: "Has a note" })).toBeInTheDocument();
  });

  it("asks before it throws unsaved words away", async () => {
    const { api } = await start();
    await userEvent.click(number(3));
    await userEvent.click(await screen.findByRole("menuitem", { name: "Add note" }));
    await userEvent.type(await screen.findByLabelText("Your note"), "Half a thought");
    await userEvent.keyboard("{Escape}");
    const ask = await screen.findByRole("dialog", { name: "Discard your changes?" });
    await userEvent.click(within(ask).getByRole("button", { name: "Keep editing" }));
    expect(screen.getByLabelText("Your note")).toHaveValue("Half a thought");
    await userEvent.keyboard("{Escape}");
    await userEvent.click(await screen.findByRole("button", { name: "Discard" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(await all(api)).toHaveLength(0);
  });

  it("adds a note from the word panel, for the verse of the word", async () => {
    const { api } = await start([], { settings: { studyMarks: true } });
    await userEvent.click(screen.getByRole("button", { name: "again" }));
    const panel = screen.getByRole("region", { name: "Word study" });
    await userEvent.click(within(panel).getByRole("button", { name: "Add note" }));
    const dialog = await screen.findByRole("dialog", { name: "John 3:4" });
    await userEvent.type(within(dialog).getByLabelText("Your note"), "Born");
    await userEvent.click(within(dialog).getByRole("button", { name: "Save" }));
    await waitFor(async () => expect((await all(api))[0]?.verse).toBe(4));
  });
});

describe("Verse marks in Parallel", () => {
  it("marks every version that shows the verse, and saves from either", async () => {
    const api = createFakeApi();
    await api.saveItem(item("highlight", 2, { colour: "yellow" }));
    const { container } = renderApp(api, "/read/BSB/John/3?with=KJV");
    await opened();
    const numbers = () => screen.getAllByRole("button", { name: "Verse 2" });
    await waitFor(() =>
      expect(screen.getAllByRole("img", { name: "Highlighted yellow" })).toHaveLength(2),
    );
    // One tab stop for each version.
    expect(container.querySelectorAll('button[data-verse]:not([tabindex="-1"])')).toHaveLength(2);
    await userEvent.click(numbers()[1] as HTMLElement);
    await userEvent.click(await screen.findByRole("menuitem", { name: "Bookmark" }));
    await waitFor(() => expect(screen.getAllByRole("img", { name: "Bookmarked" })).toHaveLength(2));
    expect((await api.listItems({ kind: "bookmark", query: "" }))[0]?.module).toBe("KJV");
  });
});
