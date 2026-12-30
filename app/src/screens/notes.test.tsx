import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, test, vi } from "vitest";
import { createFakeApi } from "@/ipc/fake";
import type { Item } from "@/ipc/types";
import { violations } from "../test/axe";
import { mockColorScheme, renderApp } from "../test/render";

// Ark asks what is under the pointer, which jsdom cannot say. Set by the tests that press
// outside a dialog, and taken away again: axe asks too, and must get its own answer.
afterEach(() => {
  Reflect.deleteProperty(document, "elementFromPoint");
});
const noPointer = () => {
  document.elementFromPoint = () => null;
};

const item = (patch: Partial<Item>): Item => ({
  id: "",
  kind: "note",
  module: "BSB",
  v11n: "",
  book: "John",
  chapter: 3,
  verse: 3,
  endVerse: 3,
  text: "",
  refs: [],
  created: 0,
  updated: 0,
  ...patch,
});

async function seeded() {
  const api = createFakeApi();
  await api.saveItem(item({ kind: "highlight", verse: 16, endVerse: 16, colour: "yellow" }));
  await api.saveItem(item({ kind: "bookmark", verse: 2, endVerse: 2 }));
  await api.saveItem(item({ text: "Born again, or from above?" }));
  return api;
}

const rows = () =>
  within(screen.getByRole("region", { name: "Your notes and bookmarks" }))
    .queryAllByRole("listitem")
    .map((li) => li.textContent);
const detail = (name: string) => screen.findByRole("article", { name });
const field = () => screen.getByRole("textbox", { name: "Your note" });

test("lists the newest first, filters by kind, searches, and passes axe", async () => {
  const user = userEvent.setup();
  renderApp(await seeded(), "/notes");
  await detail("Note on John 3:3");
  expect(rows()).toEqual([
    expect.stringContaining("Born again"),
    expect.stringContaining("Bookmark"),
    expect.stringContaining("Highlight"),
  ]);
  expect(await violations(document.body)).toEqual([]);

  await user.click(screen.getByRole("radio", { name: "Bookmarks" }));
  await vi.waitFor(() => expect(rows()).toHaveLength(1));
  // Pressing the chosen kind again keeps it.
  await user.click(screen.getByRole("radio", { name: "Bookmarks" }));
  expect(rows()).toHaveLength(1);

  await user.click(screen.getByRole("radio", { name: "All" }));
  await user.type(screen.getByRole("searchbox", { name: "Search your notes" }), "above");
  await vi.waitFor(() => expect(rows()).toHaveLength(1));
  await user.type(screen.getByRole("searchbox", { name: "Search your notes" }), "zzz");
  expect(await screen.findByText("Nothing matches.")).toBeInTheDocument();
});

test("edits a note, adds and removes a reference, and saves", async () => {
  noPointer();
  const user = userEvent.setup();
  const api = await seeded();
  renderApp(api, "/notes");
  await detail("Note on John 3:3");
  const save = () => screen.getByRole("button", { name: "Save" });
  expect(save()).toBeDisabled();

  await user.click(screen.getByRole("button", { name: "Add reference" }));
  await user.type(screen.getByRole("textbox", { name: "Reference" }), "John 3:16-17");
  await user.click(screen.getByRole("button", { name: "Add" }));
  await user.click(await screen.findByRole("button", { name: "Add reference" }));
  await user.type(screen.getByRole("textbox", { name: "Reference" }), "John 1:3{Enter}");
  await user.click(screen.getByRole("button", { name: "Remove the reference John 1:3" }));
  await user.type(field(), " Both.");
  await user.click(save());

  await vi.waitFor(() => expect(save()).toBeDisabled());
  const [note] = await api.listItems({ kind: "note", query: "" });
  expect(note?.text).toBe("Born again, or from above? Both.");
  expect(note?.refs).toEqual([{ v11n: "KJV", osis: "John.3.16-John.3.17" }]);

  await user.click(screen.getByRole("button", { name: "John 3:16-17" }));
  expect(await screen.findByRole("heading", { level: 1, name: "John 3" })).toBeInTheDocument();
});

