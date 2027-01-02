import { fireEvent, render, screen } from "@testing-library/react";
import { createFakeApi, defaultSettings } from "@/ipc/fake";
import type { Block, Chapter, Inline } from "@/ipc/types";
import { ChapterView, noteDirection, type ViewOptions } from "./ChapterView";

const settings = { ...defaultSettings, studyMarks: true };
const text = (t: string, marks: Array<"jesus"> = []): Inline => ({
  type: "text",
  text: t,
  marks,
});

async function fakeChapter(book: string, n: number): Promise<Chapter> {
  return createFakeApi().getChapter("BSB", book, n);
}

function view(blocks: Block[], opts: Partial<ViewOptions> = {}, extra: Partial<Chapter> = {}) {
  const base: Chapter = {
    module: "BSB",
    book: "John",
    bookName: "John",
    chapter: 1,
    title: "John 1",
    previous: null,
    next: null,
    direction: "ltr",
    language: "en",
    intro: [],
    blocks,
    empty: false,
    warnings: 0,
  };
  return render(<ChapterView chapter={{ ...base, ...extra }} opts={{ settings, ...opts }} />);
}

describe("ChapterView", () => {
  it("draws Psalm 119 with Study marks on within the render limit", async () => {
    const chapter = await fakeChapter("Ps", 119);
    const words = JSON.stringify(chapter).split('"type":"word"').length - 1;
    expect(words).toBeGreaterThan(1900); // about the weight of the real chapter
    // Best of three, so that a busy machine does not fail the check; the first one is cold.
    // The 300 ms target is for a person's machine. A shared CI runner with coverage on is much
    // slower in jsdom (472 ms measured), so there the limit only catches code that has become
    // much slower, for example a loop that grows with the square of the words.
    // biome-ignore lint/complexity/useLiteralKeys: strict TypeScript only allows env keys by index
    const limit = process.env["CI"] ? 1000 : 300;
    const times: number[] = [];
    let container = document.body;
    for (let i = 0; i < 3; i++) {
      const started = performance.now();
      const shown = render(<ChapterView chapter={chapter} opts={{ settings }} />);
      times.push(performance.now() - started);
      container = shown.container;
      if (i < 2) shown.unmount();
    }
    const ms = Math.min(...times);
    const elements = container.querySelectorAll("*").length;
    // The figure for the pull request: run `pnpm test -- chapterView` to see it.
    process.stdout.write(
      `Psalm 119, Study marks on: ${words} words, ${elements} elements, ${times.map((t) => t.toFixed(0)).join("/")} ms\n`,
    );
    expect(container.querySelectorAll("[data-strongs]").length).toBe(words);
    expect(ms).toBeLessThan(limit);
  });

  it("does not draw an element per word when Study marks are off", async () => {
    const chapter = await fakeChapter("Ps", 119);
    const { container } = render(
      <ChapterView chapter={chapter} opts={{ settings: { ...settings, studyMarks: false } }} />,
    );
    expect(container.querySelector("[data-strongs]")).toBeNull();
    expect(container.textContent).toContain("Invented text of Psalms 119:176");
  });

  it("indents poetry lines by level and hangs a long line under its start", () => {
    const { container } = view([
      {
        type: "lines",
        lines: [
          { indent: 0, children: [text("first")] },
          { indent: 2, children: [text("third level")] },
        ],
      },
    ]);
    const lines = container.querySelectorAll<HTMLElement>("article div div div");
    expect(lines[0]?.style.paddingInlineStart).toBe("1.5em");
    expect(lines[1]?.style.paddingInlineStart).toBe("4.5em");
    expect(lines[0]?.style.textIndent).toBe("-1.5em");
  });

  it("makes a heading and marks a psalm title that is part of the verse", () => {
    const { getByRole } = view([
      { type: "heading", level: 1, canonical: false, children: [text("A heading")] },
      { type: "heading", level: 3, canonical: true, children: [text("Of David")] },
    ]);
    expect(getByRole("heading", { level: 2, name: "A heading" })).toBeInTheDocument();
    expect(getByRole("heading", { level: 3, name: "Of David" })).toHaveStyle({
      textAlign: "center",
    });
  });

  it("shows a line break inside a verse as a break", () => {
    const { container } = view([
      { type: "paragraph", children: [text("A HEADING"), { type: "break" }, text("The text.")] },
    ]);
    expect(container.querySelector("p br")).not.toBeNull();
  });

  it("applies every mark", () => {
    const marks = [
      "italic",
      "bold",
      "small_caps",
      "sup",
      "sub",
      "added",
      "divine_name",
      "jesus",
    ] as const;
    const { container } = view([
      { type: "paragraph", children: marks.map((m) => ({ type: "text", text: m, marks: [m] })) },
    ]);
    expect(container.querySelectorAll("i")).toHaveLength(2); // italic and added
    expect(container.querySelector("b")?.textContent).toBe("bold");
    expect(container.querySelector("sup")?.textContent).toBe("sup");
    expect(container.querySelector("sub")?.textContent).toBe("sub");
    expect(container.querySelectorAll(".\\[font-variant\\:small-caps\\]")).toHaveLength(2);
    expect(container.querySelector(".ml-rl")?.textContent).toBe("jesus");
  });

  it("does not show a variant reading", () => {
    const { container } = view([
      {
        type: "paragraph",
        children: [text("seen "), { type: "variant", kind: "x", children: [text("hidden")] }],
      },
    ]);
    expect(container.textContent).toContain("seen");
    expect(container.textContent).not.toContain("hidden");
  });

  it("marks a verse range, not the notes in it, and not the verses around it", () => {
    const { container } = view(
      [
        {
          type: "paragraph",
          children: [
            { type: "verse", number: 1 },
            text("outside "),
            { type: "verse", number: 2 },
            text("inside "),
            { type: "note", number: 1, label: "a", children: [text("note text")] },
            { type: "verse", number: 3 },
            text("after"),
          ],
        },
      ],
      { marked: { from: 2, to: 2 } },
    );
    const marked = Array.from(container.querySelectorAll("mark")).map((m) => m.textContent);
    expect(marked).toEqual(["inside "]);
  });

  it("puts a prefix on the verse ids so panes of one page do not clash", () => {
    const { container } = view(
      [{ type: "paragraph", children: [{ type: "verse", number: 4 }, text("x")] }],
      { idPrefix: "p2-v" },
    );
    expect(container.querySelector("#p2-v4")).not.toBeNull();
  });
});

