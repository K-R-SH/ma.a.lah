import { seenOn } from "@/components/ds/colour";
import { lineOf, marksOf } from "@/components/reader/grammar";
import { DEFAULT_STYLE, READY_MADE, sameStyle, withMark } from "@/components/reader/grammarSets";
import type { Grammar, GrammarStyle, GreekMood, GreekTense } from "@/ipc/types";

const set = (name: string): GrammarStyle => {
  const found = READY_MADE.find((s) => s.name === name);
  if (!found) throw new Error(`no set ${name}`);
  return found.style;
};

const verb = (tense: GreekTense, mood: GreekMood, style: GrammarStyle) =>
  lineOf({ type: "greek_verb", tense, mood }, style);

describe("ready-made sets", () => {
  it("draws STEP's values", () => {
    expect(verb("imperfect", "indicative", set("Tense"))?.shape).toBe("back_arrow");
    expect(verb("future", "indicative", set("Tense"))?.shape).toBe("short_arrow");
    expect(verb("aorist", "infinitive", set("STEP 2019 colours"))).toEqual({
      shape: "dots",
      colour: "#fff700",
    });
    expect(verb("present", "participle", set("Main and supporting verbs"))).toEqual({
      shape: "solid",
      colour: "#ed12ed",
    });
    expect(verb("present", "indicative", set("Commands only"))).toBeNull();
    expect(verb("present", "imperative", set("Commands only"))).toEqual({
      shape: "solid",
      colour: "red",
    });
  });

  it("colours only nouns in the gender and number set", () => {
    const style = set("Gender and number");
    expect(verb("aorist", "imperative", style)).toBeNull();
    expect(marksOf({ type: "noun", gender: "feminine", number: "plural" }, style)).toEqual({
      "data-noun": "feminine",
      "data-weight": "bold",
    });
  });

  it("tells a set from a change to it, whatever the order", () => {
    for (const a of READY_MADE) {
      expect(READY_MADE.filter((b) => sameStyle(a.style, b.style))).toHaveLength(1);
    }
    const changed = withMark(DEFAULT_STYLE, "moods", "imperative", { colour: "teal" });
    expect(sameStyle(changed, DEFAULT_STYLE)).toBe(false);
    const off = withMark(DEFAULT_STYLE, "moods", "participle", { off: true });
    expect(withMark(off, "moods", "participle", { off: false })).toEqual(DEFAULT_STYLE);
  });
});

describe("swap and voice", () => {
  const grammar: Grammar = {
    type: "greek_verb",
    tense: "imperfect",
    mood: "participle",
    voice: "passive",
  };

  it("shows the mood by the line and the tense by the colour, as STEP does", () => {
    expect(lineOf(grammar, { ...DEFAULT_STYLE, swap: true })).toEqual({
      shape: "dots",
      colour: "red",
    });
  });

  it("tints passive and middle verbs only when asked", () => {
    expect(marksOf(grammar, DEFAULT_STYLE)["data-tint"]).toBeUndefined();
    const tinted = { ...DEFAULT_STYLE, passiveTint: { on: true } };
    expect(marksOf(grammar, tinted)["data-tint"]).toBe("passive");
    expect(
      marksOf({ ...grammar, voice: "middle_or_passive" }, tinted)["data-tint"],
    ).toBeUndefined();
    const both = { ...tinted, middleTint: { on: true, colour: "#112233" } };
    expect(marksOf({ ...grammar, voice: "middle_or_passive" }, both)).toMatchObject({
      "data-tint": "custom",
      style: { "--tint": "#112233" },
    });
    expect(marksOf({ ...grammar, voice: "active" }, both)["data-tint"]).toBeUndefined();
  });

  it("colours and weights a noun as chosen", () => {
    const style: GrammarStyle = {
      ...DEFAULT_STYLE,
      nouns: true,
      genders: { neuter: { colour: "#123456", off: false } },
      plural: "normal",
    };
    expect(marksOf({ type: "noun", gender: "neuter", number: "plural" }, style)).toEqual({
      "data-noun": "custom",
      "data-weight": undefined,
      style: { "--noun": "#123456" },
    });
  });
});

describe("a custom colour", () => {
  it("is said to be hard to see where it is under 3:1", () => {
    expect(seenOn("#fff700")).toBe("Hard to see on the light page. Easy to see on the dark page.");
    expect(seenOn("#000099")).toBe("Easy to see on the light page. Hard to see on the dark page.");
    expect(seenOn("#008000")).toBe("Easy to see on the light page. Easy to see on the dark page.");
  });
});
