import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useNavigate } from "react-router-dom";
import { afterEach, describe, expect, test, vi } from "vitest";
import { createFakeApi } from "@/ipc/fake";
import type { Item } from "@/ipc/types";
import { mockColorScheme, renderApp } from "../test/render";

const realMatchMedia = window.matchMedia;
afterEach(() => {
  window.matchMedia = realMatchMedia;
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
const detail = (name: string) => screen.findByRole("article", { name });
const field = () => screen.getByRole("textbox", { name: "Your note" });
const rail = () => screen.getAllByRole("navigation", { name: "Main" })[0] as HTMLElement;
const list = () => screen.getByRole("region", { name: "Your notes and bookmarks" });
const goTo = (name: string) => within(rail()).getByRole("link", { name });
const goNotes = () => screen.getAllByRole("link", { name: /^Notes/ })[0] as HTMLElement;

function BackButton() {
  const navigate = useNavigate();
  return (
    <button type="button" onClick={() => navigate(-1)}>
      test back
    </button>
  );
}

describe("unsaved edits", () => {
  test("phone: a note with unsaved edits can be opened again without discarding them", async () => {
    mockColorScheme(false, true);
    noPointer();
    const user = userEvent.setup();
    const api = createFakeApi();
    await api.saveItem(item({ text: "Stored" }));
    renderApp(api, "/notes");
    await user.click(await screen.findByRole("button", { name: /John 3:3\s*Note/ }));
    await detail("Note on John 3:3");
    await user.type(field(), " and unsaved");
    await user.click(screen.getAllByRole("link", { name: /^Library/ })[0] as HTMLElement);
    await user.click(goNotes());
    // Open the same note again, unless the screen already shows it.
    await screen.findByRole("heading", { name: /Notes & bookmarks|John 3:3/ });
    const row = screen.queryByRole("button", { name: /John 3:3\s*Note/ });
    if (row) await user.click(row);
    expect(screen.queryByRole("dialog", { name: "Discard your changes?" })).toBeNull();
    expect(field()).toHaveValue("Stored and unsaved");
  });

  test("phone: a new, unsaved note can be reached again after visiting another screen", async () => {
    mockColorScheme(false, true);
    noPointer();
    const user = userEvent.setup();
    renderApp(createFakeApi(), "/notes");
    await user.click(await screen.findByRole("button", { name: "New note" }));
    await user.type(screen.getByRole("textbox", { name: "Reference" }), "John 3:5{Enter}");
    await detail("Note on John 3:5");
    await user.type(field(), "Half written");
    await user.click(screen.getAllByRole("link", { name: /^Library/ })[0] as HTMLElement);
    await user.click(goNotes());
    await screen.findByRole("heading", { name: /Notes & bookmarks|John 3:5/ });
    expect(screen.queryByRole("textbox", { name: "Your note" })).not.toBeNull();
  });

  test("Back to another note and typing there does not silently drop the first edit", async () => {
    noPointer();
    const user = userEvent.setup();
    const api = createFakeApi();
    await api.saveItem(item({ verse: 3, endVerse: 3, text: "Alpha" }));
    await api.saveItem(item({ verse: 4, endVerse: 4, text: "Beta" }));
    renderApp(api, "/notes", <BackButton />);
    await detail("Note on John 3:4");
    await user.click(within(list()).getByRole("button", { name: /John 3:3/ }));
    await detail("Note on John 3:3");
    await user.click(within(list()).getByRole("button", { name: /John 3:4/ }));
    await detail("Note on John 3:4");
    await user.type(field(), " edited");
    await user.click(screen.getByRole("button", { name: "test back" }));
    await detail("Note on John 3:3");
    await user.type(field(), "!");
    // No question was asked, so the first edit must still be there.
    expect(screen.queryByRole("dialog", { name: "Discard your changes?" })).toBeNull();
    await user.click(within(list()).getByRole("button", { name: /John 3:4/ }));
    const ask = screen.queryByRole("button", { name: "Discard" });
    if (ask) await user.click(ask);
    await detail("Note on John 3:4");
    expect(field()).toHaveValue("Beta edited");
  });
});

describe("stale text", () => {
  test("an import updates the note that is open", async () => {
    noPointer();
    const user = userEvent.setup();
    const api = createFakeApi();
    const saved = await api.saveItem(item({ text: "Old words" }));
    // A backup holding a newer version of the same note.
    api.importItems = async () => {
      await api.saveItem({ ...saved, text: "Newer words from the backup" });
      return { added: 0, updated: 1, unchanged: 0 };
    };
    renderApp(api, "/notes");
    await detail("Note on John 3:3");
    await user.click(screen.getByRole("button", { name: "Export and import" }));
    await user.click(await screen.findByRole("menuitem", { name: "Import notes…" }));
    await screen.findByText(/1 updated/);
    await within(list()).findByRole("button", { name: /Newer words/ });
    await vi.waitFor(() => expect(field()).toHaveValue("Newer words from the backup"), {
      timeout: 1500,
    });
  });

  test("an edit typed and taken back does not hide a later change from the Reader", async () => {
    noPointer();
    const user = userEvent.setup();
    const api = createFakeApi();
    await api.saveItem(item({ text: "First" }));
    renderApp(api, "/notes");
    await detail("Note on John 3:3");
    await user.type(field(), "x{Backspace}");
    await user.click(screen.getByRole("button", { name: "Open in reader" }));
    await user.click(await screen.findByRole("button", { name: /^Verse 3/ }));
    await user.click(await screen.findByRole("menuitem", { name: "Edit note" }));
    const box = await screen.findByRole("textbox", { name: "Your note" });
    await user.clear(box);
    await user.type(box, "Second");
    await user.click(screen.getByRole("button", { name: "Save" }));
    await vi.waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    await user.click(goTo("Notes & bookmarks"));
    await detail("Note on John 3:3");
    await vi.waitFor(() => expect(field()).toHaveValue("Second"), { timeout: 1500 });
  });
});

describe("removed Bible", () => {
  test("a reference of a note made on a removed Bible opens in an installed one", async () => {
    noPointer();
    const user = userEvent.setup();
    const api = createFakeApi();
    await api.saveItem(
      item({ module: "KJV", text: "Kept", refs: [{ v11n: "KJV", osis: "John.3.4" }] }),
    );
    await api.removeModule("KJV");
    renderApp(api, "/notes");
    await detail("Note on John 3:3");
    await user.click(await screen.findByRole("button", { name: "John 3:4" }));
    await screen.findByRole("heading", { level: 1, name: "John 3" });
    expect(await screen.findByText(/Nicodemus asked/)).toBeInTheDocument();
  });
});