describe("ChapterView spacing", () => {
  const verse = (number: number): Inline => ({ type: "verse", number });
  const note: Inline = {
    type: "note",
    number: 1,
    label: "a",
    kind: "footnote",
    children: [text("A note.")],
  };

  it("puts a space before a verse number when the module has none", () => {
    const { container } = view([
      { type: "paragraph", children: [verse(1), text("I shall not want."), verse(2), text("He")] },
    ]);
    expect(container.textContent).toContain("want. 2He");
  });

  it("keeps closing punctuation before an opened note", () => {
    const { container } = view([
      { type: "paragraph", children: [verse(3), text("again"), note, text(".” Then")] },
    ]);
    const marker = container.querySelector("button");
    expect(marker?.nextSibling?.textContent).toBe(".”");
  });

  it.each([
    ["in the same text", [text('"Come')]],
    [
      "before a marked word",
      [
        text('"'),
        { type: "word", strongs: ["G1"], lemma: [], morph: [], children: [text("Come")] },
      ],
    ],
  ] as Array<[string, Inline[]]>)("keeps an opening quote with its sentence, %s", (_, after) => {
    const { container } = view([
      { type: "paragraph", children: [verse(3), text("said, "), note, ...after] },
    ]);
    fireEvent.click(container.querySelector("button") as HTMLElement);
    expect(container.textContent).toMatch(/A note\..*"Come/);
  });
});

describe("the direction of a note", () => {
  it("follows the words of the note, not the Bible", () => {
    expect(noteDirection("Or a firmament.", "rtl")).toEqual({ dir: "ltr", lang: "" });
    expect(noteDirection("רקיע means an expanse here.", "rtl")).toEqual({ dir: "ltr", lang: "" });
    expect(noteDirection("ראה בראשית א", "rtl")).toEqual({});
    expect(noteDirection("Or a firmament.", "ltr")).toEqual({});
    expect(noteDirection("1:2", "rtl")).toEqual({});
    // Mostly Hebrew by letters, and still an English note (THOT's Ketiv and Qere).
    expect(noteDirection("For Ketiv אבגדהוזח Qere= אבגדהוזח", "rtl").dir).toBe("ltr");
    // Capital sigla alone do not make a Hebrew note English.
    expect(noteDirection("BHS ראה בראשית א", "rtl")).toEqual({});
  });
});

describe("display switches", () => {
  const words = (text: string): Inline => ({ type: "text", text, marks: [] });
  const verse = (number: number): Inline => ({ type: "verse", number });
  const heading = (text: string, canonical: boolean): Block => ({
    type: "heading",
    canonical,
    children: [words(text)],
  });
  const blocks: Block[] = [
    heading("A section", false),
    heading("A Psalm of David.", true),
    {
      type: "paragraph",
      children: [verse(1), words("One. "), verse(2), words("Two. "), verse(3), words("Three.")],
    },
    { type: "lines", lines: [{ indent: 1, children: [verse(4), words("Four.")] }] },
  ];

  it("leaves out headings that are not part of the text", () => {
    view(blocks, { settings: { ...settings, headings: false } });
    expect(screen.queryByText("A section")).toBeNull();
    expect(screen.getByRole("heading", { name: "A Psalm of David." })).toBeInTheDocument();
    expect(screen.getByText(/Three\./)).toBeInTheDocument();
  });

  it.each([true, false])("starts each verse on a new line (numbers %s)", (verseNumbers) => {
    const { container } = view(blocks, {
      settings: { ...settings, verseNumbers, verseLines: true },
    });
    // Verses 2 and 3 run on in the paragraph; 1 and 4 already start a line.
    expect(container.querySelectorAll("br")).toHaveLength(2);
    expect(container.querySelector("#v3")).not.toBeNull();
    expect(container.querySelector("#v3")?.closest("p")?.querySelectorAll("br")).toHaveLength(2);
  });

  it("adds no break with the switch off", () => {
    const { container } = view(blocks);
    expect(container.querySelectorAll("br")).toHaveLength(0);
  });
});