test("asks before discarding, and keeps the edit while elsewhere", async () => {
  noPointer();
  const user = userEvent.setup();
  renderApp(await seeded(), "/notes");
  await detail("Note on John 3:3");
  await user.type(field(), " More.");

  // Another screen and back: nothing is lost.
  const rail = screen.getAllByRole("navigation", { name: "Main" })[0] as HTMLElement;
  await user.click(within(rail).getByRole("link", { name: "Library" }));
  await user.click(within(rail).getByRole("link", { name: "Notes & bookmarks" }));
  await detail("Note on John 3:3");
  expect(field()).toHaveValue("Born again, or from above? More.");

  const bookmark = () => screen.getByRole("button", { name: /John 3:2\s*Bookmark/ });
  await user.click(bookmark());
  await user.click(screen.getByRole("button", { name: "Keep editing" }));
  expect(field()).toHaveValue("Born again, or from above? More.");
  await user.click(bookmark());
  await user.click(screen.getByRole("button", { name: "Discard" }));
  await detail("Bookmark on John 3:2");
  await user.click(screen.getByRole("button", { name: /John 3:3\s*Note/ }));
  await detail("Note on John 3:3");
  expect(field()).toHaveValue("Born again, or from above?");
});

test("changes a highlight's colour, and deletes with Undo", async () => {
  noPointer();
  const user = userEvent.setup();
  const api = await seeded();
  renderApp(api, "/notes");
  await detail("Note on John 3:3");
  await user.click(screen.getByRole("button", { name: /John 3:16\s*Highlight/ }));
  await detail("Highlight on John 3:16");
  await user.click(screen.getByRole("button", { name: "Highlight blue" }));
  await user.click(screen.getByRole("button", { name: "Save" }));
  await vi.waitFor(async () =>
    expect((await api.listItems({ kind: "highlight", query: "" }))[0]?.colour).toBe("blue"),
  );
  await user.click(screen.getByRole("button", { name: "Delete highlight" }));
  await vi.waitFor(() => expect(rows()).toHaveLength(2));
  await user.click(await screen.findByRole("button", { name: "Undo" }));
  await vi.waitFor(() => expect(rows()).toHaveLength(3));
});

test("starts a note on a typed reference", async () => {
  const user = userEvent.setup();
  const api = createFakeApi();
  renderApp(api, "/notes");
  expect(await screen.findByRole("heading", { name: "Nothing kept yet" })).toBeInTheDocument();
  expect(await violations(document.body)).toEqual([]);
  noPointer();
  await user.click(screen.getByRole("button", { name: "New note" }));
  const reference = () => screen.getByRole("textbox", { name: "Reference" });
  await user.type(reference(), "John 3{Enter}");
  expect(await screen.findByRole("alert")).toHaveTextContent("Add a verse");
  await user.type(reference(), ":5{Enter}");
  await detail("Note on John 3:5");
  await user.type(field(), "Water and Spirit");
  await user.click(screen.getByRole("button", { name: "Save" }));
  await vi.waitFor(() => expect(rows()).toHaveLength(1));
  await screen.findByRole("button", { name: "Delete note" });
});

test("exports and imports from the menu", async () => {
  noPointer();
  const user = userEvent.setup();
  renderApp(await seeded(), "/notes");
  await detail("Note on John 3:3");
  for (const [choice, said] of [
    ["Export notes…", "Exported 3 items"],
    ["Import notes…", "Import done: 0 added, 0 updated, 3 already there"],
  ] as const) {
    await user.click(screen.getByRole("button", { name: "Export and import" }));
    await user.click(await screen.findByRole("menuitem", { name: choice }));
    expect(await screen.findByText(said)).toBeInTheDocument();
  }
});

test("on a phone shows the list, then one item with a way back", async () => {
  mockColorScheme(false, true);
  const user = userEvent.setup();
  renderApp(await seeded(), "/notes");
  await user.click(await screen.findByRole("button", { name: /John 3:3\s*Note/ }));
  await detail("Note on John 3:3");
  expect(screen.queryByRole("region", { name: "Your notes and bookmarks" })).toBeNull();
  await user.click(screen.getByRole("button", { name: "Back to the list" }));
  expect(screen.getByRole("region", { name: "Your notes and bookmarks" })).toBeInTheDocument();
});

test("offers the places visited in the Go to passage dialog", async () => {
  noPointer();
  const user = userEvent.setup();
  const api = createFakeApi();
  await api.recordPlace("BSB", { book: "John", chapter: 1 });
  renderApp(api, "/read/BSB/John/3");
  await user.click(await screen.findByRole("button", { name: /John 3/ }));
  const recent = await screen.findByRole("region", { name: "Recent" });
  await user.click(within(recent).getByRole("button", { name: "John 1" }));
  expect(await screen.findByRole("heading", { level: 1, name: "John 1" })).toBeInTheDocument();
  // The chapter left open long enough joins the list.
  await vi.waitFor(async () => expect((await api.recentPlaces("BSB"))[0]?.chapter).toBe(1), {
    timeout: 4000,
  });
}, 15_000);
