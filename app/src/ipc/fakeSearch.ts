/**
 * Search for the browser preview and the tests: a few invented verses, searched the plain way.
 * The real thing is step-core's index; this only has to behave like it at the screen.
 */

import { type Api, IpcError, type RelatedBy } from "./api";
import { FAKE_ENTRIES, FAKE_HEADINGS, fakeTopics, holds } from "./fakeSubjects";
import { detail, suggestions } from "./fakeWords";
import type {
  BuildingBible,
  IndexEvent,
  Marked,
  Place,
  Scope,
  SearchQuery,
  SearchResults,
  SkippedBible,
  StrongsMatch,
  SubjectResults,
  VerseWords,
  WordLanguage,
  WordSuggestions,
} from "./types";

interface FakeWord {
  text: string;
  strongs?: string;
}

interface FakeVerse {
  place: Place;
  words: FakeWord[];
}

/** `born|G1080 again|G509,` as words, each with its number. */
const verse = (book: string, chapter: number, n: number, line: string): FakeVerse => ({
  place: { book, chapter, verse: n },
  words: line.split(" ").map((w) => {
    const [text = "", tail = ""] = w.split("|");
    const [, strongs, after = ""] = /^([GH]\d+[A-Z]?)?(.*)$/.exec(tail) ?? [];
    return strongs ? { text: text + after, strongs } : { text: text + after };
  }),
});

const OT = ["Gen", "Ps"];

export const FAKE_VERSES: FakeVerse[] = [
  verse("Gen", 1, 1, "In the beginning God|H430 made the heavens and the earth."),
  // Enough verses with one word to need more than one page.
  ...Array.from({ length: 150 }, (_, i) =>
    verse("Ps", 119, i + 1, `An invented line about light|H216, number ${i + 1}.`),
  ),
  verse("John", 1, 13, "Born|G1080, not of blood, but of God|G2316."),
  verse(
    "John",
    3,
    3,
    "Except a man be born|G1080 again|G509, he cannot see the kingdom|G932 of God|G2316.",
  ),
  verse("John", 3, 7, "Marvel not that I said, Ye must be born|G1080 again|G509."),
  // One number with two of STEP's letters: Jesus, and Joshua.
  verse("John", 11, 35, "Jesus|G2424G wept."),
  verse("John", 12, 1, "An invented line about Joshua|G2424I."),
  verse("Rom", 1, 1, "An invented servant, called and set apart."),
];

const HEADWORDS: Record<string, { headword: string; transliteration: string }> = {
  G509: { headword: "ἄνωθεν", transliteration: "anōthen" },
  G1080: { headword: "γεννάω", transliteration: "gennaō" },
  G2316: { headword: "θεός", transliteration: "theos" },
};

const fold = (w: string) => w.toLowerCase().replace(/[^\p{L}\p{N}]/gu, "");
const wordsOf = (text: string) => text.split(/\s+/).map(fold).filter(Boolean);
const number = (s: string) => s.replace(/^([GH])0*/, "$1");

/** As the core: a number with a letter is that letter alone, one without is every letter. */
const carries = (tag: string | undefined, sought: string) =>
  tag !== undefined && (tag === sought || tag.replace(/[A-Z]$/, "") === sought);

/** Which words of a verse the query marks; empty when the verse does not match. */
function marks(v: FakeVerse, query: SearchQuery): number[] {
  const folded = v.words.map((w) => fold(w.text));
  if (query.mode === "strongs") {
    const sought = query.text.trim().toUpperCase().split(/\s+/).map(number);
    const held = (s: string) => v.words.some((w) => carries(w.strongs, s));
    if (!(query.match === "any" ? sought.some(held) : sought.every(held))) return [];
    return v.words.flatMap((w, i) => (sought.some((s) => carries(w.strongs, s)) ? [i] : []));
  }
  if (query.mode === "words") {
    const clauses = readSyntax(query.text);
    // A rough stemmer, for single plain words.
    const root = (w: string) => w.replace(/(eth|ing|ed|es|s|d|e)$/u, "");
    const at = (item: FakeItem) =>
      folded.flatMap((w, i) => {
        const [only = "", ...more] = item;
        const form = query.forms && more.length === 0 && !only.includes("*");
        return (form ? root(w) === root(only) : starts(folded, item, i)) ? [i] : [];
      });
    const met = clauses.every((c) => c.any.some((item) => at(item).length > 0) !== c.excluded);
    if (!met) return [];
    const marked = clauses
      .filter((c) => !c.excluded)
      .flatMap((c) => c.any)
      .flatMap((item) => at(item).flatMap((i) => item.map((_, j) => i + j)));
    return [...new Set(marked)].sort((a, b) => a - b);
  }
  const sought = wordsOf(query.text);
  const at = folded.findIndex((_, i) => sought.every((s, j) => folded[i + j] === s));
  return at < 0 ? [] : sought.map((_, j) => at + j);
}

