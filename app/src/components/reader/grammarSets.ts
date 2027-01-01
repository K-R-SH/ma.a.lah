/**
 * STEP's ready-made sets of marks (`color_code_grammar.js`) and what the editor does to a style.
 * A set only says what differs from the defaults in `grammar.ts`.
 */
import { FORMS, MOODS, TENSES } from "@/components/reader/grammar";
import type {
  Gender,
  GrammarMark,
  GrammarStyle,
  GreekMood,
  GreekTense,
  HebrewForm,
  LineShape,
  StemGroup,
} from "@/ipc/types";

export const DEFAULT_STYLE: GrammarStyle = {
  tenses: {},
  moods: {},
  forms: {},
  stems: {},
  swap: false,
  passiveTint: { on: false },
  middleTint: { on: false },
  nouns: false,
  genders: {},
};

type TenseMarks = GrammarStyle["tenses"];

const shapes = (...list: [GreekTense, LineShape][]): TenseMarks =>
  Object.fromEntries(list.map(([id, shape]) => [id, { shape }]));

const everyTense = (mark: GrammarMark): TenseMarks =>
  Object.fromEntries(TENSES.map((t) => [t.id, mark]));

const colours = (of: (mood: GreekMood) => string): GrammarStyle["moods"] =>
  Object.fromEntries(MOODS.map((m) => [m.id, { colour: of(m.id) }]));

const COLOURS_2019: Record<GreekMood, string> = {
  indicative: "#31ff00",
  subjunctive: "#ffa500",
  optative: "#925011",
  imperative: "#f92d02",
  infinitive: "#fff700",
  participle: "#091bfd",
};

export interface NamedSet {
  name: string;
  style: GrammarStyle;
}

export const READY_MADE: NamedSet[] = [
  { name: "Aspect (STEP default)", style: DEFAULT_STYLE },
  {
    name: "Tense",
    style: {
      ...DEFAULT_STYLE,
      tenses: shapes(
        ["imperfect", "back_arrow"],
        ["perfect", "short_back_arrow"],
        ["future", "short_arrow"],
      ),
    },
  },
  {
    name: "STEP 2019 colours",
    style: {
      ...DEFAULT_STYLE,
      tenses: shapes(
        ["future", "arrow"],
        ["aorist", "dots"],
        ["imperfect", "back_arrow"],
        ["perfect", "short_back_arrow"],
        ["pluperfect", "short_back_arrow"],
      ),
      moods: colours((mood) => COLOURS_2019[mood]),
    },
  },
  {
    name: "Gender and number",
    style: {
      ...DEFAULT_STYLE,
      nouns: true,
      tenses: everyTense({ off: true }),
      forms: Object.fromEntries(FORMS.map((f) => [f.id, { off: true }])),
    },
  },
  {
    name: "Commands only",
    style: {
      ...DEFAULT_STYLE,
      tenses: everyTense({ shape: "solid" }),
      moods: Object.fromEntries(
        MOODS.filter((m) => m.id !== "imperative").map((m) => [m.id, { off: true }]),
      ),
    },
  },
  {
    name: "Main and supporting verbs",
    style: {
      ...DEFAULT_STYLE,
      tenses: everyTense({ shape: "solid" }),
      moods: colours((mood) =>
        mood === "indicative" || mood === "imperative" ? "#008000" : "#ed12ed",
      ),
    },
  },
];

/** A style written one way, whatever order it was made in, to tell whether two are the same. */
function written(style: GrammarStyle): string {
  const group = (marks: Partial<Record<string, GrammarMark>>) =>
    Object.keys(marks)
      .sort()
      .map((id) => [id, marks[id]?.shape ?? "", marks[id]?.colour ?? "", !!marks[id]?.off])
      .filter(([, shape, colour, off]) => shape || colour || off);
  return JSON.stringify([
    group(style.tenses),
    group(style.moods),
    group(style.forms),
    group(style.stems),
    style.swap,
    [style.passiveTint, style.middleTint].map((t) => [t.on, t.colour ?? ""]),
    style.nouns,
    Object.keys(style.genders)
      .sort()
      .map((g) => [g, style.genders[g as Gender]?.colour ?? ""]),
    style.plural ?? "bold",
    style.singular ?? "normal",
  ]);
}

export const sameStyle = (a: GrammarStyle, b: GrammarStyle) => written(a) === written(b);

export type Group = "tenses" | "moods" | "forms" | "stems";
export type PartId = GreekTense | GreekMood | HebrewForm | StemGroup;

/** The style with one part's mark changed. What is left at its default is not kept. */
export function withMark(
  style: GrammarStyle,
  group: Group,
  id: PartId,
  change: GrammarMark,
): GrammarStyle {
  const marks: Partial<Record<string, GrammarMark>> = { ...style[group] };
  const mark = { ...marks[id], ...change };
  if (!mark.off) delete mark.off;
  if (Object.keys(mark).length > 0) marks[id] = mark;
  else delete marks[id];
  return { ...style, [group]: marks };
}
