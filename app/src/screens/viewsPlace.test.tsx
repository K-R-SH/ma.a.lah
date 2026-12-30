import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { createFakeApi, type FakeOptions } from "@/ipc/fake";
import type { Cell, Inline, ParallelChapter, ParallelRow } from "@/ipc/types";
import { mockColorScheme, renderApp } from "@/test/render";

beforeEach(() => {
  localStorage.clear();
  mockColorScheme(false);
});

const text = (t: string, marks: ("differs" | "reworded")[] = []): Inline => ({
  type: "text",
  text: t,
  marks,
});
const word = (t: string, strongs: string): Inline => ({
  type: "word",
  strongs: [strongs],
  lemma: [],
  morph: [],
  children: [text(t)],
});
const cell = (verses: number[], children: Inline[], span = 1): Cell => ({
  kind: "text",
  verses,
  book: "John",
  chapters: verses.map(() => 3),
  reference: `John 3:${verses.join("-")}`,
  span,
  blocks: [{ type: "paragraph", children }],
});
const chapter = (modules: string[], rows: ParallelRow[]): ParallelChapter => ({
  book: "John",
  bookName: "John",
  chapter: 3,
  title: "John 3",
  previous: null,
  next: null,
  panes: modules.map((module) => ({
    module,
    description: module,
    direction: "ltr",
    language: "en",
    problem: null,
    empty: false,
  })),
  rows,
});

const opened = async () => {
  await screen.findByRole("heading", { level: 1, name: "John 3" });
  await waitFor(() => expect(screen.queryByText(/^Loading /)).toBeNull());
};
const frame = () => act(() => new Promise((done) => requestAnimationFrame(() => done(undefined))));
const toggleDifferences = async (user: ReturnType<typeof userEvent.setup>) => {
  await user.click(screen.getByRole("button", { name: /^View: / }));
  const menu = await screen.findByRole("menu");
  await user.click(within(menu).getByRole("menuitemcheckbox", { name: "Show differences" }));
};

/* ?v= in the interleaved view, when the verse shares a group with the one before it. */
const merged: FakeOptions["parallel"] = (modules) =>
  chapter(modules, [
    {
      label: "1",
      cells: [cell([1], [{ type: "verse", number: 1 }, text("one")]), cell([1], [text("uno")])],
    },
    {
      label: "2",
      cells: [
        cell([2], [{ type: "verse", number: 2 }, text("two")]),
        cell([2], [text("dos and three")], 2),
      ],
    },
    {
      label: "3",
      cells: [cell([3], [{ type: "verse", number: 3 }, text("three")]), { kind: "covered" }],
    },
  ]);

test.each([
  ["columns (control)", ""],
  ["interleaved", "&view=interleaved"],
])("?v=3 scrolls to verse 3, %s", async (_name, view) => {
  const scroll = vi.fn();
  Element.prototype.scrollIntoView = scroll;
  renderApp(createFakeApi({ parallel: merged }), `/read/BSB/John/3?with=KJV${view}&v=3`);
  await opened();
  await frame();
  await waitFor(() => expect(scroll).toHaveBeenCalled());
});

/* Show differences after coming back with Read must not move the page. */
test("Show differences leaves the page where it is, after coming back with Read", async () => {
  const user = userEvent.setup();
  const scroll = vi.fn();
  Element.prototype.scrollIntoView = scroll;
  renderApp(createFakeApi({ parallel: merged }), "/read/BSB/John/3?with=KJV");
  await opened();
  const main = screen.getByRole("main");
  const nav = screen.getAllByRole("navigation", { name: "Main" })[0] as HTMLElement;
  await frame();
  main.scrollTop = 420;
  fireEvent.scroll(main);
  await user.click(within(nav).getByRole("link", { name: "Library" }));
  await screen.findByRole("heading", { level: 1, name: "Library" });
  main.scrollTop = 0;
  await user.click(within(nav).getByRole("link", { name: "Read" }));
  await opened();
  await waitFor(() => expect(main.scrollTop).toBe(420));
  scroll.mockClear();
  await toggleDifferences(user);
  await frame();
  await frame();
  // scrollIntoView on the top of the text is a jump to the start of the chapter.
  expect(scroll).not.toHaveBeenCalled();
});

/* The chosen word stays the chosen word when the marks are turned on. */
const tagged: FakeOptions["parallel"] = (modules, _b, _c, differences) =>
  chapter(modules, [
    {
      label: "1",
      cells: modules.map((_, p) =>
        cell(
          [1],
          p > 0 && differences
            ? [
                { type: "verse", number: 1 },
                { type: "removed", text: "saith" },
                text(" "),
                text("said ", ["differs"]),
                word("alpha", "G1"),
                text(" "),
                word("beta", "G2"),
                text(" "),
                word("gamma", "G3"),
              ]
            : [
                { type: "verse", number: 1 },
                text("said "),
                word("alpha", "G1"),
                text(" "),
                word("beta", "G2"),
                text(" "),
                word("gamma", "G3"),
              ],
        ),
      ),
    },
  ]);

test.each(["", "&view=interleaved"])(
  "the chosen word is still the marked one with differences on %s",
  async (view) => {
    const user = userEvent.setup();
    const api = createFakeApi({ parallel: tagged });
    await api.setSettings({ ...(await api.getSettings()), studyMarks: true });
    const { container } = renderApp(api, `/read/BSB/John/3?with=KJV${view}`);
    await opened();
    const second = () => container.querySelector('[data-group="KJV"]') as HTMLElement;
    await user.click(within(second()).getByRole("button", { name: "beta" }));
    await screen.findByRole("region", { name: "Word study" });
    const pressed = () =>
      [...container.querySelectorAll('[aria-pressed="true"][data-word-key]')].map(
        (e) => e.textContent,
      );
    expect(pressed()).toEqual(["beta"]);
    await toggleDifferences(user);
    await waitFor(() => expect(container.querySelector("del")).not.toBeNull());
    expect(screen.getByRole("region", { name: "Word study" })).toBeInTheDocument();
    expect(pressed()).toEqual(["beta"]);
  },
);