/** The words of one thing to find, side by side. A `*` stands for any letters. */
type FakeItem = string[];

const starts = (words: string[], item: FakeItem, at: number) =>
  item.every((sought, j) => {
    const word = words[at + j] ?? "";
    return new RegExp(`^${sought.replaceAll("*", ".*")}$`, "u").test(word);
  });

const bad = (why: string) => new IpcError("bad_query", why);
const lonely = () =>
  bad("OR needs a word on each side. Write it between two words, as in faith OR hope.");

/** The words of one typed run or quoted stretch. */
function itemOf(quoted: string | undefined, bare: string): FakeItem {
  if (quoted?.includes("*"))
    throw bad("* does not work inside quotes. Take away the quotes, or the *.");
  const item = (quoted ?? bare)
    .split(/\s+/)
    .map((w) => w.toLowerCase().replace(/[^\p{L}\p{N}*]/gu, ""))
    .filter(Boolean);
  if (item.some((w) => w.includes("*") && w.replaceAll("*", "").length < 2))
    throw bad("* needs two letters beside it. It also does not work inside quotes.");
  return item;
}

interface FakeClause {
  excluded: boolean;
  any: FakeItem[];
}

function add(clauses: FakeClause[], either: boolean, excluded: boolean, item: FakeItem): void {
  if (either && excluded)
    throw bad("OR cannot join a word that is left out. Give each its own -, without OR.");
  if (either) clauses.at(-1)?.any.push(item);
  else clauses.push({ excluded, any: [item] });
}

/** As step-core reads Words mode, without its care for punctuation inside a word. */
function readSyntax(text: string): FakeClause[] {
  const clauses: FakeClause[] = [];
  let either = false;
  const typed = text.matchAll(/(-?)(?:["“”]([^"“”]*)["“”]?|([^\s"“”]+))/gu);
  for (const [, minus, quoted, bare = ""] of typed) {
    if (!minus && bare === "AND") continue;
    if (!minus && bare === "OR") {
      if (either || clauses.length === 0) throw lonely();
      either = true;
      continue;
    }
    const item = itemOf(quoted, bare);
    if (item.length === 0) continue;
    add(clauses, either, minus === "-", item);
    either = false;
  }
  if (either) throw lonely();
  if (clauses.length > 0 && clauses.every((c) => c.excluded))
    throw bad(`Add a word to look for. ${text.trim()} only says what to leave out.`);
  return clauses;
}

const RANGES: Record<string, string> = {
  gen: "Genesis",
  genesis: "Genesis",
  ps: "Psalms",
  psalms: "Psalms",
  john: "John",
  jn: "John",
  rom: "Romans",
  romans: "Romans",
};
const OSIS: Record<string, string> = { Genesis: "Gen", Psalms: "Ps", John: "John", Romans: "Rom" };

function checkNumbers(text: string): void {
  const bad = text
    .trim()
    .split(/\s+/)
    .find((item) => !/^[gh]\d+[a-z]?$/i.test(item));
  if (bad)
    throw new IpcError(
      "bad_strongs_number",
      `Write G (Greek) or H (Hebrew) before the number, as in G509. "${bad}" is not a Strong's number.`,
    );
}

/** The three numbers the marked words carry in the most verses. */
function matched(page: { v: FakeVerse; at: number[] }[]): StrongsMatch[] {
  const carried = new Map<string, number>();
  for (const { v, at } of page)
    for (const s of new Set(at.flatMap((i) => v.words[i]?.strongs ?? [])))
      carried.set(s, (carried.get(s) ?? 0) + 1);
  return [...carried]
    .sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))
    .slice(0, 3)
    .map(([n, count]) => ({ number: n, count, ...HEADWORDS[n] }));
}

