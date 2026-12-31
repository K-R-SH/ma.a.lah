import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useNavigate } from "react-router-dom";
import { afterEach, expect, test } from "vitest";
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
const list = () => screen.getByRole("region", { name: "Your notes and bookmarks" });
const link = (name: RegExp) => screen.getAllByRole("link", { name })[0] as HTMLElement;

function BackButton() {
  const navigate = useNavigate();
  return (
    <button type="button" onClick={() => navigate(-1)}>
      test back
    </button>
  );
}

test("taking an edit back does not swap the open note for another one", async () => {
  const user = userEvent.setup();
  const api = createFakeApi();
  await api.saveItem(item({ verse: 3, endVerse: 3, text: "Older" }));
  await api.saveItem(item({ verse: 4, endVerse: 4, text: "Newest" }));
  renderApp(api, "/notes");
  await detail("Note on John 3:4");
  await user.click(within(list()).getByRole("button", { name: /John 3:3/ }));
  await detail("Note on John 3:3");
  await user.type(field(), "x");
  await user.click(link(/^Library/));
  await user.click(link(/^Notes/));
  await detail("Note on John 3:3");
  await user.type(field(), "{Backspace}");
  expect(screen.queryByRole("article", { name: "Note on John 3:3" })).not.toBeNull();
});

test("phone: erasing the text of a new note does not close it", async () => {
  mockColorScheme(false, true);
  noPointer();
  const user = userEvent.setup();
  renderApp(createFakeApi(), "/notes");
  await user.click(await screen.findByRole("button", { name: "New note" }));
  await user.type(screen.getByRole("textbox", { name: "Reference" }), "John 3:5{Enter}");
  await detail("Note on John 3:5");
  await user.type(field(), "a");
  await user.click(link(/^Library/));
  await user.click(link(/^Notes/));
  await detail("Note on John 3:5");
  await user.type(field(), "{Backspace}");
  expect(screen.queryByRole("textbox", { name: "Your note" })).not.toBeNull();
});

test("a new note left with Back can still be reached from the Notes screen", async () => {
  noPointer();
  const user = userEvent.setup();
  const api = createFakeApi();
  await api.saveItem(item({ text: "Stored" }));
  await api.saveItem(item({ verse: 4, endVerse: 4, text: "Second" }));
  renderApp(api, "/notes", <BackButton />);
  await detail("Note on John 3:4");
  await user.click(within(list()).getByRole("button", { name: /John 3:3/ }));
  await detail("Note on John 3:3");
  await user.click(screen.getByRole("button", { name: "New note" }));
  await user.type(screen.getByRole("textbox", { name: "Reference" }), "John 3:5{Enter}");
  await detail("Note on John 3:5");
  await user.type(field(), "Half written");
  await user.click(screen.getByRole("button", { name: "test back" }));
  await detail("Note on John 3:3");
  await user.type(field(), "!");
  await user.click(link(/^Library/));
  await user.click(link(/^Notes/));
  await screen.findByRole("article");
  const shown = screen.queryByDisplayValue("Half written");
  const row = within(list()).queryByRole("button", { name: /John 3:5/ });
  expect(shown ?? row).not.toBeNull();
});
