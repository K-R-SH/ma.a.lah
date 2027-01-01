/**
 * How the grammar of a word is drawn: the shape and colour of the line below it. The core says what
 * the word is (`Grammar`); the chosen `GrammarStyle` says how that looks, and what it does not set
 * is STEP's default (`cf.createC4` in `color_code_grammar.js`).
 */
import type { CSSProperties } from "react";
import type {
  Block,
  Gender,
  Grammar,
  GrammarMark,
  GrammarStyle,
  GrammaticalNumber,
  GreekMood,
  GreekTense,
  HebrewForm,
  Inline,
  LineShape,
  StemGroup,
  Weight,
} from "@/ipc/types";

/** A tense, mood, form or stem with its name in plain words and its default mark. */
export interface Part<K, V, O = never> {
  id: K;
  name: string;
  value: V;
  /** Its default when tense and mood have swapped places (Greek only). */
  swapped: O;
}

const part = <K, V, O = never>(id: K, name: string, value: V, swapped?: O): Part<K, V, O> => ({
  id,
  name,
  value,
  swapped: swapped as O,
});

// A swapped default is STEP's, which goes by position: the nth tense takes the nth mood's colour.
export const TENSES: Part<GreekTense, LineShape, string>[] = [
  part<GreekTense, LineShape, string>("present", "Present", "dashes", "ink"),
  part<GreekTense, LineShape, string>("imperfect", "Was doing", "arrow", "red"),
  part<GreekTense, LineShape, string>("aorist", "Did", "solid", "orange"),
  part<GreekTense, LineShape, string>("perfect", "Has done", "double", "orange"),
  part<GreekTense, LineShape, string>("pluperfect", "Had done", "double", "blue"),
  part<GreekTense, LineShape, string>("future", "Will do", "dots", "magenta"),
];

export const MOODS: Part<GreekMood, string, LineShape>[] = [
  part<GreekMood, string, LineShape>("indicative", "Statement", "ink", "dashes"),
  part<GreekMood, string, LineShape>("imperative", "Command", "red", "arrow"),
  part<GreekMood, string, LineShape>("subjunctive", "May", "orange", "solid"),
  part<GreekMood, string, LineShape>("optative", "Might", "orange", "double"),
  part<GreekMood, string, LineShape>("infinitive", "To do", "blue", "double"),
  part<GreekMood, string, LineShape>("participle", "Participle", "magenta", "dots"),
];

export const FORMS: Part<HebrewForm, LineShape>[] = [
  part<HebrewForm, LineShape>("past", "Perfect", "back_arrow"),
  part<HebrewForm, LineShape>("future", "Imperfect", "arrow"),
  part<HebrewForm, LineShape>("imperative", "Command", "dash_dot"),
  part<HebrewForm, LineShape>("wish", "Wish", "dash_dot_dot"),
  part<HebrewForm, LineShape>("participle", "Participle", "dashes"),
  part<HebrewForm, LineShape>("infinitive", "Infinitive", "solid"),
];

export const STEMS: Part<StemGroup, string>[] = [
  part<StemGroup, string>("simple", "Simple", "ink"),
  part<StemGroup, string>("intensive", "Intensive", "red"),
  part<StemGroup, string>("causative", "Causing", "blue"),
];

export const SHAPES: { value: LineShape; label: string }[] = [
  { value: "solid", label: "Solid" },
  { value: "dashes", label: "Dashes" },
  { value: "dots", label: "Dots" },
  { value: "double", label: "Double" },
  { value: "dash_dot", label: "Dash dot" },
  { value: "dash_dot_dot", label: "Dash dot dot" },
  { value: "arrow", label: "Arrow" },
  { value: "back_arrow", label: "Back arrow" },
  { value: "short_arrow", label: "Short arrow" },
  { value: "short_back_arrow", label: "Short back arrow" },
];

/**
 * The attributes that colour a line: the name of a swatch, which the style sheet knows, or a
 * custom value in `--gl`. An inline style on every verb of a long chapter is slow to draw.
 */
export const inked = (colour: string): { style?: CSSProperties; "data-ink"?: string } =>
  colour.startsWith("#") ? { style: { "--gl": colour } as CSSProperties } : { "data-ink": colour };

type Marks<K extends string> = Partial<Record<K, GrammarMark>>;

/** The shape a part draws with: the chosen one, or the default. */
export const shapeOf = <K extends string>(marks: Marks<K>, id: K, fallback: LineShape): LineShape =>
  marks[id]?.shape ?? fallback;

/** The colour a part draws with. */
export const colourOf = <K extends string>(marks: Marks<K>, id: K, fallback: string): string =>
  marks[id]?.colour ?? fallback;

const find = <T extends { id: string }>(parts: T[], id: string | undefined) =>
  parts.find((p) => p.id === id);

export interface Line {
  shape: LineShape;
  /** A swatch's name, or a custom value as `#rrggbb`. */
  colour: string;
}

type Noun = Extract<Grammar, { type: "noun" }>;

export const DEFAULT_GENDER: Record<Gender, string> = {
  masculine: "masculine",
  feminine: "feminine",
  neuter: "ink",
};

export const DEFAULT_WEIGHT: Record<GrammaticalNumber, Weight> = {
  plural: "bold",
  singular: "normal",
};

type Greek = Extract<Grammar, { type: "greek_verb" }>;