/** As step-core marks: the letters of a word, not what follows it; a phrase in one stretch. */
function pieces(v: FakeVerse, at: number[], phrase: boolean): Marked[] {
  const out: Marked[] = [];
  const add = (text: string, marked: boolean) => {
    const last = out.at(-1);
    if (last && last.marked === marked) last.text += text;
    else if (text) out.push({ text, marked });
  };
  v.words.forEach((w, i) => {
    const [, word = "", tail = ""] = /^(.*?)([^\p{L}\p{N}]*)$/u.exec(w.text) ?? [];
    add(word, at.includes(i));
    add(tail + (i + 1 < v.words.length ? " " : ""), phrase && at.includes(i) && at.includes(i + 1));
  });
  return out;
}

export interface FakeSearchOptions {
  /** Bibles whose index is not built: they answer `building` until `finishIndex`. */
  unindexed?: string[];
  /** Bibles without Strong's numbers. */
  noStrongs?: string[];
  /** Bibles without the Old Testament, to read a typed range in. */
  noOldTestament?: string[];
}

export function createFakeSearch(options: FakeSearchOptions, isBible: (id: string) => boolean) {
  const unindexed = new Set(options.unindexed);
  const failed = new Map<string, string>();
  const listeners = new Set<(e: IndexEvent) => void>();
  const searches: SearchQuery[] = [];
  const known = (module: string) => {
    if (!isBible(module))
      throw new IpcError("module_not_found", `No Bible named ${module} is installed.`);
  };
  const hasStrongs = (module: string) => !options.noStrongs?.includes(module);
  const readRange = (module: string, text: string): string => {
    known(module);
    const m = /^([a-z]+)( \d+(-\d+)?)?$/i.exec(text.trim());
    const book = m ? RANGES[(m[1] ?? "").toLowerCase()] : undefined;
    if (!book)
      throw new IpcError(
        "invalid_scope",
        `"${text}" is not a book or passage. ${module} has the Old and New Testaments.`,
      );
    if (options.noOldTestament?.includes(module) && OT.includes(OSIS[book] ?? ""))
      throw new IpcError("invalid_scope", `${module} has no text for "${text}".`);
    return `${book}${m?.[2] ?? ""}`;
  };
  const allowed = (scope: Scope, module: string): ((p: Place) => boolean) => {
    if (scope.kind === "old_testament") return (p) => OT.includes(p.book);
    if (scope.kind === "new_testament") return (p) => !OT.includes(p.book);
    if (scope.kind === "all") return () => true;
    // A group of books arrives as its list.
    if (scope.text.includes(";")) {
      const books = scope.text.split(";");
      return (p) => books.includes(p.book);
    }
    const [name = "", chapters] = readRange(module, scope.text).split(" ");
    const [from, to = from] = (chapters ?? "").split("-").map(Number);
    return (p) =>
      p.book === OSIS[name] && (!from || (p.chapter >= from && p.chapter <= (to ?? from)));
  };

  /** The chosen Bibles that can be searched, with what is told of the others. */
  const gather = (
    query: Pick<SearchQuery, "modules"> & { mode?: SearchQuery["mode"] },
    /** A failed build is left out rather than thrown, even of the one Bible. */
    keep = false,
  ) => {
    const modules = [...new Set(query.modules)];
    const several = modules.length > 1;
    const building: BuildingBible[] = [];
    const skipped: SkippedBible[] = [];
    let searched: string[] = [];
    for (const module of modules) {
      const failure = failed.get(module);
      if (failure) {
        if (!several && !keep) throw new IpcError("index_failed", failure);
        skipped.push({ module, reason: failure });
      } else if (unindexed.has(module)) {
        building.push({ module, progress: { done: 30, total: 120 } });
      } else searched.push(module);
    }
    const withNumbers = searched.filter(hasStrongs);
    if (query.mode === "strongs" && several && withNumbers.length > 0) {
      for (const module of searched.filter((m) => !hasStrongs(m)))
        skipped.push({ module, reason: `${module} has no Strong's data.` });
      searched = withNumbers;
    }
    return { searched, building, skipped };
  };

  /** The verses of the fake's Bibles with any of the numbers, where the Bible can say. */
  const counter = (module: string) => (numbers: string[]) =>
    unindexed.has(module) || !hasStrongs(module)
      ? undefined
      : FAKE_VERSES.filter((v) => v.words.some((w) => numbers.some((n) => carries(w.strongs, n))))
          .length;

  const api = {
    async search(query: SearchQuery, offset: number, limit: number): Promise<SearchResults> {
      for (const module of query.modules) known(module);
      searches.push(query);
      if (query.mode === "strongs") checkNumbers(query.text);
      if (query.mode === "words") readSyntax(query.text);
      // The fake's Bibles all have the same verses, so a row has the text of each one searched.
      const inScope = allowed(query.scope, query.modules[0] ?? "");
      const { searched, building, skipped } = gather(query);
      // As the app: told of every chosen Bible with an index.
      const strongs = query.modules.some(
        (m) => !unindexed.has(m) && !failed.has(m) && hasStrongs(m),
      );
      const empty = {
        state: searched.length === 0 && building.length > 0 ? "building" : "ready",
        building,
        skipped,
        total: 0,
        hits: [],
        hasStrongsData: strongs,
        strongsMatches: [],
      } satisfies SearchResults;
      if (searched.length === 0 || (query.mode === "strongs" && !strongs)) return empty;
      const found = FAKE_VERSES.filter((v) => inScope(v.place)).flatMap((v) => {
        const at = marks(v, query);
        return at.length > 0 ? [{ v, at }] : [];
      });
      // The fake's best match is the verse with the most marked words for its length.
      const share = ({ v, at }: (typeof found)[number]) => at.length / v.words.length;
      const listed =
        query.sort === "relevance" && query.mode !== "strongs"
          ? [...found].sort((a, b) => share(b) - share(a))
          : found;
      return {
        ...empty,
        total: found.length,
        strongsMatches: query.mode !== "strongs" && strongs ? matched(found.slice(0, 100)) : [],
        hits: listed.slice(offset, offset + limit).map(({ v, at }) => ({
          key: v.place,
          texts: searched.map((module) => ({
            module,
            place: v.place,
            text: pieces(v, at, query.mode === "phrase"),
          })),
        })),
      };
    },
    async searchSubjects(modules: string[], text: string, scope: Scope): Promise<SubjectResults> {
      for (const module of modules) known(module);
      const inScope = allowed(scope, modules[0] ?? "");
      // Topics need no index, so a failed build only leaves that Bible's headings out.
      const { searched, building, skipped } = gather({ modules }, true);
      return {
        topics: fakeTopics(text, inScope),
        headings: searched.flatMap((module) => {
          const headings = (FAKE_HEADINGS[module] ?? []).filter(
            (h) => inScope(h.place) && holds(h.text, text),
          );
          return headings.length > 0 ? [{ module, headings }] : [];
        }),
        building,
        skipped,
      };
    },
    async getSubjectVerses(
      modules: string[],
      id: number,
      scope: Scope,
      offset: number,
      limit: number,
    ): Promise<SearchResults> {
      for (const module of modules) known(module);
      const entry = FAKE_ENTRIES[id];
      if (!entry) throw new IpcError("no_such_entry", "There is no such subheading.");
      const places = entry.places.filter(allowed(scope, modules[0] ?? ""));
      return {
        state: "ready",
        building: [],
        skipped: [],
        total: places.length,
        hasStrongsData: false,
        strongsMatches: [],
        hits: places.slice(offset, offset + limit).map((place) => {
          const verse = FAKE_VERSES.find(
            (v) =>
              v.place.book === place.book &&
              v.place.chapter === place.chapter &&
              v.place.verse === place.verse,
          );
          return {
            key: place,
            texts: modules.map((module) => ({
              module,
              place,
              text: verse ? pieces(verse, [], false) : [],
            })),
          };
        }),
      };
    },
    async readSearchRange(module: string, text: string) {
      return readRange(module, text);
    },
    async indexStatus(module: string) {
      known(module);
      return unindexed.has(module)
        ? { state: "building" as const, progress: { done: 30, total: 120 } }
        : { state: "ready" as const, hasStrongsData: hasStrongs(module) };
    },
    async ensureIndex(module: string) {
      known(module);
      failed.delete(module);
    },
    async suggestWords(
      text: string,
      language: WordLanguage,
      module: string,
      limit: number,
    ): Promise<WordSuggestions> {
      known(module);
      return suggestions(text, language, limit, counter(module));
    },
    async getWord(number: string, gloss: string | null, module: string) {
      known(module);
      return detail(number, gloss, counter(module));
    },
    async countStrongs(module: string, text: string) {
      known(module);
      if (unindexed.has(module))
        return { state: "building" as const, count: 0, scope: "both" as const };
      const sought = number(text.toUpperCase());
      const found = hasStrongs(module)
        ? FAKE_VERSES.filter((v) => v.words.some((w) => carries(w.strongs, sought)))
        : [];
      const old = found.some((v) => OT.includes(v.place.book));
      const young = found.some((v) => !OT.includes(v.place.book));
      const scope = old === young ? ("both" as const) : old ? ("ot" as const) : ("nt" as const);
      return { state: "ready" as const, count: found.length, scope };
    },
    async getVerseWords(module: string, place: Place): Promise<VerseWords> {
      known(module);
      const at = (v: FakeVerse) => v.place.book === place.book;
      const verse = FAKE_VERSES.find(
        (v) => at(v) && v.place.chapter === place.chapter && v.place.verse === place.verse,
      );
      const numbers = hasStrongs(module)
        ? [...new Set(verse?.words.flatMap((w) => (w.strongs ? [w.strongs] : [])))]
        : [];
      const ready = !unindexed.has(module);
      const verses = (sought: string, within: (v: FakeVerse) => boolean) =>
        FAKE_VERSES.filter((v) => within(v) && v.words.some((w) => carries(w.strongs, sought)))
          .length;
      return {
        state: ready || numbers.length === 0 ? "ready" : "building",
        words: numbers.map((n) => ({
          number: n,
          morph: [],
          ...HEADWORDS[n],
          ...(ready ? { inBook: verses(n, at), inBible: verses(n, () => true) } : {}),
        })),
      };
    },
    async getRelatedVerses(module: string, place: Place, by: RelatedBy): Promise<SearchResults> {
      known(module);
      const same = (v: FakeVerse) =>
        v.place.book === place.book &&
        v.place.chapter === place.chapter &&
        v.place.verse === place.verse;
      const asked = FAKE_VERSES.find(same)?.words.flatMap((w) => (w.strongs ? [w.strongs] : []));
      // The fake has one list of meanings for every verse: the verses of John 3.
      const found = FAKE_VERSES.filter((v) => {
        if (same(v)) return false;
        if (by === "meaning") return v.place.book === "John" && v.place.chapter === 3;
        return hasStrongs(module) && v.words.some((w) => asked?.includes(w.strongs ?? ""));
      }).slice(0, 50);
      const building = by === "vocabulary" && unindexed.has(module);
      return {
        state: building ? "building" : "ready",
        building: building ? [{ module, progress: { done: 1, total: 4 } }] : [],
        skipped: [],
        total: building ? 0 : found.length,
        hits: (building ? [] : found).map((v) => ({
          key: v.place,
          texts: [{ module, place: v.place, text: pieces(v, [], false) }],
        })),
        hasStrongsData: hasStrongs(module),
        strongsMatches: [],
        ...(found.length === 0 && !building
          ? { scopeNote: "No other verse shares these words." }
          : {}),
      };
    },
    async onIndexEvent(listener: (e: IndexEvent) => void) {
      listeners.add(listener);
      return () => {
        listeners.delete(listener);
      };
    },
  } satisfies Partial<Api>;

  return {
    api,
    searches,
    /** A build ends, well or with an error. */
    finishIndex(module: string, error?: string) {
      unindexed.delete(module);
      if (error) failed.set(module, error);
      for (const l of listeners)
        l({
          kind: "done",
          module,
          ...(error ? { error: { code: "index_failed", message: error } } : {}),
        });
    },
  };
}
