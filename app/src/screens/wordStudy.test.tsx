import { fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { createFakeApi, type FakeOptions } from "@/ipc/fake";
import type { Block, Inline } from "@/ipc/types";
import { violations } from "@/test/axe";
import { mockColorScheme, renderApp } from "@/test/render";

beforeEach(() => {
  localStorage.clear();
  mockColorScheme(false);
});

const study = { settings: { studyMarks: true } } satisfies FakeOptions;

/** The chapter, once it has arrived (the title shows while it loads). */
const opened = async (name: string) => {
  await screen.findByRole("heading", { level: 1, name });
  await waitFor(() => expect(screen.queryByText(/^Loading /)).toBeNull());
};

const text = (t: string): Inline => ({ type: "text", text: t, marks: [] });
const word = (t: string, strongs: string[], morph: string[] = []): Inline => ({
  type: "word",
  strongs,
  lemma: [],
  morph,
  children: [text(t)],
});
/** A chapter with these words in verse 3. */
const verse3 = (...words: Inline[]): FakeOptions => ({
  ...study,
  chapters: {
    "BSB/John/3": {
      blocks: [
        {
          type: "paragraph",
          children: [{ type: "verse", number: 3 }, ...words.flatMap((w) => [w, text(" ")])],
        } satisfies Block,
      ],
    },
  },
});

/** The word study, as it is docked under the text. */
const card = () => screen.getByRole("region", { name: "Word study" });

describe("Word study: opening", () => {
  it("does nothing for a word while Study marks are off", async () => {
    renderApp(createFakeApi(), "/read/BSB/John/3");
    await opened("John 3");
    expect(screen.queryByRole("button", { name: "again" })).toBeNull();
    await userEvent.click(screen.getByText(/how a man can be born/));
    expect(screen.queryByRole("region", { name: "Word study" })).toBeNull();
  });

  it("opens the panel for a word with Study marks on, and marks the word", async () => {
    renderApp(createFakeApi(study), "/read/BSB/John/3");
    await opened("John 3");
    expect(screen.queryByRole("region", { name: "Word study" })).toBeNull();
    const again = screen.getByRole("button", { name: "again" });
    await userEvent.click(again);

    const panel = card();
    expect(within(panel).getByText("Tapped in John 3:4: “again”")).toBeInTheDocument();
    expect(await within(panel).findByText("ἄνωθεν")).toBeInTheDocument();
    expect(within(panel).getByText("anōthen")).toBeInTheDocument();
    expect(within(panel).getByText("G509")).toHaveClass("ml-chip--warn");
    expect(within(panel).getByText("Adverb")).toHaveClass("ml-chip--muted");
    expect(again).toHaveAttribute("data-state", "selected");
    expect(again).toHaveAttribute("aria-pressed", "true");

    // The Lexicon tab: meaning, then rows.
    expect(within(panel).getByRole("tab", { name: "Lexicon" })).toHaveAttribute(
      "aria-selected",
      "true",
    );
    expect(within(panel).getByText(/From above; by analogy/)).toBeInTheDocument();
    expect(within(panel).getByText("KJV renders")).toBeInTheDocument();
    expect(within(panel).getByText("from above, again, from the beginning")).toBeInTheDocument();
    expect(within(panel).getByText("ADV: Adverb")).toBeInTheDocument();
    expect(
      within(panel).getByText(
        "Lexicon: STEP Bible (CC BY 4.0). Meaning: Strong's Greek Dictionary, installed in Library. Morphology: STEP Bible (CC BY 4.0).",
      ),
    ).toBeInTheDocument();
    expect(within(panel).getByRole("tab", { name: "Verses" })).toBeInTheDocument();
    expect(within(panel).queryByRole("button", { name: /Search/ })).toBeNull();
  });

  it("says how a word reads in the Morphology tab", async () => {
    renderApp(createFakeApi(study), "/read/BSB/John/3");
    await opened("John 3");
    await userEvent.click(screen.getByRole("button", { name: "again" }));
    await userEvent.click(within(card()).getByRole("tab", { name: "Morphology" }));
    const panel = card();
    expect(await within(panel).findByText("ADV")).toBeInTheDocument();
    expect(within(panel).getByText("Code")).toBeInTheDocument();
    expect(within(panel).getByText("Part of speech")).toBeInTheDocument();
    // The words that STEP stresses are strong.
    expect(within(panel).getByText("reading").tagName).toBe("STRONG");
  });

  it("heads a Hebrew entry with the Hebrew word, and credits where it is from", async () => {
    renderApp(createFakeApi(verse3(word("land", ["H1001"]))), "/read/BSB/John/3");
    await opened("John 3");
    await userEvent.click(screen.getByRole("button", { name: "land" }));
    const panel = card();
    expect(await within(panel).findByText("אֶרֶץ")).toHaveAttribute("dir", "rtl");
    expect(within(panel).getByText("'erets")).toBeInTheDocument();
    expect(within(panel).getByText(/Hebrew headword: Open Scriptures/)).toBeInTheDocument();
    // The number is a chip and the first line of the Strong's row.
    expect(within(panel).getAllByText("H1001")).toHaveLength(2);
    expect(within(panel).getByText("country, earth, land")).toBeInTheDocument();
    expect(
      within(panel).getByText(/Meaning: Strong's Hebrew Dictionary, installed in Library\./),
    ).toBeInTheDocument();
    // No morphology code, so nothing on the parsing line and no source for it.
    expect(within(panel).queryByText("Parsing")).toBeNull();
    expect(within(panel).queryByRole("tab", { name: "Morphology" })).toBeNull();
  });

  it("shows a joined Hebrew code part by part, under its own headings", async () => {
    const code = "oshm:HTz/R/Ncfsa/Sp3ms";
    renderApp(createFakeApi(verse3(word("land", ["H1001"], [code]))), "/read/BSB/John/3");
    await opened("John 3");
    await userEvent.click(screen.getByRole("button", { name: "land" }));
    const panel = card();
    // The chip says what the word is, not what its first prefix is.
    expect(await within(panel).findByText("Noun")).toHaveClass("ml-chip--muted");
    await userEvent.click(within(panel).getByRole("tab", { name: "Morphology" }));
    expect(within(panel).getByText("HTz/R/Ncfsa/Sp3ms")).toBeInTheDocument();
    expect(within(panel).getAllByText("Prefix")).toHaveLength(2);
    expect(within(panel).getByText("Word")).toBeInTheDocument();
    // "Suffix" is both the heading and what the fake says of the part.
    expect(within(panel).getAllByText("Suffix")).toHaveLength(2);
    expect(within(panel).getByText("HTz")).toBeInTheDocument();
    expect(within(panel).getByText("Nothing is guessed.")).toBeInTheDocument();
  });

  it("credits Open Scriptures when it fills a part", async () => {
    const code = "oshm:HTa/Ncfsa";
    renderApp(createFakeApi(verse3(word("land", ["H1001"], [code]))), "/read/BSB/John/3");
    await opened("John 3");
    await userEvent.click(screen.getByRole("button", { name: "land" }));
    expect(
      await within(card()).findByText(/STEP Bible and Open Scriptures \(CC BY 4.0\)/),
    ).toBeInTheDocument();
  });

  it("leaves a word with no data alone", async () => {
    renderApp(createFakeApi(verse3(word("plain", []))), "/read/BSB/John/3");
    await opened("John 3");
    expect(screen.queryByRole("button", { name: "plain" })).toBeNull();
    await userEvent.click(screen.getByText("plain"));
    expect(screen.queryByRole("region", { name: "Word study" })).toBeNull();
  });

  it("does not move the reading position", async () => {
    const scroll = vi.fn();
    Element.prototype.scrollIntoView = scroll;
    renderApp(createFakeApi(study), "/read/BSB/John/3");
    await opened("John 3");
    await waitFor(() => expect(scroll).toHaveBeenCalled());
    const before = scroll.mock.calls.length;
    await userEvent.click(screen.getByRole("button", { name: "again" }));
    await within(card()).findByText("ἄνωθεν");
    await userEvent.click(within(card()).getByRole("button", { name: "Close panel" }));
    expect(scroll.mock.calls.length).toBe(before);
  });
});

describe("Word study: several numbers and other entries", () => {
  it("has a tab for each number and shows the one that is chosen", async () => {
    const { container } = renderApp(
      createFakeApi(verse3(word("love", ["G26", "G509"]))),
      "/read/BSB/John/3",
    );
    await opened("John 3");
    await userEvent.click(screen.getByRole("button", { name: "love" }));
    const panel = card();
    expect(await within(panel).findByText("ἀγάπη")).toBeInTheDocument();
    const g26 = await within(panel).findByRole("tab", { name: "agapē · G26" });
    const g509 = await within(panel).findByRole("tab", { name: "anōthen · G509" });
    expect(g26).toHaveAttribute("aria-selected", "true");
    expect(g509).toHaveAttribute("aria-selected", "false");
    await userEvent.click(g509);
    expect(await within(panel).findByText("ἄνωθεν")).toBeInTheDocument();
    expect(g509).toHaveAttribute("aria-selected", "true");
    expect(g26).toHaveAttribute("aria-selected", "false");
    expect(await violations(container)).toEqual([]);
  });

  it("opens the entry of a number that an entry mentions, and can go back", async () => {
    renderApp(createFakeApi(study), "/read/BSB/John/3");
    await opened("John 3");
    await userEvent.click(screen.getByRole("button", { name: "again" }));
    const panel = card();
    await within(panel).findByText("ἄνωθεν");
    await userEvent.click(within(panel).getByRole("button", { name: "Open G507" }));
    expect(await within(panel).findByText("ἄνω")).toBeInTheDocument();
    // The word's own number stays as a tab to go back to.
    const back = await within(panel).findByRole("tab", { name: "anōthen · G509" });
    expect(await within(panel).findByRole("tab", { name: "anō · G507" })).toHaveAttribute(
      "aria-selected",
      "true",
    );
    await userEvent.click(back);
    expect(await within(panel).findByText("ἄνωθεν")).toBeInTheDocument();
  });
});

describe("Word study: what is missing", () => {
  it("says so when no lexicon is installed, and still reads the morphology", async () => {
    renderApp(createFakeApi({ ...study, noLexicon: true }), "/read/BSB/John/3");
    await opened("John 3");
    await userEvent.click(screen.getByRole("button", { name: "again" }));
    const panel = card();
    expect(await within(panel).findByText("No lexicon is installed")).toBeInTheDocument();
    expect(within(panel).getByRole("link", { name: "Library" })).toHaveAttribute(
      "href",
      "/library",
    );
    // The word as written takes the headword's place, and the chips are still there.
    expect(within(panel).getByText("G509")).toBeInTheDocument();
    expect(within(panel).getByText("Adverb")).toBeInTheDocument();
    await userEvent.click(within(panel).getByRole("tab", { name: "Morphology" }));
    expect(await within(panel).findByText("ADV")).toBeInTheDocument();
    expect(within(panel).getByText("Morphology: STEP Bible (CC BY 4.0).")).toBeInTheDocument();
  });

  it("says so when the lexicon has no entry for the number", async () => {
    renderApp(createFakeApi(verse3(word("odd", ["G5000"]))), "/read/BSB/John/3");
    await opened("John 3");
    await userEvent.click(screen.getByRole("button", { name: "odd" }));
    expect(
      await within(card()).findByText("The lexicon has no entry for this number"),
    ).toBeInTheDocument();
    expect(within(card()).getByText("The lexicon has no entry for G5000.")).toBeInTheDocument();
  });

  it("says so when a word has a code but no number", async () => {
    renderApp(createFakeApi(verse3(word("thing", [], ["robinson:ADV"]))), "/read/BSB/John/3");
    await opened("John 3");
    await userEvent.click(screen.getByRole("button", { name: "thing" }));
    expect(
      within(card()).getByText("This word has no Strong's number in this version."),
    ).toBeInTheDocument();
  });

  it("keeps an unknown Greek code visible, says why, and points to the Library", async () => {
    renderApp(createFakeApi(verse3(word("odd", ["G509"], ["robinson:ZZ-1"]))), "/read/BSB/John/3");
    await opened("John 3");
    await userEvent.click(screen.getByRole("button", { name: "odd" }));
    await userEvent.click(within(card()).getByRole("tab", { name: "Morphology" }));
    const panel = card();
    expect(
      await within(panel).findByText("This code is not in the app's tables"),
    ).toBeInTheDocument();
    expect(within(panel).getByText("ZZ-1")).toBeInTheDocument();
    expect(
      within(panel).getByText(/The code is not in the app's morphology tables\./),
    ).toBeInTheDocument();
    expect(within(panel).getByRole("link", { name: "Library" })).toHaveAttribute(
      "href",
      "/library",
    );
  });

  it("gives no Library hint for a code that no module could expand", async () => {
    renderApp(
      createFakeApi(verse3(word("odd", ["G509"], ["strongsMorph:G5719"]))),
      "/read/BSB/John/3",
    );
    await opened("John 3");
    await userEvent.click(screen.getByRole("button", { name: "odd" }));
    await userEvent.click(within(card()).getByRole("tab", { name: "Morphology" }));
    expect(
      await within(card()).findByText("This code is not in the app's tables"),
    ).toBeInTheDocument();
    expect(within(card()).queryByRole("link", { name: "Library" })).toBeNull();
    expect(within(card()).getByText("G5719")).toBeInTheDocument();
  });
});

describe("Word study: keyboard", () => {
  it("has one tab stop in the text, moves with the arrows, and opens with Enter", async () => {
    const user = userEvent.setup();
    renderApp(
      createFakeApi(verse3(word("one", ["G509"]), word("two", ["G26"]), word("three", ["G444"]))),
      "/read/BSB/John/3",
    );
    await opened("John 3");
    const words = ["one", "two", "three"].map((n) => screen.getByRole("button", { name: n }));
    expect(words.map((w) => w.getAttribute("tabindex"))).toEqual(["0", "-1", "-1"]);

    words[0]?.focus();
    await user.keyboard("{ArrowRight}");
    expect(words[1]).toHaveFocus();
    expect(words.map((w) => w.getAttribute("tabindex"))).toEqual(["-1", "0", "-1"]);
    await user.keyboard("{ArrowRight}{ArrowRight}");
    expect(words[2]).toHaveFocus(); // there is no word after the last
    await user.keyboard("{ArrowLeft}");
    expect(words[1]).toHaveFocus();

    // Enter opens the panel and the focus goes into it.
    await user.keyboard("{Enter}");
    const panel = card();
    await within(panel).findByText("ἀγάπη");
    expect(panel).toHaveFocus();

    // Escape closes it and the focus is back on the word.
    await user.keyboard("{Escape}");
    expect(screen.queryByRole("region", { name: "Word study" })).toBeNull();
    await waitFor(() => expect(words[1]).toHaveFocus());
  });

  it("opens with Space too, and a word can wrap like text", async () => {
    const user = userEvent.setup();
    renderApp(createFakeApi(study), "/read/BSB/John/3");
    await opened("John 3");
    const first = screen.getByRole("button", { name: "again" });
    // A <button> never breaks across lines, which left punctuation behind.
    expect(first.tagName).toBe("SPAN");
    first.focus();
    await user.keyboard(" ");
    expect(card()).toBeInTheDocument();
  });

  it("keeps the focus in the text when the word is opened with the mouse", async () => {
    renderApp(createFakeApi(study), "/read/BSB/John/3");
    await opened("John 3");
    const again = screen.getByRole("button", { name: "again" });
    await userEvent.click(again);
    await within(card()).findByText("ἄνωθεν");
    expect(card()).not.toHaveFocus();
    // Escape from the text closes the panel too.
    again.focus();
    await userEvent.keyboard("{Escape}");
    expect(screen.queryByRole("region", { name: "Word study" })).toBeNull();
  });

  it("moves the other way in a right-to-left text", async () => {
    const user = userEvent.setup();
    renderApp(
      createFakeApi({
        ...verse3(word("one", ["H1001"]), word("two", ["H1001"])),
        chapters: {
          "BSB/John/3": {
            direction: "rtl",
            language: "he",
            blocks: [
              {
                type: "paragraph",
                children: [
                  { type: "verse", number: 3 },
                  word("one", ["H1001"]),
                  text(" "),
                  word("two", ["H1001"]),
                ],
              },
            ],
          },
        },
      }),
      "/read/BSB/John/3",
    );
    await opened("John 3");
    const one = screen.getByRole("button", { name: "one" });
    const two = screen.getByRole("button", { name: "two" });
    one.focus();
    await user.keyboard("{ArrowRight}");
    expect(one).toHaveFocus(); // to the right is the word before
    await user.keyboard("{ArrowLeft}");
    expect(two).toHaveFocus();
  });
});

describe("Word study: closing", () => {
  it("closes with its button and with Escape from inside the panel", async () => {
    renderApp(createFakeApi(study), "/read/BSB/John/3");
    await opened("John 3");
    await userEvent.click(screen.getByRole("button", { name: "again" }));
    await within(card()).findByText("ἄνωθεν");
    await userEvent.click(within(card()).getByRole("button", { name: "Close panel" }));
    expect(screen.queryByRole("region", { name: "Word study" })).toBeNull();
    await waitFor(() => expect(screen.getByRole("button", { name: "again" })).toHaveFocus());

    await userEvent.click(screen.getByRole("button", { name: "again" }));
    const tab = await within(card()).findByRole("tab", { name: "Lexicon" });
    tab.focus();
    await userEvent.keyboard("{Escape}");
    expect(screen.queryByRole("region", { name: "Word study" })).toBeNull();
  });

  it("closes when Study marks are turned off", async () => {
    renderApp(createFakeApi(study), "/read/BSB/John/3");
    await opened("John 3");
    await userEvent.click(screen.getByRole("button", { name: "again" }));
    await within(card()).findByText("ἄνωθεν");
    await userEvent.click(screen.getByRole("button", { name: "Study marks" }));
    await waitFor(() => expect(screen.queryByRole("region", { name: "Word study" })).toBeNull());
    expect(screen.queryByRole("button", { name: "again" })).toBeNull();
  });

  it("shows another word in the same panel when another is chosen", async () => {
    renderApp(
      createFakeApi(verse3(word("one", ["G509"]), word("two", ["G26"]))),
      "/read/BSB/John/3",
    );
    await opened("John 3");
    await userEvent.click(screen.getByRole("button", { name: "one" }));
    await within(card()).findByText("ἄνωθεν");
    await userEvent.click(screen.getByRole("button", { name: "two" }));
    expect(await within(card()).findByText("ἀγάπη")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "one" })).not.toHaveAttribute("data-state");
    expect(screen.getByRole("button", { name: "two" })).toHaveAttribute("data-state", "selected");
  });

  it("is not left open on a word that the next chapter does not have", async () => {
    // A new chapter is a new screen, so nothing from the last one stays.
    renderApp(createFakeApi(study), "/read/BSB/John/3");
    await opened("John 3");
    await userEvent.click(screen.getByRole("button", { name: "again" }));
    await within(card()).findByText("ἄνωθεν");
    await userEvent.click(screen.getByRole("button", { name: "Next chapter" }));
    await opened("John 4");
    expect(screen.queryByRole("region", { name: "Word study" })).toBeNull();
  });
});

describe("Word study: a narrow window", () => {
  it("is one column, does not hold the page, closes with Escape and gives the focus back", async () => {
    mockColorScheme(false, false, true);
    const { container } = renderApp(createFakeApi(study), "/read/BSB/John/3");
    await opened("John 3");
    const again = screen.getByRole("button", { name: "again" });
    again.focus();
    await userEvent.click(again);
    const dock = await screen.findByRole("region", { name: "Word study" });
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(await within(dock).findByText("ἄνωθεν")).toBeInTheDocument();
    expect(within(dock).getByText("“again” in John 3:4")).toBeInTheDocument();
    expect(within(dock).queryByText(/^Tapped in/)).toBeNull();
    expect(await violations(container)).toEqual([]);

    // Nothing is dimmed or held: the text is still there to be used.
    expect(screen.getByRole("button", { name: "again" })).toBeEnabled();
    await userEvent.click(within(dock).getByRole("button", { name: "Close" }));
    expect(screen.queryByRole("region", { name: "Word study" })).toBeNull();
    await waitFor(() => expect(again).toHaveFocus());

    await userEvent.click(again);
    const tab = await within(await screen.findByRole("region", { name: "Word study" })).findByRole(
      "tab",
      { name: "Lexicon" },
    );
    tab.focus();
    await userEvent.keyboard("{Escape}");
    expect(screen.queryByRole("region", { name: "Word study" })).toBeNull();
  });
});

describe("Word study: the height of the dock", () => {
  const grip = () => within(card()).getByRole("separator", { name: "Resize word study" });
  const height = () => Number(grip().getAttribute("aria-valuenow"));
  const openIt = async () => {
    renderApp(createFakeApi(study), "/read/BSB/John/3");
    await opened("John 3");
    await userEvent.click(screen.getByRole("button", { name: "again" }));
    await within(card()).findByText("ἄνωθεν");
  };

  it("grows and shrinks with the arrow keys, within limits, and is kept for the next time", async () => {
    await openIt();
    const start = height();
    grip().focus();
    await userEvent.keyboard("{ArrowUp}");
    expect(height()).toBe(start + 24);
    await userEvent.keyboard("{ArrowDown}{ArrowDown}");
    expect(height()).toBe(start - 24);
    await userEvent.keyboard("{Home}");
    expect(height()).toBe(180);
    await userEvent.keyboard("{ArrowDown}");
    expect(height()).toBe(180);
    await userEvent.keyboard("{End}");
    expect(height()).toBe(Number(grip().getAttribute("aria-valuemax")));
    await userEvent.keyboard("a");
    expect(card()).toHaveStyle({ height: `${height()}px` });

    // Closed and opened again, it has the height the person left it at.
    const left = height();
    await userEvent.keyboard("{Home}{Escape}");
    expect(screen.queryByRole("region", { name: "Word study" })).toBeNull();
    await userEvent.click(screen.getByRole("button", { name: "again" }));
    await within(card()).findByText("ἄνωθεν");
    expect(height()).not.toBe(left);
    expect(height()).toBe(180);
  });

  it("follows a drag on the grip", async () => {
    await openIt();
    const start = height();
    const g = grip();
    fireEvent.pointerDown(g, { clientY: 500, pointerId: 1 });
    fireEvent.pointerMove(g, { clientY: 450, pointerId: 1 });
    expect(height()).toBe(start + 50);
    fireEvent.pointerMove(g, { clientY: 480, pointerId: 1 });
    fireEvent.pointerUp(g, { pointerId: 1 });
    expect(height()).toBe(start + 20);
    // A move with no button held changes nothing.
    fireEvent.pointerMove(g, { clientY: 100, pointerId: 1 });
    expect(height()).toBe(start + 20);
    expect(localStorage.getItem("maalah.dock-height")).toBe(String(start + 20));
  });

  it("scrolls the word up when the dock would hide it", async () => {
    renderApp(createFakeApi(study), "/read/BSB/John/3");
    await opened("John 3");
    const page = document.querySelector("main") as HTMLElement;
    page.scrollTop = 0;
    const rects = vi.spyOn(Element.prototype, "getBoundingClientRect").mockImplementation(function (
      this: Element,
    ) {
      const at = (top: number, h: number) =>
        ({ top, bottom: top + h, height: h, left: 0, right: 0, width: 0, x: 0, y: top }) as DOMRect;
      if (this.tagName === "MAIN") return at(0, 800);
      if (this.getAttribute("aria-label") === "Word study") return at(500, 300);
      if (this.hasAttribute("data-word-key")) return at(600, 20);
      return at(0, 0);
    });
    try {
      await userEvent.click(screen.getByRole("button", { name: "again" }));
      await within(card()).findByText("ἄνωθεν");
      // The word ends at 620 and the dock starts at 500 (12 px of room are kept).
      await waitFor(() => expect(page.scrollTop).toBe(132));
    } finally {
      rects.mockRestore();
    }
  });
});

describe("Word study: Parallel", () => {
  it("opens from a word of any version, with one tab stop for each", async () => {
    renderApp(createFakeApi(study), "/read/BSB/John/3?with=KJV");
    await screen.findByRole("heading", { level: 1, name: "John 3" });
    await waitFor(() => expect(screen.queryByText(/^Loading /)).toBeNull());
    const stops = screen
      .getAllByRole("button", { name: /^BSB$|^KJV$/ })
      .filter((b) => b.hasAttribute("data-word-key"));
    expect(stops.length).toBeGreaterThan(0);
    const tabbable = document.querySelectorAll('[data-word-key][tabindex="0"]');
    expect(tabbable.length).toBe(2);
    const groups = Array.from(tabbable).map((t) =>
      t.closest("[data-group]")?.getAttribute("data-group"),
    );
    expect(groups.sort()).toEqual(["BSB", "KJV"]);

    const kjvWord = document.querySelector<HTMLElement>('[data-group="KJV"] [data-word-key]');
    if (!kjvWord) throw new Error("no word in the KJV pane");
    await userEvent.click(kjvWord);
    const panel = await screen.findByRole("region", { name: "Word study" });
    expect(within(panel).getByText(/^Tapped in John 3:1: “KJV/)).toBeInTheDocument();
    expect(kjvWord).toHaveAttribute("data-state", "selected");
    // The same word in the other version is not marked.
    expect(document.querySelectorAll('[data-state="selected"]').length).toBe(1);
  });
});

describe("Word study: access", () => {
  it("has no axe violations with the card open, in the Lexicon and the Morphology tab", async () => {
    const { container } = renderApp(createFakeApi(study), "/read/BSB/John/3");
    await opened("John 3");
    await userEvent.click(screen.getByRole("button", { name: "again" }));
    await within(card()).findByText("ἄνωθεν");
    expect(await violations(container)).toEqual([]);
    await userEvent.click(within(card()).getByRole("tab", { name: "Morphology" }));
    await within(card()).findByText("ADV");
    expect(await violations(container)).toEqual([]);
  });
});

describe("Word study: which number a word opens on", () => {
  it("opens on the first tagged number, a particle or not, as STEP does", async () => {
    renderApp(createFakeApi(verse3(word("created", ["H853", "H1001"]))), "/read/BSB/John/3");
    await opened("John 3");
    await userEvent.click(screen.getByRole("button", { name: "created" }));
    const tab = (name: RegExp) => within(card()).getByRole("tab", { name });
    expect(tab(/H853$/)).toHaveAttribute("aria-selected", "true");
    expect(tab(/H1001$/)).toHaveAttribute("aria-selected", "false");
  });

  it("keeps a verb's code off the tab of the object marker", async () => {
    const tagged = word("created", ["H853", "H1254"], ["strongMorph:TH8804"]);
    renderApp(createFakeApi(verse3(tagged)), "/read/BSB/John/3");
    await opened("John 3");
    await userEvent.click(screen.getByRole("button", { name: "created" }));
    const morphology = () => within(card()).queryByRole("tab", { name: "Morphology" });
    expect(morphology()).toBeNull();
    await userEvent.click(within(card()).getByRole("tab", { name: /H1254$/ }));
    await waitFor(() => expect(morphology()).toBeInTheDocument());
  });

  it("keeps a verb's code off the tab of a noun tagged with the verb", async () => {
    const tagged = word("displease", ["H1001", "H1254"], ["strongMorph:TH8799"]);
    renderApp(createFakeApi(verse3(tagged)), "/read/BSB/John/3");
    await opened("John 3");
    await userEvent.click(screen.getByRole("button", { name: "displease" }));
    await within(card()).findByRole("tab", { name: /erets · H1001$/ });
    expect(within(card()).queryByRole("tab", { name: "Morphology" })).toBeNull();
  });

  it("shows a number tagged twice once, keeps both verb codes and says why", async () => {
    const tagged = word("stolen", ["H1589", "H1589"], ["strongMorph:TH8735", "strongMorph:TH8800"]);
    const api = createFakeApi(verse3(tagged));
    const expand = vi.spyOn(api, "expandMorphology");
    renderApp(api, "/read/BSB/John/3");
    await opened("John 3");
    await userEvent.click(screen.getByRole("button", { name: "stolen" }));
    expect(within(card()).queryByRole("tab", { name: /H1589/ })).toBeNull();
    expect(within(card()).getAllByText("H1589", { selector: ".ml-chip" })).toHaveLength(1);
    await userEvent.click(within(card()).getByRole("tab", { name: "Morphology" }));
    expect(await within(card()).findByText("This version tags H1589 twice here")).toBeVisible();
    expect(expand).toHaveBeenLastCalledWith(["strongMorph:TH8735", "strongMorph:TH8800"]);
  });

  it.each([
    ["a noun", "H1001", ["strongMorph:TH8675"], false],
    ["a verb", "H1254", ["strongMorph:TH8676", "strongMorph:TH8804"], true],
  ])("does not call a written and read word of %s a repeated verb", async (_, n, morph, tab) => {
    renderApp(createFakeApi(verse3(word("tagged", [n, n], morph))), "/read/BSB/John/3");
    await opened("John 3");
    await userEvent.click(screen.getByRole("button", { name: "tagged" }));
    const morphology = () => within(card()).queryByRole("tab", { name: "Morphology" });
    if (tab) await userEvent.click(await within(card()).findByRole("tab", { name: "Morphology" }));
    else expect(morphology()).toBeNull();
    await within(card()).findByText(tab ? "TH8804" : n, { selector: tab ? "span" : ".ml-chip" });
    expect(within(card()).queryByText(/Hebrew often repeats a verb/)).toBeNull();
    expect(within(card()).queryByText("TH8676")).toBeNull();
  });

  it("stays on the Morphology tab when going back to the word's own number", async () => {
    renderApp(createFakeApi(study), "/read/BSB/John/3");
    await opened("John 3");
    await userEvent.click(screen.getByRole("button", { name: "again" }));
    await userEvent.click(await within(card()).findByRole("button", { name: "Open G507" }));
    await within(card()).findByText("ἄνω");
    await userEvent.click(within(card()).getByRole("tab", { name: "Morphology" }));
    await userEvent.click(within(card()).getByRole("tab", { name: /G509$/ }));
    await within(card()).findByText("ADV");
    expect(within(card()).getByRole("tab", { name: "Morphology" })).toHaveAttribute(
      "aria-selected",
      "true",
    );
  });

  it("marks the words of both numbers, whichever tab is open", async () => {
    renderApp(
      createFakeApi(
        verse3(
          word("one", ["G509", "G26"]),
          word("two", ["G0509"]),
          word("love", ["G26"]),
          word("four", ["G444"]),
        ),
      ),
      "/read/BSB/John/3",
    );
    await opened("John 3");
    const button = (name: string) => screen.getByRole("button", { name });
    const marked = () => {
      expect(button("one")).toHaveAttribute("data-state", "selected");
      expect(button("two")).toHaveAttribute("data-state", "related");
      expect(button("love")).toHaveAttribute("data-state", "related");
      expect(button("four")).not.toHaveAttribute("data-state");
    };
    await userEvent.click(button("one"));
    marked();
    await userEvent.click(within(card()).getByRole("tab", { name: /G26$/ }));
    marked();
    await userEvent.click(within(card()).getByRole("button", { name: "Close panel" }));
    expect(button("two")).not.toHaveAttribute("data-state");
  });

  it("marks them in the other versions of Parallel too", async () => {
    renderApp(createFakeApi(study), "/read/BSB/John/3?with=KJV");
    await screen.findByRole("heading", { level: 1, name: "John 3" });
    await waitFor(() => expect(screen.queryByText(/^Loading /)).toBeNull());
    const first = (group: string) =>
      document.querySelector<HTMLElement>(`[data-group="${group}"] [data-word-key]`);
    const bsb = first("BSB");
    if (!bsb) throw new Error("no word in the BSB pane");
    await userEvent.click(bsb);
    expect(first("KJV")).toHaveAttribute("data-state", "related");
  });
});

describe("Word study: outside lookup", () => {
  it("offers Perseus for a Greek word without a code, and opens it outside the app", async () => {
    const api = createFakeApi(verse3(word("again,", ["G509"])));
    renderApp(api, "/read/BSB/John/3");
    await opened("John 3");
    await userEvent.click(screen.getByRole("button", { name: "again," }));
    const link = await within(card()).findByRole("link", { name: "Lookup morphologies" });
    await userEvent.click(link);
    expect(api.state.opened).toEqual([
      `https://www.perseus.tufts.edu/hopper/morph?l=${encodeURIComponent("ἄνωθεν")}&la=greek`,
    ]);
    expect(within(card()).getByText(/Needs internet/)).toBeInTheDocument();
  });

  it("looks up the word as written in a Greek text", async () => {
    const api = createFakeApi(verse3(word("λόγος,", ["G509"])));
    renderApp(api, "/read/BSB/John/3");
    await opened("John 3");
    await userEvent.click(screen.getByRole("button", { name: "λόγος," }));
    const link = await within(card()).findByRole("link", { name: "Lookup morphologies" });
    expect(link).toHaveAttribute("href", expect.stringContaining(encodeURIComponent("λόγος")));
    expect(link.getAttribute("href")).not.toContain("%2C");
  });

  it("offers nothing when the word has a code", async () => {
    renderApp(createFakeApi(study), "/read/BSB/John/3");
    await opened("John 3");
    await userEvent.click(screen.getByRole("button", { name: "again" }));
    await within(card()).findByText("ἄνωθεν");
    expect(within(card()).queryByRole("link", { name: "Lookup morphologies" })).toBeNull();
  });
});

describe("Word study: a version without word data", () => {
  const plain = verse3({ type: "text", text: "No tags here.", marks: [] });
  const marks = () => screen.getByRole("button", { name: "Study marks" });

  it("dims Study marks, says why when pressed, and keeps the setting", async () => {
    const api = createFakeApi(plain);
    renderApp(api, "/read/BSB/John/3");
    await opened("John 3");
    await waitFor(() => expect(marks()).toHaveAttribute("aria-disabled", "true"));
    expect(marks()).not.toHaveAttribute("aria-pressed");
    await userEvent.click(marks());
    expect(await screen.findByText("BSB has no word data here")).toBeInTheDocument();
    expect(api.state.settings.studyMarks).toBe(true);
  });

  it("leaves Study marks as they are where there is data", async () => {
    renderApp(createFakeApi(study), "/read/BSB/John/3");
    await opened("John 3");
    expect(marks()).toHaveAttribute("aria-pressed", "true");
    expect(marks()).not.toHaveAttribute("aria-disabled");
  });
});

describe("Word study: words that light up together", () => {
  const button = (name: string) => screen.getByRole("button", { name });
  const state = (name: string) => button(name).getAttribute("data-state");

  it("marks every word with one of the numbers, and related words more lightly", async () => {
    renderApp(
      createFakeApi(
        verse3(
          word("created", ["H853", "H1254"]),
          word("make", ["H1254"]),
          word("and", ["H853"]),
          word("him", ["H776", "H853"]),
          word("sun", ["H1001"]),
        ),
      ),
      "/read/BSB/John/3",
    );
    await opened("John 3");
    await userEvent.click(button("created"));
    expect(state("make")).toBe("related");
    // A common number marks only the words that begin with it.
    expect(state("and")).toBe("related");
    expect(state("him")).toBeNull();
    // H1001 is related to H1254 in the fake lexicon.
    await waitFor(() => expect(state("sun")).toBe("similar"));
  });

  it("lights nothing for the Greek article, as STEP does", async () => {
    renderApp(
      createFakeApi(
        verse3(
          word("love", ["G3588", "G26"]),
          word("God", ["G3588", "G2316"]),
          word("loveth", ["G26"]),
        ),
      ),
      "/read/BSB/John/3",
    );
    await opened("John 3");
    await userEvent.click(button("love"));
    expect(state("loveth")).toBe("related");
    expect(state("God")).toBeNull();
  });
});

describe("Word study: See also", () => {
  it("lists the numbers once, without the repeated words", async () => {
    renderApp(createFakeApi(verse3(word("love", ["G26"]))), "/read/BSB/John/3");
    await opened("John 3");
    await userEvent.click(screen.getByRole("button", { name: "love" }));
    const list = await within(card()).findByRole("list");
    expect(
      within(list)
        .getAllByRole("listitem")
        .map((i) => i.textContent),
    ).toEqual(["G25", "H160"]);
    expect(within(card()).queryByText(/see GREEK for/)).toBeNull();
    expect(within(list).getByRole("button", { name: "Open G25" })).toBeInTheDocument();
  });
});

describe("Word study: verses", () => {
  const openVerses = async () => {
    await opened("John 3");
    await userEvent.click(screen.getByRole("button", { name: "again" }));
    await userEvent.click(within(card()).getByRole("tab", { name: "Verses" }));
    return within(card()).findByRole("list", { name: "Verses with G509" });
  };

  it("lists the verses with the number and marks the word in them", async () => {
    renderApp(createFakeApi(study), "/read/BSB/John/3");
    const list = await openVerses();
    expect(within(card()).getByText(/in the BSB (has|have) G509/)).toBeInTheDocument();
    expect(within(list).getByRole("button", { name: "John 3:3" })).toBeInTheDocument();
    expect(list.querySelector("mark")).toHaveTextContent("again");
    expect(await violations(document.body)).toEqual([]);
  });

  it("shows a chosen verse with the panel still open on the list", async () => {
    renderApp(createFakeApi(study), "/read/BSB/John/3");
    const list = await openVerses();
    await userEvent.click(within(list).getByRole("button", { name: "John 3:3" }));
    expect(
      await within(card()).findByRole("list", { name: "Verses with G509" }),
    ).toBeInTheDocument();
    expect(within(card()).getByRole("tab", { name: "Verses" })).toHaveAttribute(
      "aria-selected",
      "true",
    );
  });
});

describe("Word study: verses, after the review", () => {
  const openVerses = async () => {
    await opened("John 3");
    await userEvent.click(screen.getAllByRole("button", { name: "again" })[0] as HTMLElement);
    await userEvent.click(within(card()).getByRole("tab", { name: "Verses" }));
    return within(card()).findByRole("list", { name: "Verses with G509" });
  };

  it("shows a verse of another pane's list in the first version's numbering", async () => {
    const api = createFakeApi(study);
    const real = api.search.bind(api);
    // Whatever the KJV pane's word is tagged with, its list has the verses with G509.
    vi.spyOn(api, "search").mockImplementation((query, offset, limit) =>
      real({ ...query, text: "G509" }, offset, limit),
    );
    const convert = vi
      .spyOn(api, "convertPlace")
      .mockResolvedValue({ book: "John", chapter: 1, verse: 13 });
    renderApp(api, "/read/BSB/John/3?with=KJV");
    await opened("John 3");
    const word = await waitFor(() => {
      const found = document.querySelector<HTMLElement>('[data-group="KJV"] [data-word-key]');
      if (!found) throw new Error("no word in the KJV pane");
      return found;
    });
    await userEvent.click(word);
    await userEvent.click(within(card()).getByRole("tab", { name: "Verses" }));
    const list = await within(card()).findByRole("list", { name: /^Verses with/ });
    await userEvent.click(within(list).getByRole("button", { name: "John 3:3" }));
    expect(convert).toHaveBeenCalledWith("KJV", "BSB", { book: "John", chapter: 3, verse: 3 });
    await opened("John 1");
  });

  it("keeps the list scrolled where it was when the text moves", async () => {
    const tops = new WeakMap<Element, number>();
    const own = Object.getOwnPropertyDescriptor(Element.prototype, "scrollTop");
    Object.defineProperty(Element.prototype, "scrollTop", {
      configurable: true,
      get() {
        return tops.get(this) ?? 0;
      },
      set(top: number) {
        tops.set(this, top);
      },
    });
    try {
      const api = createFakeApi(study);
      const real = api.search.bind(api);
      // The verses with G1080, one of which is in another chapter.
      vi.spyOn(api, "search").mockImplementation((query, offset, limit) =>
        real({ ...query, text: "G1080" }, offset, limit),
      );
      renderApp(api, "/read/BSB/John/3");
      const list = await openVerses();
      const box = list.closest(".overflow-y-auto") as HTMLElement;
      box.scrollTop = 120;
      const before = list;
      await userEvent.click(within(list).getByRole("button", { name: "John 1:13" }));
      await opened("John 1");
      const after = await within(card()).findByRole("list", { name: "Verses with G509" });
      expect(after).not.toBe(before);
      await waitFor(() => expect(after.closest(".overflow-y-auto")?.scrollTop).toBe(120));
      // Only that once: a list opened afterwards, such as another number's, starts at its top.
      const panel = after.closest(".overflow-y-auto") as HTMLElement;
      panel.scrollTop = 0;
      await userEvent.click(within(card()).getByRole("tab", { name: "Lexicon" }));
      await userEvent.click(within(card()).getByRole("tab", { name: "Verses" }));
      await within(card()).findByRole("list", { name: "Verses with G509" });
      expect((card().querySelector(".overflow-y-auto") as HTMLElement).scrollTop).toBe(0);
    } finally {
      if (own) Object.defineProperty(Element.prototype, "scrollTop", own);
    }
  });

  it("moves the focus to the added verses when the last Show more goes", async () => {
    const api = createFakeApi(study);
    const real = api.search.bind(api);
    vi.spyOn(api, "search").mockImplementation(async (query, offset) => {
      const all = await real(query, 0, 100);
      // Two pages of one verse each.
      return { ...all, total: 21, hits: all.hits.slice(offset ? 1 : 0, offset ? 2 : 1) };
    });
    renderApp(api, "/read/BSB/John/3");
    const list = await openVerses();
    within(card())
      .getByRole("button", { name: /Show \d+ more/ })
      .focus();
    await userEvent.keyboard("{Enter}");
    await waitFor(() =>
      expect(within(list).getByRole("button", { name: "John 3:7" })).toHaveFocus(),
    );
  });
});
