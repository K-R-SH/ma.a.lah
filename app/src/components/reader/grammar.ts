/**
 * How the grammar of a word is drawn: the shape and colour of the line below it. The core says what
 * the word is (`Grammar`); the chosen `GrammarStyle` says how that looks, and what it does not set
 * is STEP's default (`cf.createC4` in `color_code_grammar.js`).
 */
import type { CSSProperties } from "react";
import type {
  Block,
  Grammar,
  GrammarMark,
  GrammarStyle,
  GreekMood,
  GreekTense,
  HebrewForm,
  Inline,
  LineShape,
  StemGroup,
} from "@/ipc/types";

/** A tense, mood, form or stem with its name in plain words and its default mark. */
interface Part<K, V> {
  id: K;
  name: string;
  value: V;
}

const part = <K, V>(id: K, name: string, value: V): Part<K, V> => ({ id, name, value });

export const TENSES: Part<GreekTense, LineShape>[] = [
  part<GreekTense, LineShape>("present", "Present", "dashes"),
  part<GreekTense, LineShape>("imperfect", "Was doing", "arrow"),
  part<GreekTense, LineShape>("aorist", "Did", "solid"),
  part<GreekTense, LineShape>("perfect", "Has done", "double"),
  part<GreekTense, LineShape>("pluperfect", "Had done", "double"),
  part<GreekTense, LineShape>("future", "Will do", "dots"),
];

export const MOODS: Part<GreekMood, string>[] = [
  part<GreekMood, string>("indicative", "Statement", "ink"),
  part<GreekMood, string>("imperative", "Command", "red"),
  part<GreekMood, string>("subjunctive", "May", "orange"),
  part<GreekMood, string>("optative", "Might", "orange"),
  part<GreekMood, string>("infinitive", "To do", "blue"),
  part<GreekMood, string>("participle", "Participle", "magenta"),
];

export const FORMS: Part<HebrewForm, LineShape>[] = [
  part<HebrewForm, LineShape>("past", "Did", "short_back_arrow"),
  part<HebrewForm, LineShape>("future", "Will do", "arrow"),
  part<HebrewForm, LineShape>("wish", "Wish", "dash_dot_dot"),
  part<HebrewForm, LineShape>("imperative", "Command", "dash_dot"),
  part<HebrewForm, LineShape>("infinitive", "To do", "solid"),
  part<HebrewForm, LineShape>("participle", "Doing", "dashes"),
];

export const STEMS: Part<StemGroup, string>[] = [
  part<StemGroup, string>("simple", "Simple", "ink"),
  part<StemGroup, string>("intensive", "Intensive", "red"),
  part<StemGroup, string>("causative", "Causative", "blue"),
];

/**
 * The attributes that colour a line: the name of a swatch, which the style sheet knows, or a
 * custom value in `--gl`. An inline style on every verb of a long chapter is slow to draw.
 */
export const inked = (colour: string) =>
  colour.startsWith("#") ? { style: { "--gl": colour } as CSSProperties } : { "data-ink": colour };

type Marks<K extends string> = Partial<Record<K, GrammarMark>>;

const shapeOf = <K extends string>(
  parts: Part<K, LineShape>[],
  marks: Marks<K>,
  id: K,
): LineShape | undefined => marks[id]?.shape ?? parts.find((p) => p.id === id)?.value;

const colourOf = <K extends string>(
  parts: Part<K, string>[],
  marks: Marks<K>,
  id: K,
): string | undefined => marks[id]?.colour ?? parts.find((p) => p.id === id)?.value;

export interface Line {
  shape: LineShape;
  /** A swatch's name, or a custom value as `#rrggbb`. */
  colour: string;
}

/**
 * The line of a verb, or `null` for a word that keeps the plain line: not a verb, or a part of it
 * is switched off.
 */
export function lineOf(grammar: Grammar, style: GrammarStyle): Line | null {
  if (grammar.type === "greek_verb") {
    const { tense, mood } = grammar;
    if ((tense && style.tenses[tense]?.off) || (mood && style.moods[mood]?.off)) return null;
    // A code without a tense or a mood shows the one it has.
    const shape = (tense && shapeOf(TENSES, style.tenses, tense)) || "solid";
    const colour = (mood && colourOf(MOODS, style.moods, mood)) || "ink";
    return { shape, colour };
  }
  if (grammar.type === "hebrew_verb") {
    const { form, stem } = grammar;
    if (style.forms[form]?.off || style.stems[stem]?.off) return null;
    return {
      shape: shapeOf(FORMS, style.forms, form) ?? "solid",
      colour: colourOf(STEMS, style.stems, stem) ?? "ink",
    };
  }
  return null;
}

const MIRRORED: Partial<Record<LineShape, LineShape>> = {
  arrow: "back_arrow",
  back_arrow: "arrow",
  short_arrow: "short_back_arrow",
  short_back_arrow: "short_arrow",
};

/** In text that reads right to left, forward is leftward: the arrows turn round. */
export const pointing = (shape: LineShape, rtl: boolean): LineShape =>
  (rtl && MIRRORED[shape]) || shape;

/** Which kinds of verb are on show, and whether any of their codes were matched. */
export interface Shown {
  greek: boolean;
  hebrew: boolean;
  /** Hebrew text that reads right to left, so its arrows point the other way. */
  rtl: boolean;
  matched: boolean;
}

export const NONE_SHOWN: Shown = { greek: false, hebrew: false, rtl: false, matched: false };

export const hasGrammar = (shown: Shown) => shown.greek || shown.hebrew;

/** Add the verbs of these blocks to what is shown. Words inside notes are not drawn with lines. */
export function addShown(shown: Shown, blocks: Block[], rtl: boolean): Shown {
  const out = { ...shown };
  const walk = (node: Inline) => {
    if (node.type === "word") {
      const type = node.grammar?.type;
      if (type === "greek_verb") out.greek = true;
      else if (type === "hebrew_verb") {
        out.hebrew = true;
        out.rtl ||= rtl;
      }
      if (type && type !== "noun" && node.matched?.length) out.matched = true;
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
export function shownIn(runs: readonly { module: string; blocks: Block[]; rtl: boolean }[]): {
  shown: Shown;
  versions: string[];
} {
  const full = runs.filter((run) => run.blocks.length > 0);
  return {
    shown: full.reduce((shown, run) => addShown(shown, run.blocks, run.rtl), NONE_SHOWN),
    versions: full.map((run) => run.module),
  };
}

/** What to say when Grammar is asked for where these versions have no verb codes. */
export function noGrammarMessage(versions: readonly string[]): string | undefined {
  if (versions.length === 0) return undefined;
  const names = new Intl.ListFormat("en").format(versions);
  return `${names} ${versions.length > 1 ? "have" : "has"} no grammar data here`;
}
