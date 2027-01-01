import { marksOf } from "@/components/reader/grammar";
import type { Grammar, GrammarStyle } from "@/ipc/types";

/** A run of the sentence: plain text, or a tagged word with what its codes say. */
type Piece = string | [string, Grammar | null];

const noun = (
  gender: "masculine" | "feminine" | "neuter",
  number: "singular" | "plural" = "singular",
): Grammar => ({ type: "noun", gender, number });

/** Matthew 28:19, King James Version. */
const GREEK: Piece[] = [
  ["Go ye", { type: "greek_verb", tense: "aorist", mood: "participle", voice: "passive" }],
  " ",
  ["therefore", null],
  ", ",
  ["and teach", { type: "greek_verb", tense: "aorist", mood: "imperative", voice: "active" }],
  " ",
  ["all", null],
  " ",
  ["nations", noun("neuter", "plural")],
  ", ",
  ["baptizing", { type: "greek_verb", tense: "present", mood: "participle", voice: "active" }],
  " ",
  ["them", null],
  " ",
  ["in", null],
  " the ",
  ["name", noun("neuter")],
  " ",
  ["of the Father", noun("masculine")],
  ", ",
  ["and", null],
  " ",
  ["of the Son", noun("masculine")],
  ", ",
  ["and", null],
  " ",
  ["of the Holy Ghost", noun("neuter")],
  ":",
];

const hebrew = (form: string, stem: string): Grammar =>
  ({ type: "hebrew_verb", form, stem, voice: "active" }) as Grammar;

/** From Genesis 12:1-2, King James Version. */
const HEBREW: Piece[] = [
  "Now the LORD ",
  ["had said", hebrew("past", "simple")],
  " unto Abram, ",
  ["Get thee out", hebrew("imperative", "simple")],
  " of thy country: and ",
  ["I will make", hebrew("future", "simple")],
  " of thee a great nation, and ",
  ["I will bless", hebrew("future", "intensive")],
  " thee; and ",
  ["thou shalt be", hebrew("imperative", "simple")],
  " a blessing, in a land that ",
  ["I will shew", hebrew("future", "causative")],
  " thee.",
];

/** A sentence marked as the style says, so that every change shows at once. */
export function MarksPreview({ style, language }: { style: GrammarStyle; language: string }) {
  return (
    <section
      aria-label="Marks preview"
      className="ml-scripture ml-scripture--study ml-scripture--grammar rounded-[var(--radius-md)] border border-[var(--hairline)] bg-[var(--surface)] px-3 py-2"
      style={{ fontSize: 16, lineHeight: "32px" }}
    >
      {(language === "hebrew" ? HEBREW : GREEK).map((piece, i) => {
        // The sentence never changes, so its place is its name.
        const key = `${i}`;
        if (typeof piece === "string") return <span key={key}>{piece}</span>;
        const [text, grammar] = piece;
        return (
          <span key={key} className="ml-sw" {...(grammar ? marksOf(grammar, style) : {})}>
            {text}
          </span>
        );
      })}
    </section>
  );
}
