import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { groupRows, joinReferences } from "@/components/reader/Interleaved";
import { createFakeApi, type FakeOptions } from "@/ipc/fake";
import type { Cell, Inline, ParallelChapter, ParallelPane, ParallelRow } from "@/ipc/types";
import { parseLook, readPath } from "@/lib/place";
import { violations } from "@/test/axe";
import { mockColorScheme, renderApp } from "@/test/render";

beforeEach(() => {
  localStorage.clear();
  mockColorScheme(false);
});

const plain = (text: string): Inline => ({ type: "text", text, marks: [] });

const cell = (verses: number[], children: Inline[], span = 1): Cell => ({
  kind: "text",
  verses,
  book: "John",
  chapters: verses.map(() => 3),
  reference: `John 3:${verses.join("-")}`,
  span,
  blocks: [{ type: "paragraph", children }],
});

const pane = (module: string, extra: Partial<ParallelPane> = {}): ParallelPane => ({
  module,
  description: `${module} description`,
  direction: "ltr",
  language: "en",
  problem: null,
  empty: false,
  ...extra,
});

const chapter = (panes: ParallelPane[], rows: ParallelRow[]): ParallelChapter => ({
  book: "John",
  bookName: "John",
  chapter: 3,
  title: "John 3",
  previous: null,
  next: null,
  panes,
  rows,
});

/** Two verses; with differences asked for, the second version's words are marked. */
const marked: FakeOptions["parallel"] = (modules, _book, _chapter, differences) =>
  chapter(
    modules.map((m) => pane(m)),
    [16, 17].map((v) => ({
      label: String(v),
      cells: modules.map((_, p) =>
        cell(
          [v],
          p > 0 && differences
            ? [
                { type: "verse", number: v },
                { type: "removed", text: "saith" },
                plain(" "),
                { type: "text", text: "said", marks: ["differs"] },
                plain(" unto "),
                { type: "text", text: "them", marks: ["reworded"] },
              ]
            : [{ type: "verse", number: v }, plain(`verse ${v} of pane ${p}`)],
        ),
      ),
    })),
  );

const opened = async () => {
  await screen.findByRole("heading", { level: 1, name: "John 3" });
  await waitFor(() => expect(screen.queryByText(/^Loading /)).toBeNull());
};

const openMenu = async (user: ReturnType<typeof userEvent.setup>) => {
  await user.click(screen.getByRole("button", { name: /^View: / }));
  return screen.findByRole("menu");
};

const URL = "/read/BSB/John/3?with=KJV";

test("the interleaved view is chosen from the menu, drawn verse by verse, and remembered", async () => {
  const user = userEvent.setup();
  const api = createFakeApi({ parallel: marked });
  const { container } = renderApp(api, URL);
  await opened();
  expect(screen.getByRole("separator")).toBeInTheDocument();

  const menu = await openMenu(user);
  await user.click(within(menu).getByRole("menuitemradio", { name: "Interleaved" }));

  await screen.findByRole("heading", { level: 2, name: "16" });
  expect(screen.queryByRole("separator")).toBeNull();
  const group = screen.getByRole("heading", { level: 2, name: "17" }).parentElement;
  expect(group).toHaveTextContent("BSBverse 17 of pane 0KJVverse 17 of pane 1");
  await waitFor(() => expect(api.state.reading.view).toBe("interleaved"));
  expect(await violations(container)).toEqual([]);
});

test("show differences marks what was added and what is missing", async () => {
  const user = userEvent.setup();
  const api = createFakeApi({ parallel: marked });
  const { container } = renderApp(api, `${URL}&view=interleaved`);
  await opened();
  expect(container.querySelector("ins")).toBeNull();

  const menu = await openMenu(user);
  await user.click(within(menu).getByRole("menuitemcheckbox", { name: "Show differences" }));

  await waitFor(() => expect(container.querySelector("ins.ml-differs")).not.toBeNull());
  expect(container.querySelector("ins.ml-differs")).toHaveTextContent("said");
  expect(container.querySelector("ins.ml-reworded")).toHaveTextContent("them");
  expect(container.querySelector("del.ml-removed")).toHaveTextContent("saith");
  await waitFor(() => expect(api.state.reading.differences).toBe(true));
});

test("Study lines give way to the differences, and the words still open", async () => {
  const user = userEvent.setup();
  const word: Inline = {
    type: "word",
    strongs: ["G25"],
    lemma: [],
    morph: [],
    children: [plain("loved")],
  };
  const api = createFakeApi({
    settings: { studyMarks: true },
    parallel: (modules) =>
      chapter(
        modules.map((m) => pane(m)),
        [{ label: "16", cells: [cell([16], [word]), cell([16], [word])] }],
      ),
  });
  const { container } = renderApp(api, `${URL}&view=interleaved&diff=1`);
  await opened();
  expect(container.querySelector(".ml-scripture--study")).toBeNull();
  expect(screen.getAllByRole("button", { name: "loved" })).toHaveLength(2);
  await user.click(screen.getByRole("button", { name: "Study marks" }));
  expect(
    await screen.findAllByText("Study lines are hidden while differences are shown"),
  ).not.toHaveLength(0);

  // The lines come back when the person asks for them in the View menu.
  const menu = await openMenu(user);
  await user.click(within(menu).getByRole("menuitemcheckbox", { name: "Hide Study lines" }));
  await waitFor(() => expect(container.querySelector(".ml-scripture--study")).not.toBeNull());
  expect(api.saved.at(-1)?.differencesHideStudy).toBe(false);
});

