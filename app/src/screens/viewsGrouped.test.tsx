import { act, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { createFakeApi, type FakeOptions } from "@/ipc/fake";
import type { Cell, Inline } from "@/ipc/types";
import { mockColorScheme, renderApp } from "@/test/render";

beforeEach(() => {
  localStorage.clear();
  mockColorScheme(false);
});

const word = (t: string, s: string): Inline => ({
  type: "word",
  strongs: [s],
  lemma: [],
  morph: [],
  children: [{ type: "text", text: `${t} `, marks: [] }],
});
const cell = (verse: number, children: Inline[], span = 1): Cell => ({
  kind: "text",
  verses: [verse],
  book: "John",
  chapters: [3],
  reference: `John 3:${verse}`,
  span,
  blocks: [{ type: "paragraph", children: [{ type: "verse", number: verse }, ...children] }],
});

/* The second version has one verse where the first has two. */
const grouped: FakeOptions["parallel"] = (modules) => ({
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
  rows: [
    { label: "1", cells: [cell(1, [word("alpha", "G1")]), cell(1, [word("delta", "G4")], 2)] },
    { label: "2", cells: [cell(2, [word("beta", "G2")]), { kind: "covered" }] },
  ],
});

test.each([
  ["a verse of its own row", "alpha"],
  ["the second verse of a group", "beta"],
])("the chosen word stays marked on changing to Interleaved: %s", async (_n, chosen) => {
  const user = userEvent.setup();
  const api = createFakeApi({ parallel: grouped });
  await api.setSettings({ ...(await api.getSettings()), studyMarks: true });
  const { container } = renderApp(api, "/read/BSB/John/3?with=KJV");
  await user.click(await screen.findByRole("button", { name: chosen }));
  await screen.findByRole("region", { name: "Word study" });
  await user.click(screen.getByRole("button", { name: /^View: / }));
  await user.click(
    within(await screen.findByRole("menu")).getByRole("menuitemradio", { name: "Interleaved" }),
  );
  await waitFor(() => expect(screen.queryByRole("separator", { name: /pane/i })).toBeNull());
  await act(() => new Promise((r) => setTimeout(r, 100)));
  expect(container.querySelector("section#v1")).not.toBeNull();
  expect(screen.getByRole("region", { name: "Word study" })).toBeInTheDocument();
  expect(
    [...container.querySelectorAll('[aria-pressed="true"][data-word-key]')].map((e) =>
      e.textContent?.trim(),
    ),
  ).toEqual([chosen]);
});
