import type { Scope, SearchMode, SortOrder, WordLanguage } from "@/ipc/types";

/** The kind of search on the screen: a search of the verses, of subjects, or of a chosen word. */
export type Mode = SearchMode | "subject" | "word";

/** The languages of a word search, as the address names them. */
const LANGS: Record<string, WordLanguage> = { en: "english", he: "hebrew", el: "greek" };

export function parseLanguage(value: string | null): WordLanguage {
  return LANGS[value ?? ""] ?? "english";
}

export function languageCode(language: WordLanguage): string {
  return Object.keys(LANGS).find((code) => LANGS[code] === language) ?? "en";
}

/** What the address of the Search screen says: `#/search?q=born+again&mode=phrase&in=KJV`. */
export interface SearchAddress {
  q?: string;
  mode?: Mode;
  /** The Bibles searched, with commas between: `KJV,WEB`. */
  in?: string;
  /** `ot`, `nt`, or a range such as `Mt 5-7`; left out for the whole Bible. */
  scope?: string;
  /** Left out for Bible order. */
  sort?: "relevance" | undefined;
  /** A word search's language: `en`, `he` or `el`. */
  lang?: string | undefined;
  /** The number of the word chosen; `q` holds the forms ticked. */
  of?: string | undefined;
  /** Which of the names that share the number. */
  as?: string | undefined;
}

/**
 * The groups of books the scope menu offers. `range` names one in the address; what is searched is
 * its books one by one, because a Hebrew or Russian Bible has them in another order.
 */
export const BOOK_GROUPS = [
  { range: "Gen-Deut", label: "Pentateuch", within: "the Pentateuch" },
  { range: "Josh-Esth", label: "History", within: "the books of history" },
  { range: "Job-Song", label: "Wisdom and poetry", within: "the books of wisdom and poetry" },
  { range: "Isa-Mal", label: "Prophets", within: "the Prophets" },
  { range: "Matt-Acts", label: "Gospels and Acts", within: "the Gospels and Acts" },
  { range: "Rom-Phlm", label: "Paul’s letters", within: "Paul’s letters" },
  { range: "Heb-Rev", label: "Other letters and Revelation", within: "Hebrews to Revelation" },
];

/** The books every group is a stretch of, in order. */
const CANON = (
  "Gen Exod Lev Num Deut Josh Judg Ruth 1Sam 2Sam 1Kgs 2Kgs 1Chr 2Chr Ezra Neh Esth Job Ps " +
  "Prov Eccl Song Isa Jer Lam Ezek Dan Hos Joel Amos Obad Jonah Mic Nah Hab Zeph Hag Zech Mal " +
  "Matt Mark Luke John Acts Rom 1Cor 2Cor Gal Eph Phil Col 1Thess 2Thess 1Tim 2Tim Titus Phlm " +
  "Heb Jas 1Pet 2Pet 1John 2John 3John Jude Rev"
).split(" ");

/** True when the book is in the group that `range` names, such as `Gen-Deut`. */
export function inGroup(range: string, book: string): boolean {
  const [from = "", to = ""] = range.split("-");
  const at = CANON.indexOf(book);
  return at >= 0 && at >= CANON.indexOf(from) && at <= CANON.indexOf(to);
}

export function parseSort(value: string | null): SortOrder {
  return value === "relevance" ? "relevance" : "bible";
}

export function searchPath(address: SearchAddress): string {
  const params = new URLSearchParams();
  for (const [key, value] of Object.entries(address)) if (value) params.set(key, value);
  const query = params.toString();
  return query ? `/search?${query}` : "/search";
}

export function parseMode(value: string | null): Mode {
  const known = ["phrase", "strongs", "subject", "word"] as const;
  return known.find((mode) => mode === value) ?? "words";
}

export function parseScope(value: string | null): Scope {
  if (!value) return { kind: "all" };
  if (value === "ot") return { kind: "old_testament" };
  if (value === "nt") return { kind: "new_testament" };
  const group = BOOK_GROUPS.some((g) => g.range === value);
  return { kind: "range", text: group ? CANON.filter((b) => inGroup(value, b)).join(";") : value };
}

/** The Strong's numbers in what was typed, as `G509`. Anything else is left out. */
export function typedNumbers(text: string): string[] {
  return text.split(/\s+/).flatMap((item) => {
    const m = /^(?:strong:)?([gh])0*([1-9]\d*)([a-z]?)$/i.exec(item);
    return m ? [`${m[1]?.toUpperCase()}${m[2]}${m[3]?.toLowerCase()}`] : [];
  });
}

/** The address of the verses related to one: `#/search?related=John.3.16&in=KJV`. */
export function relatedPath(
  module: string,
  { book, chapter, verse }: { book: string; chapter: number; verse: number },
  by?: "vocabulary",
): string {
  const params = new URLSearchParams({ related: `${book}.${chapter}.${verse}`, in: module });
  if (by) params.set("by", by);
  return `/search?${params}`;
}
