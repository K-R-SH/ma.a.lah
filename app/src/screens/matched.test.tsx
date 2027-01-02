import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { createFakeApi, type FakeOptions } from "@/ipc/fake";
import type { Block, Inline, Matched } from "@/ipc/types";
import { violations } from "@/test/axe";
import { mockColorScheme, renderApp } from "@/test/render";

beforeEach(() => {
  localStorage.clear();
  mockColorScheme(false);
});

const word = (t: string, matched: Matched[]): Inline => ({
  type: "word",
  strongs: matched.map((m) => m.strongs),
  lemma: [],
  morph: matched.flatMap((m) => (m.code ? [m.code] : [])),
  matched,
  children: [{ type: "text", text: t, marks: [] }],
});

const chapter = (...words: Inline[]): FakeOptions => ({
  settings: { studyMarks: true },
  chapters: {
    "BSB/John/3": {
      blocks: [
        {
          type: "paragraph",
          children: [{ type: "verse", number: 16 }, ...words],
        } satisfies Block,
      ],
    },
  },
});

const card = () => screen.getByRole("region", { name: "Word study" });

const tap = async (name: string, ...words: Inline[]) => {
  renderApp(createFakeApi(chapter(...words)), "/read/BSB/John/3");
  await userEvent.click(await screen.findByRole("button", { name }));
  await within(card()).findByText("STEP Bible");
  return within(card());
};

describe("Word study: grammar from the Greek text", () => {
  it("says where a matched code comes from", async () => {
    const panel = await tap(
      "Jesus",
      word("Jesus", [{ strongs: "G2424", code: "robinson:N-NSM-P" }]),
    );
    expect(await panel.findByText(/\(from the Greek text\)/)).toBeInTheDocument();
    await userEvent.click(panel.getByRole("tab", { name: "Morphology" }));
    expect(await panel.findByText("From the Greek text")).toBeInTheDocument();
    expect(panel.getByText(/every G2424 in John 3:16 has the same code/)).toBeInTheDocument();
    expect(panel.getByText(/Text and morphology: STEP Bible/)).toBeInTheDocument();
    expect(await violations(document.body)).toEqual([]);
  });

  it("opens the sense the verse tells", async () => {
    const panel = await tap("Jesus", { ...word("Jesus", []), strongs: ["G2424I"] } as Inline);
    const joshua = await panel.findByRole("button", { name: /Joshua ?G2424I/ });
    expect(joshua).toHaveAttribute("aria-expanded", "true");
    expect(panel.getByRole("button", { name: /Jesus ?G2424G/ })).toHaveAttribute(
      "aria-expanded",
      "false",
    );
    // The codes differ, so there is no grammar to show.
    expect(panel.queryByRole("tab", { name: "Morphology" })).toBeNull();
  });

  it("gives each number of a phrase its own code", async () => {
    const panel = await tap(
      "so loved",
      word("so loved", [{ strongs: "G3779" }, { strongs: "G25", code: "robinson:V-AAI-3S" }]),
    );
    expect(panel.queryByRole("tab", { name: "Morphology" })).toBeNull();
    await userEvent.click(panel.getByRole("tab", { name: /G25$/ }));
    expect(await panel.findByRole("tab", { name: "Morphology" })).toBeInTheDocument();
  });

  it("keeps the lookup link of a number whose phrase has a code for another", async () => {
    const panel = await tap(
      "of love",
      word("of love", [{ strongs: "G509" }, { strongs: "G26", code: "robinson:N-NSF" }]),
    );
    expect(await panel.findByRole("link", { name: /Lookup morphologies/ })).toBeInTheDocument();
  });

  it("names the title, not the chapter, for a word of a psalm's title", async () => {
    const title: Block = {
      type: "heading",
      canonical: true,
      children: [word("A Psalm", [{ strongs: "G2424", code: "robinson:N-NSM-P" }])],
    };
    const options = chapter();
    options.chapters = { "BSB/John/3": { blocks: [title] } };
    renderApp(createFakeApi(options), "/read/BSB/John/3");
    await userEvent.click(await screen.findByRole("button", { name: "A Psalm" }));
    await userEvent.click(await within(card()).findByRole("tab", { name: "Morphology" }));
    expect(
      await within(card()).findByText(/every G2424 in the title of John 3 has the same code/),
    ).toBeInTheDocument();
  });
});
