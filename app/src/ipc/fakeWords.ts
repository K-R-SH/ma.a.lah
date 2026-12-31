/** A few words of STEP's list, enough for the Word search's screens. */
import type { WordDetail, WordGroupKind, WordLanguage, WordRow, WordSuggestions } from "./types";

interface FakeWord {
  kind: WordGroupKind;
  wordType: string;
  /** What it is found by, besides its number: meanings and transliterations. */
  found: string[];
  /** `[number, original, transliteration, gloss, reason]`, the word itself first. */
  forms: [string, string, string, string, string][];
  related?: string[];
}

const WORDS: FakeWord[] = [
  {
    kind: "greek",
    wordType: "word",
    found: ["again", "above", "anothen", "ἄνωθεν", "ανωθεν"],
    forms: [["G509", "ἄνωθεν", "anōthen", "from above", ""]],
    related: ["G1080"],
  },
  {
    kind: "greek",
    wordType: "verb",
    found: ["born", "beget", "gennao", "γεννάω", "γενναω"],
    forms: [
      ["G1080", "γεννάω", "gennaō", "to beget", ""],
      ["G509", "ἄνωθεν", "anōthen", "from above", "meaning"],
    ],
  },
  {
    kind: "greek",
    wordType: "word",
    found: ["god", "theos", "θεός", "θεοσ"],
    forms: [["G2316", "θεός", "theos", "God", ""]],
  },
  {
    kind: "hebrew",
    wordType: "word",
    found: ["light", "or", "אור", "אוֹר"],
    forms: [["H216", "אוֹר", "or", "light", ""]],
  },
  {
    kind: "names",
    wordType: "place",
    found: ["tob", "tov", "טוב"],
    forms: [["H2897", "טוֹב", "tov", "Tob", ""]],
  },
];

const ORDER: WordGroupKind[] = ["hebrew", "greek", "names"];

type Count = (numbers: string[]) => number | undefined;

function row(word: FakeWord, count: Count, exact: boolean): WordRow {
  const verses = count(word.forms.map(([number]) => number));
  return {
    wordType: word.wordType,
    senses: [],
    shared: false,
    exact,
    ...(verses === undefined ? {} : { verses }),
    forms: word.forms.map(([number, original, transliteration, gloss, reason]) => ({
      number,
      original,
      transliteration,
      gloss,
      reason,
    })),
  };
}

export function suggestions(
  text: string,
  language: WordLanguage,
  limit: number,
  count: Count,
): WordSuggestions {
  const typed = text.trim().toLowerCase();
  if (language === "english" && typed.length < 2) return { groups: [], more: false };
  const inLanguage = (w: FakeWord) =>
    language === "english" || (w.forms[0]?.[0].startsWith("G") ?? false) === (language === "greek");
  const names = (w: FakeWord) => [...w.found, ...w.forms.map(([n]) => n.toLowerCase())];
  const matching = WORDS.filter((w) => inLanguage(w) && names(w).some((n) => n.startsWith(typed)));
  const groups = ORDER.flatMap((kind) => {
    const rows = matching.filter((w) => w.kind === kind);
    return rows.length === 0
      ? []
      : [{ kind, rows: rows.slice(0, limit).map((w) => row(w, count, names(w).includes(typed))) }];
  });
  return { groups, more: ORDER.some((k) => matching.filter((w) => w.kind === k).length > limit) };
}

export function detail(number: string, gloss: string | null, count: Count): WordDetail | null {
  const held = WORDS.filter((w) => w.forms[0]?.[0] === number);
  const found = held.find((w) => w.forms[0]?.[3] === gloss) ?? held[0];
  if (!found) return null;
  const word = row(found, count, false);
  return {
    word: {
      ...word,
      forms: word.forms.map((f) => {
        const verses = count([f.number]);
        return verses === undefined ? f : { ...f, verses };
      }),
    },
    related: (found.related ?? []).flatMap((n) => {
      const other = WORDS.find((w) => w.forms[0]?.[0] === n)?.forms[0];
      return other ? [{ number: n, gloss: other[3] }] : [];
    }),
  };
}
