import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { interlinearQuote } from "@/components/reader/InterlinearView";
import { createFakeApi, type FakeOptions } from "@/ipc/fake";
import type {
  Block,
  Inline,
  InterlinearChapter,
  InterlinearColumn,
  InterlinearPane,
  ParallelPane,
} from "@/ipc/types";
import { parseLook, readPath } from "@/lib/place";
import { violations } from "@/test/axe";
import { mockColorScheme, renderApp } from "@/test/render";

beforeEach(() => {
  localStorage.clear();
  mockColorScheme(false);
});

const text = (t: string): Inline => ({ type: "text", text: t, marks: [] });

const tagged = (t: string, n: string): Inline => ({
  type: "word",
  strongs: [n],
  lemma: [],
  morph: ["robinson:N-NSM"],
  matched: [],
  children: [text(t)],
});

const column = (top: Inline, extra: Partial<InterlinearColumn> = {}): InterlinearColumn => ({
  top: [top],
  under: [],
  grammar: [],
  ...extra,
});

const pane = (
  module: string,
  extra: Partial<InterlinearPane> = {},
  look: Partial<ParallelPane> = {},
): InterlinearPane => ({
  pane: {
    module,
    description: `${module} description`,
    direction: "ltr",
    language: "en",
    problem: null,
    empty: false,
    ...look,
  },
  wordData: true,
  numbersSuspect: false,
  ...extra,
});

const john = (panes: InterlinearPane[]): InterlinearChapter => ({
  book: "John",
  bookName: "John",
  chapter: 3,
  title: "John 3",
  previous: null,
  next: null,
  panes,
  verses: [16, 17].map((v) => ({
    label: String(v),
    headings: [],
    columns: [
      column(tagged(`God${v}`, "G2316"), {
        original: "θεός",
        transliteration: "theos",
        grammar: ["robinson:N-NSM"],
        under: panes.slice(1).map(() => `Dios${v}`),
      }),
      column(text(" so "), { under: panes.slice(1).map(() => "") }),
    ],
  })),
});

const chapter =
  (extra: Record<string, Partial<InterlinearPane>> = {}): NonNullable<FakeOptions["interlinear"]> =>
  (modules) =>
    john(modules.map((m) => pane(m, extra[m])));

const open = async (path: string, options: FakeOptions = {}) => {
  const api = createFakeApi({ interlinear: chapter(), ...options });
  const app = renderApp(api, path);
  await screen.findByRole("heading", { level: 1, name: "John 3" });
  await waitFor(() => expect(screen.queryByText(/^Loading /)).toBeNull());
  return { ...app, api };
};

const lineTexts = (name: string) =>
  [...document.querySelectorAll(`[data-line="${name}"]`)].map((el) => el.textContent?.trim());

it("keeps the view in the address, also for one version", () => {
  const look = { view: "interlinear" as const, differences: true };
  const place = { book: "John", chapter: 3 };
  expect(readPath("KJV", place, [], look)).toBe("/read/KJV/John/3?view=interlinear");
  expect(readPath("KJV", place, ["ASV"], look)).toBe(
    "/read/KJV/John/3?with=ASV&view=interlinear&diff=1",
  );
  expect(parseLook(new URLSearchParams("view=interlinear")).view).toBe("interlinear");
});

it("shows each word with its dictionary form, transliteration and the other versions", async () => {
  await open("/read/KJV/John/3?with=ASV&view=interlinear");
  expect(screen.getByText("The first version sets the word order.")).toBeInTheDocument();
  expect(lineTexts("original")).toEqual(["θεός", "", "θεός", ""]);
  expect(lineTexts("transliteration")).toEqual(["theos", "", "theos", ""]);
  expect(lineTexts("ASV")).toEqual(["Dios16", "", "Dios17", ""]);
  // The grammar code is off until it is asked for.
  expect(lineTexts("grammar")).toEqual([]);
  expect(await violations(document.body)).toEqual([]);
});

it("turns lines on and off in the View menu and keeps the choice", async () => {
  const user = userEvent.setup();
  const { api } = await open("/read/KJV/John/3?view=interlinear");
  await user.click(screen.getByRole("button", { name: "View: Interlinear" }));
  const menu = await screen.findByRole("menu");
  await user.click(within(menu).getByRole("menuitemcheckbox", { name: "Grammar code" }));
  await waitFor(() => expect(lineTexts("grammar")[0]).toBe("N-NSM"));
  expect(api.saved.at(-1)?.interlinearLines).toContain("grammar");
});

it("says why a line has nothing to show", async () => {
  const user = userEvent.setup();
  await open("/read/KJV/John/3?view=interlinear", {
    interlinear: (modules) => {
      const data = john(modules.map((m) => pane(m)));
      for (const v of data.verses)
        for (const c of v.columns) {
          delete c.original;
          delete c.transliteration;
        }
      return data;
    },
  });
  expect(lineTexts("original")).toEqual([]);
  await user.click(screen.getByRole("button", { name: "View: Interlinear" }));
  const item = await screen.findByRole("menuitemcheckbox", { name: /Dictionary form/ });
  expect(item).toHaveAttribute("aria-disabled", "true");
  expect(item).toHaveTextContent("The lexicon chosen in the word panel");
});

it("says which version has no word data or doubtful numbers", async () => {
  await open("/read/KJV/John/3?with=ASV,WEB&view=interlinear", {
    interlinear: chapter({ ASV: { numbersSuspect: true }, WEB: { wordData: false } }),
  });
  expect(screen.getByText("Its numbers may be wrong")).toBeInTheDocument();
  expect(screen.getByText("No word data")).toBeInTheDocument();
  expect(lineTexts("WEB")).toEqual([]);
});

