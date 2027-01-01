import { ChangeMarks } from "@/components/reader/ChangeMarks";
import {
  FORMS,
  inked,
  MOODS,
  marksOf,
  type Part,
  type Shown,
  STEMS,
  TENSES,
  type WordMarks,
} from "@/components/reader/grammar";
import type { GrammarMark, GrammarStyle, LineShape } from "@/ipc/types";

interface Entry {
  name: string;
  shape: LineShape;
  colour: string;
  /** A voice's tint, or a noun's gender or number, in place of a line. */
  extra?: WordMarks;
}

/**
 * The entries of one row of the key. A part that is switched off is left out, and so is one that
 * is drawn like the one before it (pluperfect like perfect, optative like subjunctive).
 */
function entries<K extends string, V, O>(
  parts: Part<K, V, O>[],
  marks: Partial<Record<K, GrammarMark>>,
  draw: (id: K, value: V, swapped: O) => Omit<Entry, "name">,
): Entry[] {
  const out: Entry[] = [];
  for (const { id, name, value, swapped } of parts) {
    if (marks[id]?.off) continue;
    const entry = { name, ...draw(id, value, swapped) };
    const last = out.at(-1);
    const twin = (id === "pluperfect" || id === "optative") && last;
    if (twin && last.shape === entry.shape && last.colour === entry.colour) continue;
    out.push(entry);
  }
  return out;
}

function Row({ title, items }: { title: string; items: Entry[] }) {
  if (items.length === 0) return null;
  return (
    <div className="flex items-baseline gap-x-3 sm:gap-x-4">
      <span className="w-11 shrink-0 sm:w-14 font-semibold text-muted">{title}</span>
      <ul
        aria-label={title}
        className="m-0 flex min-w-0 list-none flex-wrap gap-x-3 gap-y-1 sm:gap-x-4 p-0"
      >
        {items.map((item) => (
          <li key={item.name}>
            <span
              className="ml-gram"
              {...(item.extra ?? { "data-line": item.shape, ...inked(item.colour) })}
            >
              {item.name}
            </span>
          </li>
        ))}
      </ul>
    </div>
  );
}

const INK = "ink";

const plain = (name: string, extra: WordMarks): Entry => ({
  name,
  shape: "solid",
  colour: INK,
  extra,
});

/** The voices that are tinted, each behind its name, without a line. */
function voiceRows(style: GrammarStyle) {
  return (["passive", "middle"] as const).flatMap((voice) => {
    const marks = marksOf({ type: "greek_verb", voice }, style);
    const tint = marks["data-tint"];
    const name = voice === "passive" ? "Passive" : "Middle";
    return tint
      ? [plain(name, { "data-tint": tint, ...(marks.style ? { style: marks.style } : {}) })]
      : [];
  });
}

const NOUNS = [
  ["Masculine", "masculine", "singular"],
  ["Feminine", "feminine", "singular"],
  ["Neuter", "neuter", "singular"],
  ["Plural", undefined, "plural"],
] as const;

/** Each gender and the plural, drawn as the style draws such a noun. */
const nounRows = (style: GrammarStyle) =>
  NOUNS.map(([name, gender, number]) =>
    plain(name, marksOf({ type: "noun", ...(gender ? { gender } : {}), number }, style)),
  );

/** The Greek rows: the line and the colour, which tense and mood can swap. */
function greekRows(shown: Shown, style: GrammarStyle) {
  if (!shown.greek) return null;
  const line = style.swap
    ? entries(MOODS, style.moods, (id, _, swapped) => ({
        shape: style.moods[id]?.shape ?? swapped,
        colour: INK,
      }))
    : entries(TENSES, style.tenses, (id, value) => ({
        shape: style.tenses[id]?.shape ?? value,
        colour: INK,
      }));
  const colour = style.swap
    ? entries(TENSES, style.tenses, (id, _, swapped) => ({
        shape: "solid",
        colour: style.tenses[id]?.colour ?? swapped,
      }))
    : entries(MOODS, style.moods, (id, value) => ({
        shape: "solid",
        colour: style.moods[id]?.colour ?? value,
      }));
  return drawn("Greek", line, colour);
}

/** A language's rows, or nothing when every line of one of them is off: then no verb has a line. */
const drawn = (name: string, line: Entry[], colour: Entry[]) =>
  line.length > 0 && colour.length > 0 ? { name, line, colour } : null;

function hebrewRows(shown: Shown, style: GrammarStyle) {
  if (!shown.hebrew) return null;
  return drawn(
    "Hebrew",
    entries(FORMS, style.forms, (id, value) => ({
      shape: style.forms[id]?.shape ?? value,
      colour: INK,
    })),
    entries(STEMS, style.stems, (id, value) => ({
      shape: "solid",
      colour: style.stems[id]?.colour ?? value,
    })),
  );
}

/** What the lines say, for the languages on show: shape in one row and colour in the other. */
export function GrammarKey({ shown, style }: { shown: Shown; style: GrammarStyle }) {
  const both = shown.greek && shown.hebrew;
  const languages = [greekRows(shown, style), hebrewRows(shown, style)];
  const verbs = shown.greek || shown.hebrew;
  return (
    // The interface is English and left to right, whatever the Bible is.
    <section
      aria-label="Grammar key"
      lang="en"
      dir="ltr"
      // Scrolls when two languages do not fit a small screen, so the keyboard must reach it.
      // biome-ignore lint/a11y/noNoninteractiveTabindex: a scrollable region needs it
      tabIndex={0}
      className="flex max-h-[30dvh] flex-col gap-2 overflow-y-auto border-b border-b-[var(--hairline)] bg-[var(--surface-sunken)] px-4 py-3 text-[13px] leading-5 sm:px-6"
    >
      {languages.map(
        (language) =>
          language && (
            <div key={language.name} className="flex flex-col gap-2">
              {both ? <h2 className="label">{language.name}</h2> : null}
              <Row title="Line" items={language.line} />
              <Row title="Colour" items={language.colour} />
            </div>
          ),
      )}
      {verbs ? <Row title="Voice" items={voiceRows(style)} /> : null}
      {style.nouns && shown.nouns ? <Row title="Nouns" items={nounRows(style)} /> : null}
      <ChangeMarks className="self-start" />
      {shown.matched ? (
        <p className="text-muted">Some grammar is matched from the Hebrew and Greek texts.</p>
      ) : null}
    </section>
  );
}