test("another language says it is not compared, and with no partner the switch says why", async () => {
  const user = userEvent.setup();
  const api = createFakeApi({
    parallel: (modules) =>
      chapter(
        [pane(modules[0] ?? ""), pane(modules[1] ?? "", { language: "grc" })],
        [{ label: "16", cells: [cell([16], [plain("one")]), cell([16], [plain("ἕν")])] }],
      ),
  });
  renderApp(api, `${URL}&diff=1`);
  await opened();
  expect(screen.getByText("Not compared: other language")).toBeInTheDocument();
  const menu = await openMenu(user);
  const item = within(menu).getByRole("menuitemcheckbox", { name: /Show differences/ });
  expect(item).toHaveAttribute("aria-disabled", "true");
  await user.click(item);
  expect(await screen.findAllByText("No other version is in the language of BSB")).not.toHaveLength(
    0,
  );
});

test("with one version the menu is dimmed and says it needs another", async () => {
  const user = userEvent.setup();
  renderApp(createFakeApi(), "/read/BSB/John/3");
  await screen.findByRole("heading", { level: 1, name: "John 3" });
  const menu = await openMenu(user);
  expect(within(menu).getByRole("menuitemradio", { name: /Interleaved/ })).toHaveAttribute(
    "aria-disabled",
    "true",
  );
  expect(within(menu).getAllByText("Needs another version")).toHaveLength(2);
});

test("Version reference names the verse on each line", async () => {
  const api = createFakeApi({ parallel: marked, settings: { versionReference: true } });
  renderApp(api, `${URL}&view=interleaved`);
  await opened();
  expect(screen.getByText("KJV: John 3:16")).toBeInTheDocument();
});

test("a merged verse makes one group, each line reads its own way, and a lacking book is named", async () => {
  const api = createFakeApi({
    parallel: () =>
      chapter(
        [
          pane("BSB"),
          pane("KJV", { direction: "rtl", language: "hbo" }),
          pane("WEB", { problem: "WEB has no text for John." }),
        ],
        [
          {
            label: "3",
            cells: [
              cell([3], [plain("three")]),
              cell([3], [plain("שלוש ארבע")], 2),
              { kind: "empty" },
            ],
          },
          {
            label: "4",
            cells: [cell([4], [plain("four")]), { kind: "covered" }, { kind: "empty" }],
          },
        ],
      ),
  });
  renderApp(api, `${URL},WEB&view=interleaved&v=4`);
  await opened();
  const group = screen.getByRole("heading", { level: 2, name: "3–4" }).parentElement;
  expect(group).toHaveTextContent("BSBthreefourKJVשלוש ארבע");
  expect(screen.getByText("שלוש ארבע").closest("[data-group]")).toHaveAttribute("dir", "rtl");
  expect(screen.getByText("WEB has no text for John.")).toBeInTheDocument();
});

test("a word of an interleaved line opens the word study, and ?v= marks its verse", async () => {
  const user = userEvent.setup();
  const word = (text: string): Inline => ({
    type: "word",
    strongs: ["G25"],
    lemma: [],
    morph: [],
    children: [plain(text)],
  });
  const api = createFakeApi({
    settings: { studyMarks: true },
    parallel: (modules) =>
      chapter(
        modules.map((m) => pane(m)),
        [{ label: "16", cells: [cell([16], [word("loved")]), cell([16], [word("cherished")])] }],
      ),
  });
  const { container } = renderApp(api, `${URL}&view=interleaved&v=16`);
  await opened();
  expect(container.querySelector("section#v16")).toHaveClass("bg-[var(--surface-sunken)]");
  const tapped = screen.getByRole("button", { name: "cherished" });
  await user.click(tapped);
  expect(await screen.findByText(/Tapped in John 3/)).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "cherished" })).toHaveAttribute("aria-pressed", "true");
});

test("coming back to the Reader brings the layout with it", async () => {
  const api = createFakeApi({
    parallel: marked,
    reading: {
      modules: ["BSB", "KJV"],
      compared: ["BSB", "KJV"],
      parallel: true,
      place: { book: "John", chapter: 3 },
      view: "interleaved",
      differences: true,
    },
  });
  const { container } = renderApp(api, "/read");
  await opened();
  expect(screen.getByRole("button", { name: "View: Interleaved" })).toBeInTheDocument();
  expect(container.querySelector("del")).not.toBeNull();
});

test("the address carries the layout only beside other versions", () => {
  const look = { view: "interleaved", differences: true } as const;
  const place = { book: "John", chapter: 3 };
  expect(readPath("BSB", place, ["KJV"], look)).toBe(
    "/read/BSB/John/3?with=KJV&view=interleaved&diff=1",
  );
  expect(readPath("BSB", place, [], look)).toBe("/read/BSB/John/3");
  expect(parseLook(new URLSearchParams("view=interlinear&diff=yes"))).toEqual({
    view: "normal",
    differences: false,
  });
});

test("rows are grouped by the longest cell, and references are joined", () => {
  const row = (span: number): ParallelRow => ({
    label: "1",
    cells: [cell([1], [], span)],
  });
  expect(groupRows([row(1), row(2), row(2), row(1), row(1)])).toEqual([
    { start: 0, end: 1 },
    { start: 1, end: 4 },
    { start: 4, end: 5 },
  ]);
  expect(joinReferences(["John 3:16", "John 3:17-18"])).toBe("John 3:16-18");
  expect(joinReferences(["John 3:36", "John 4:1"])).toBe("John 3:36; John 4:1");
  expect(joinReferences(["", "John 3:1"])).toBe("John 3:1");
  expect(joinReferences(["Psalms 23", "Psalms 23:1"])).toBe("Psalms 23:1");
  expect(joinReferences(["Psalms 23"])).toBe("Psalms 23");
});
