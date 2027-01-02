import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { createFakeApi, type FakeOptions } from "@/ipc/fake";
import type { Block, Inline, SearchQuery } from "@/ipc/types";
import { violations } from "@/test/axe";
import { mockColorScheme, renderApp } from "@/test/render";

beforeEach(() => {
  localStorage.clear();
  mockColorScheme(false);
});

const text = (t: string): Inline => ({ type: "text", text: t, marks: [] });
const chapter: FakeOptions = {
  settings: { studyMarks: true },
  chapters: {
    "BSB/John/3": {
      blocks: [
        {
          type: "paragraph",
          children: [
            { type: "verse", number: 3 },
            {
              type: "word",
              strongs: ["G2424"],
              lemma: [],
              morph: [],
              children: [text("Jesus")],
            },
          ],
        } satisfies Block,
      ],
    },
  },
};

const card = () => screen.getByRole("region", { name: "Word study" });

const open = async () => {
  const api = createFakeApi(chapter);
  const view = renderApp(api, "/read/BSB/John/3");
  await userEvent.click(await screen.findByRole("button", { name: "Jesus" }));
  await within(card()).findByText("STEP Bible");
  return { api, ...view };
};

describe("Word study: lexicons", () => {
  it("lists STEP's senses with the first open", async () => {
    await open();
    const panel = card();
    const jesus = await within(panel).findByRole("button", { name: /Jesus ?G2424G/ });
    const joshua = within(panel).getByRole("button", { name: /Joshua ?G2424I/ });
    expect(jesus).toHaveAttribute("aria-expanded", "true");
    expect(joshua).toHaveAttribute("aria-expanded", "false");
    expect(within(panel).queryByText("Joshua, an invented note.")).toBeNull();
    await userEvent.click(joshua);
    expect(within(panel).getByText("Joshua, an invented note.")).toBeInTheDocument();
    expect(within(panel).getByText("Lexicon: STEP Bible (CC BY 4.0).")).toBeInTheDocument();
    expect(await violations(document.body)).toEqual([]);
  });

  it("shows the verse a definition names and keeps the panel open", async () => {
    await open();
    await userEvent.click(await within(card()).findByRole("button", { name: "Jhn.4:1" }));
    expect(await screen.findByRole("heading", { level: 1, name: "John 4" })).toBeInTheDocument();
    expect(card()).toBeInTheDocument();
  });

  it("shows the chosen lexicon and remembers it", async () => {
    const { api } = await open();
    await userEvent.click(within(card()).getByRole("combobox", { name: "Lexicon" }));
    await userEvent.click(await screen.findByRole("option", { name: "Strong's Greek Dictionary" }));
    expect(await within(card()).findByText(/A name. An invented gloss./)).toBeInTheDocument();
    expect(within(card()).queryByRole("button", { name: /Joshua ?G2424I/ })).toBeNull();
    expect((await api.getSettings()).greekLexicon).toBe("StrongsGreek");
    expect((await api.getSettings()).hebrewLexicon).toBe("step");
  });
});

describe("Word study: a number with its letter", () => {
  // Joshua, as the core tags the word in Hebrews 4:8
  const joshua: FakeOptions = JSON.parse(JSON.stringify(chapter).replace('"G2424"', '"G2424I"'));
  const start = async () => {
    renderApp(createFakeApi(joshua), "/read/BSB/John/3");
    return screen.findByRole("button", { name: "Jesus" });
  };

  it("shows the letter, and counts, lists and searches that letter alone", async () => {
    await userEvent.click(await start());
    const panel = within(card());
    await panel.findByText("STEP Bible");
    expect(panel.getByText("G2424I", { selector: ".ml-chip" })).toBeInTheDocument();
    expect(await panel.findByRole("button", { name: /Joshua ?G2424I/ })).toHaveAttribute(
      "aria-expanded",
      "true",
    );
    expect(panel.getByRole("link", { name: /Search G2424I/ })).toHaveAttribute(
      "href",
      expect.stringContaining("q=G2424I"),
    );
    await userEvent.click(panel.getByRole("tab", { name: "Verses" }));
    const list = await panel.findByRole("list", { name: "Verses with G2424I" });
    expect(within(list).getByRole("button", { name: "John 12:1" })).toBeInTheDocument();
    expect(within(list).queryByRole("button", { name: "John 11:35" })).toBeNull();
  });

  it("shows the letter in the quick lexicon", async () => {
    await userEvent.hover(await start());
    const popup = await screen.findByRole("dialog", { name: "Quick lexicon" }, { timeout: 2000 });
    expect(within(popup).getByText("G2424I")).toBeInTheDocument();
  });

  it("finds every letter when searching the number without one", async () => {
    const api = createFakeApi();
    const query = { modules: ["BSB"], mode: "strongs", match: "all", scope: { kind: "all" } };
    const places = async (text: string) =>
      (await api.search({ ...query, text } as SearchQuery, 0, 10)).total;
    expect(await places("G2424")).toBe(2);
    expect(await places("G2424I")).toBe(1);
  });
});
