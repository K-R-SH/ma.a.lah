import {
  addShown,
  FORMS,
  inked,
  lineOf,
  MOODS,
  NONE_SHOWN,
  noGrammarMessage,
  pointing,
  STEMS,
  shownIn,
  TENSES,
} from "@/components/reader/grammar";
import type { Block, Grammar, GrammarStyle, Inline, Matched } from "@/ipc/types";

const style: GrammarStyle = {
  tenses: {},
  moods: {},
  forms: {},
  stems: {},
  swap: false,
  voiceTint: false,
  nouns: false,
};

const word = (grammar: Grammar, matched = false): Inline => ({
  type: "word",
  strongs: [],
  lemma: [],
  morph: [],
  ...(matched ? { matched: [{} as Matched] } : {}),
  grammar,
  children: [],
});

const paragraph = (...children: Inline[]): Block => ({ type: "paragraph", children });

describe("the lines of verbs", () => {
  it("draws every Greek tense and mood as STEP does", () => {
    const shapes = TENSES.map(
      (t) => lineOf({ type: "greek_verb", tense: t.id, mood: "indicative" }, style)?.shape,
    );
    expect(shapes).toEqual(["dashes", "arrow", "solid", "double", "double", "dots"]);
    const colours = MOODS.map(
      (m) => lineOf({ type: "greek_verb", tense: "aorist", mood: m.id }, style)?.colour,
    );
    expect(colours).toEqual(["ink", "red", "orange", "orange", "blue", "magenta"]);
  });

  it("draws every Hebrew form and stem group as STEP does", () => {
    const shapes = FORMS.map(
      (f) =>
        lineOf({ type: "hebrew_verb", form: f.id, stem: "simple", voice: "active" }, style)?.shape,
    );
    expect(shapes).toEqual([
      "short_back_arrow",
      "arrow",
      "dash_dot_dot",
      "dash_dot",
      "solid",
      "dashes",
    ]);
    const colours = STEMS.map(
      (s) =>
        lineOf({ type: "hebrew_verb", form: "past", stem: s.id, voice: "active" }, style)?.colour,
    );
    expect(colours).toEqual(["ink", "red", "blue"]);
  });

  it("follows the chosen style, and leaves a switched off part plain", () => {
    const own: GrammarStyle = {
      ...style,
      tenses: { aorist: { shape: "dots", off: false }, present: { off: true } },
      moods: { indicative: { colour: "#123456", off: false } },
    };
    expect(lineOf({ type: "greek_verb", tense: "aorist", mood: "indicative" }, own)).toEqual({
      shape: "dots",
      colour: "#123456",
    });
    expect(lineOf({ type: "greek_verb", tense: "present", mood: "indicative" }, own)).toBeNull();
    expect(lineOf({ type: "noun", gender: "masculine" }, own)).toBeNull();
    expect(inked("ink")).toEqual({ "data-ink": "ink" });
    expect(inked("#123456")).toEqual({ style: { "--gl": "#123456" } });
  });

  it("draws a code that lacks a tense or a mood with the one it has", () => {
    expect(lineOf({ type: "greek_verb", mood: "participle" }, style)).toEqual({
      shape: "solid",
      colour: "magenta",
    });
    expect(lineOf({ type: "greek_verb", tense: "future" }, style)?.shape).toBe("dots");
  });

  it("turns only the arrows round for right-to-left text", () => {
    expect(pointing("arrow", true)).toBe("back_arrow");
    expect(pointing("short_back_arrow", true)).toBe("short_arrow");
    expect(pointing("dash_dot", true)).toBe("dash_dot");
    expect(pointing("arrow", false)).toBe("arrow");
  });
});

describe("what the key has to explain", () => {
  const greek = word({ type: "greek_verb", tense: "aorist" });
  const hebrew = word({ type: "hebrew_verb", form: "past", stem: "simple", voice: "active" }, true);

  it("finds the verbs inside lines and phrases", () => {
    const lines: Block = {
      type: "lines",
      lines: [{ indent: 0, children: [{ type: "reference", children: [hebrew] }] }],
    };
    expect(addShown(NONE_SHOWN, [paragraph(greek), lines], true)).toEqual({
      greek: true,
      hebrew: true,
      rtl: true,
      matched: true,
      nouns: false,
    });
  });

  it("names only the versions that have text", () => {
    const { versions, shown } = shownIn([
      { module: "BSB", blocks: [paragraph(greek)], rtl: false },
      { module: "ASV", blocks: [], rtl: false },
    ]);
    expect(versions).toEqual(["BSB"]);
    expect(shown.greek).toBe(true);
    expect(noGrammarMessage(["ASV"])).toBe("ASV has no grammar data here");
    expect(noGrammarMessage(["ASV", "WEB"])).toBe("ASV and WEB have no grammar data here");
    expect(noGrammarMessage([])).toBeUndefined();
  });
});
