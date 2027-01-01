import {
  type FORMS,
  type MOODS,
  marksOf,
  type STEMS,
  type TENSES,
} from "@/components/reader/grammar";
import type { Grammar, GrammarStyle } from "@/ipc/types";

const greek = (
  tense: (typeof TENSES)[number]["id"],
  mood: (typeof MOODS)[number]["id"],
  voice: "active" | "middle" | "passive" = "active",
): Grammar => ({ type: "greek_verb", tense, mood, voice });

const hebrew = (
  form: (typeof FORMS)[number]["id"],
  stem: (typeof STEMS)[number]["id"],
  voice: "active" | "passive" = "active",
): Grammar => ({ type: "hebrew_verb", form, stem, voice });

const LINES: { title: string; words: [string, Grammar][] }[] = [
  {
    title: "Greek",
    words: [
      ["he says", greek("present", "indicative")],
      ["was teaching", greek("imperfect", "indicative")],
      ["Go", greek("aorist", "imperative")],
      ["it may be written", greek("perfect", "subjunctive", "passive")],
      ["to ask for yourselves", greek("future", "infinitive", "middle")],
      ["seeing", greek("aorist", "participle")],
    ],
  },
  {
    title: "Hebrew",
    words: [
      ["he made", hebrew("past", "simple")],
      ["he will bless", hebrew("future", "intensive")],
      ["let him bring", hebrew("wish", "causative")],
      ["Hear", hebrew("imperative", "simple")],
      ["to be sanctified", hebrew("infinitive", "intensive", "passive")],
      ["ruling", hebrew("participle", "causative")],
    ],
  },
  {
    title: "Nouns",
    words: [
      ["a man", { type: "noun", gender: "masculine", number: "singular" }],
      ["women", { type: "noun", gender: "feminine", number: "plural" }],
      ["a word", { type: "noun", gender: "neuter", number: "singular" }],
    ],
  },
];

/** A few words marked as the style says, so that every change shows at once. */
export function MarksPreview({ style }: { style: GrammarStyle }) {
  return (
    <section
      aria-label="Marks preview"
      // On a phone it keeps to the top third of the screen and scrolls, by keyboard too.
      // biome-ignore lint/a11y/noNoninteractiveTabindex: a scrollable region needs it
      tabIndex={0}
      className="flex flex-col gap-1 text-[16px] max-sm:max-h-[28dvh] max-sm:overflow-y-auto max-sm:text-[14px]"
    >
      {LINES.filter((line) => line.title !== "Nouns" || style.nouns).map((line) => (
        <p key={line.title} className="m-0 flex flex-wrap items-baseline gap-x-3 gap-y-1">
          <span className="label w-14 shrink-0">{line.title}</span>
          {line.words.map(([text, grammar]) => (
            <span key={text} className="ml-gram" {...marksOf(grammar, style, false)}>
              {text}
            </span>
          ))}
        </p>
      ))}
    </section>
  );
}