function greekLine({ tense, mood }: Greek, style: GrammarStyle): Line | null {
  if ((tense && style.tenses[tense]?.off) || (mood && style.moods[mood]?.off)) return null;
  const t = find(TENSES, tense);
  const m = find(MOODS, mood);
  // A code without a tense or a mood shows the one it has.
  if (style.swap) {
    return {
      shape: m ? shapeOf(style.moods, m.id, m.swapped) : "solid",
      colour: t ? colourOf(style.tenses, t.id, t.swapped) : "ink",
    };
  }
  return {
    shape: t ? shapeOf(style.tenses, t.id, t.value) : "solid",
    colour: m ? colourOf(style.moods, m.id, m.value) : "ink",
  };
}

/**
 * The line of a verb, or `null` for a word that keeps the plain line: not a verb, or a part of it
 * is switched off.
 */
export function lineOf(grammar: Grammar, style: GrammarStyle): Line | null {
  if (grammar.type === "greek_verb") return greekLine(grammar, style);
  if (grammar.type === "hebrew_verb") {
    const { form, stem } = grammar;
    if (style.forms[form]?.off || style.stems[stem]?.off) return null;
    return {
      shape: shapeOf(style.forms, form, find(FORMS, form)?.value ?? "solid"),
      colour: colourOf(style.stems, stem, find(STEMS, stem)?.value ?? "ink"),
    };
  }
  return null;
}

/** The tint behind a verb, if the style has one for its voice. */
function tintOf(grammar: Grammar, style: GrammarStyle) {
  if (grammar.type === "noun" || !grammar.voice || grammar.voice === "active") return undefined;
  const voice = grammar.voice === "passive" ? "passive" : "middle";
  const tint = voice === "passive" ? style.passiveTint : style.middleTint;
  return tint.on ? { voice, colour: tint.colour ?? voice } : undefined;
}

export interface WordMarks {
  "data-line"?: string;
  "data-ink"?: string;
  style?: CSSProperties;
  "data-tint"?: string;
  "data-noun"?: string;
  "data-weight"?: string | undefined;
}

/** A noun's colour by gender and weight by number. */
function nounMarks({ gender, number }: Noun, style: GrammarStyle): WordMarks {
  if (!style.nouns) return {};
  const colour = gender ? (style.genders[gender]?.colour ?? DEFAULT_GENDER[gender]) : undefined;
  const weight = number ? (style[number] ?? DEFAULT_WEIGHT[number]) : undefined;
  return {
    ...(colour?.startsWith("#")
      ? { "data-noun": "custom", style: { "--noun": colour } as CSSProperties }
      : colour
        ? { "data-noun": colour }
        : {}),
    "data-weight": weight === "bold" ? "bold" : undefined,
  };
}

/** Everything that marks a word's grammar: its line, its voice's tint, a noun's colour. */
export function marksOf(grammar: Grammar, style: GrammarStyle): WordMarks {
  if (grammar.type === "noun") return nounMarks(grammar, style);
  const line = lineOf(grammar, style);
  const ink = line ? inked(line.colour) : {};
  const tint = tintOf(grammar, style);
  const custom = tint?.colour.startsWith("#");
  const css = { ...ink.style, ...(custom ? { "--tint": tint?.colour } : {}) } as CSSProperties;
  return {
    ...(line ? { "data-line": line.shape } : {}),
    ...(ink["data-ink"] ? { "data-ink": ink["data-ink"] } : {}),
    ...(tint ? { "data-tint": custom ? "custom" : tint.colour } : {}),
    ...(Object.keys(css).length > 0 ? { style: css } : {}),
  };
}

/** Which kinds of verb are on show, and whether any of their codes were matched. */
export interface Shown {
  greek: boolean;
  hebrew: boolean;
  matched: boolean;
  /** Nouns with a gender, which are coloured when the style says so. */
  nouns: boolean;
}

export const NONE_SHOWN: Shown = { greek: false, hebrew: false, matched: false, nouns: false };

/** Whether the style has something to mark in what is on show. */
export const hasGrammar = (shown: Shown, style?: GrammarStyle) =>
  shown.greek || shown.hebrew || (!!style?.nouns && shown.nouns);

/** Add the verbs of these blocks to what is shown. Words inside notes are not drawn with lines. */
export function addShown(shown: Shown, blocks: Block[]): Shown {
  const out = { ...shown };
  const walk = (node: Inline) => {
    if (node.type === "word") {
      const type = node.grammar?.type;
      if (type === "greek_verb") out.greek = true;
      else if (type === "hebrew_verb") {
        out.hebrew = true;
      }
      if (node.grammar?.type === "noun") out.nouns ||= !!node.grammar.gender;
      else if (type && node.matched?.length) out.matched = true;
    }
    if (node.type !== "note" && "children" in node) node.children.forEach(walk);
  };
  for (const block of blocks) {
    if (block.type === "lines") for (const line of block.lines) line.children.forEach(walk);
    else block.children.forEach(walk);
  }
  return out;
}

/** The verbs of these runs of text, each read its own way, and which versions have text. */
export function shownIn(runs: readonly { module: string; blocks: Block[] }[]): {
  shown: Shown;
  versions: string[];
} {
  const full = runs.filter((run) => run.blocks.length > 0);
  return {
    shown: full.reduce((shown, run) => addShown(shown, run.blocks), NONE_SHOWN),
    versions: full.map((run) => run.module),
  };
}

/** What to say when Grammar is asked for where these versions have no verb codes. */
export function noGrammarMessage(versions: readonly string[]): string | undefined {
  if (versions.length === 0) return undefined;
  const names = new Intl.ListFormat("en").format(versions);
  return `${names} ${versions.length > 1 ? "have" : "has"} no grammar data here`;
}