it("cannot show a first version without numbers, and offers the normal view", async () => {
  const user = userEvent.setup();
  const { api } = await open("/read/KJV/John/3?view=interlinear", {
    interlinear: chapter({ KJV: { wordData: false } }),
  });
  expect(screen.getByText("KJV has no Strong's numbers here")).toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "Show the normal view" }));
  await waitFor(() => expect(api.state.reading.view).toBe("normal"));
});

it("opens the word study from the first line and the menu from the verse number", async () => {
  const user = userEvent.setup();
  await open("/read/KJV/John/3?view=interlinear", { settings: { studyMarks: true } });
  const word = screen.getByRole("button", { name: "God16" });
  word.focus();
  await user.keyboard("{ArrowRight}");
  expect(screen.getByRole("button", { name: "God17" })).toHaveFocus();
  await user.keyboard("{ArrowLeft}{Enter}");
  expect(await screen.findByRole("region", { name: /word study/i })).toHaveTextContent("G2316");
  await user.click(screen.getByRole("button", { name: /Verse 16/ }));
  expect(await screen.findByRole("menuitem", { name: "Bookmark" })).toBeInTheDocument();
});

it("is chosen from the View menu of one version, and remembered", async () => {
  const user = userEvent.setup();
  const { api } = await open("/read/BSB/John/3", {
    interlinear: chapter(),
    chapters: {
      "BSB/John/3": {
        blocks: [
          { type: "paragraph", children: [{ type: "verse", number: 16 }, tagged("God", "G2316")] },
        ],
      },
    },
  });
  await user.click(screen.getByRole("button", { name: "View: Normal" }));
  await user.click(await screen.findByRole("menuitemradio", { name: "Interlinear" }));
  await waitFor(() => expect(lineTexts("transliteration")[0]).toBe("theos"));
  await waitFor(() => expect(api.state.reading.view).toBe("interlinear"));
});

it("names the rows of each verse, only those that are shown", async () => {
  await open("/read/KJV/John/3?with=ASV,WEB&view=interlinear", {
    interlinear: chapter({ WEB: { wordData: false } }),
  });
  const rows = [...document.querySelectorAll("[data-rows]")].map((column) =>
    [...column.children].map(
      (row) => row.querySelector(".ml-inter__name")?.firstChild?.textContent,
    ),
  );
  const names = ["KJV", "Dictionary form", "Transliteration", "ASV"];
  expect(rows).toEqual([names, names]);
});

it("draws no row names above the first verse", async () => {
  await open("/read/KJV/John/3?view=interlinear", {
    interlinear: (modules) => {
      const data = john(modules.map((m) => pane(m)));
      const title: Block = { type: "heading", canonical: false, children: [text("CHAPTER 3.")] };
      data.verses.unshift({ label: "", headings: [title], columns: [] });
      return data;
    },
  });
  const rows = [...document.querySelectorAll<HTMLElement>("[data-rows]")];
  expect(rows.map((r) => r.parentElement?.hidden)).toEqual([true, false, false]);
});

it("quotes a verse with no space after an opening mark", () => {
  const data = john([pane("BSB")]);
  const [verse] = data.verses;
  if (verse) verse.columns = ["Jesus said,", "“", "Truly—", "truly”"].map((w) => column(text(w)));
  expect(interlinearQuote(data, 16)).toBe("Jesus said, “Truly—truly”");
});

it("keeps Show differences for the other views and the focus on the View button", async () => {
  const user = userEvent.setup();
  const { api } = await open("/read/KJV/John/3?with=ASV&view=interlinear&diff=1");
  const button = () => screen.getByRole("button", { name: /^View: / });
  await user.click(button());
  const menu = await screen.findByRole("menu");
  await user.click(within(menu).getByRole("menuitemradio", { name: "Normal" }));
  await waitFor(() => expect(button()).toHaveAccessibleName("View: Normal"));
  await waitFor(() => expect(button()).toHaveFocus());
  await waitFor(async () => expect((await api.getReadingState()).differences).toBe(true));
});

it("asks for the dictionary forms of the chosen lexicons", async () => {
  const asked: string[] = [];
  await open("/read/KJV/John/3?view=interlinear", {
    settings: { hebrewLexicon: "BDBGlosses_Strongs" },
    interlinear: (modules, _book, _chapter, lexicons) => {
      asked.push(`${lexicons.greek}/${lexicons.hebrew}`);
      return john(modules.map((m) => pane(m)));
    },
  });
  expect(asked).toEqual(["step/BDBGlosses_Strongs"]);
});

it("keeps Show differences through Single and a version added again", async () => {
  const user = userEvent.setup();
  const { api } = await open("/read/KJV/John/3?with=ASV&view=interlinear&diff=1");
  await waitFor(async () => expect((await api.getReadingState()).differences).toBe(true));
  await user.click(screen.getByRole("button", { name: "Single" }));
  await waitFor(() => expect(lineTexts("ASV")).toEqual([]));
  await user.click(screen.getByRole("button", { name: "Parallel" }));
  const dialog = await screen.findByRole("dialog");
  await user.click(
    within(dialog).getByRole("button", { name: "Show Berean Standard Bible beside" }),
  );
  await waitFor(() => expect(lineTexts("BSB")).not.toEqual([]));
  await waitFor(async () => expect((await api.getReadingState()).modules).toContain("BSB"));
  expect((await api.getReadingState()).differences).toBe(true);
});
