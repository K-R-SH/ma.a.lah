import { type Api, IpcError } from "./api";
import { createFakeCrossRefs, type FakeCrossRefOptions } from "./fakeCrossRefs";
import { createFakeRepositories, type FakeRepositoryOptions } from "./fakeRepositories";
import { createFakeSearch, type FakeSearchOptions } from "./fakeSearch";
import { createFakeUserData } from "./fakeUserData";
import type {
  AppInfo,
  Block,
  BookInfo,
  Chapter,
  ErrorCode,
  Grammar,
  ImportProgress,
  ImportReport,
  Inline,
  InterlinearChapter,
  LexiconEntry,
  ModuleSummary,
  Morphology,
  ParallelChapter,
  ParallelPane,
  ParallelRow,
  Place,
  ReadingState,
  SearchQuery,
  Sense,
  Settings,
} from "./types";

export const defaultSettings: Settings = {
  theme: "system",
  textSize: 19,
  redLetters: true,
  verseNumbers: true,
  studyMarks: false,
  quickLexicon: true,
  greekLexicon: "step",
  hebrewLexicon: "step",
  versionReference: false,
  differencesHideStudy: true,
  wordForms: [],
  interlinearLines: ["original", "transliteration"],
  headings: true,
  verseLines: false,
  grammarMarks: false,
  dyslexiaFont: false,
  grammarStyle: {
    tenses: {},
    moods: {},
    forms: {},
    stems: {},
    swap: false,
    passiveTint: { on: false },
    middleTint: { on: false },
    nouns: false,
    genders: {},
  },
  grammarSets: {},
};

const bible = (id: string, description: string, included: boolean): ModuleSummary => ({
  id,
  description,
  kind: "bible",
  language: "en",
  licence: "Public Domain",
  sizeBytes: 3_400_000,
  included,
  required: false,
  needsKey: false,
  stemmable: true,
  canRemove: true,
  removeBlock: null,
});

const lexicon = (id: string, description: string, language: string): ModuleSummary => ({
  id,
  description,
  kind: "lexicon",
  language,
  licence: "Public Domain",
  sizeBytes: 1_200_000,
  included: true,
  required: true,
  needsKey: false,
  stemmable: false,
  canRemove: false,
  removeBlock: { code: "required_module", message: "Required by the app" },
});

export function sampleModules(): ModuleSummary[] {
  return [
    bible("BSB", "Berean Standard Bible", true),
    bible("KJV", "King James Version", false),
    lexicon("StrongsGreek", "Strong's Greek Dictionary", "grc"),
    lexicon("StrongsHebrew", "Strong's Hebrew Dictionary", "heb"),
  ];
}

/** Applies the same removal rules as step-core, so tests and the browser preview behave alike. */
function withRules(modules: ModuleSummary[]): ModuleSummary[] {
  const bibles = modules.filter((m) => m.kind === "bible").length;
  return modules.map((m) => {
    if (m.required) return m;
    const last = m.kind === "bible" && bibles <= 1;
    return {
      ...m,
      canRemove: !last,
      removeBlock: last
        ? { code: "last_bible", message: "The app needs at least one Bible" }
        : null,
    };
  });
}

// ------------------------------------------------------------------------------------ reading

interface FakeBook {
  osis: string;
  name: string;
  shortName: string;
  chapters: number;
  testament: "ot" | "nt";
}

const FAKE_BOOKS: FakeBook[] = [
  { osis: "Gen", name: "Genesis", shortName: "Gen", chapters: 50, testament: "ot" },
  { osis: "Ps", name: "Psalms", shortName: "Ps", chapters: 150, testament: "ot" },
  { osis: "Matt", name: "Matthew", shortName: "Matt", chapters: 28, testament: "nt" },
  { osis: "John", name: "John", shortName: "John", chapters: 21, testament: "nt" },
  { osis: "Rom", name: "Romans", shortName: "Rom", chapters: 16, testament: "nt" },
];

/** Verse counts the fake knows; every other chapter has 8 to 12 verses. */
function fakeVerses(book: string, chapter: number): number {
  if (book === "Ps" && chapter === 23) return 6;
  if (book === "Ps" && chapter === 119) return 176;
  if (book === "John" && chapter === 3) return 36;
  return 8 + ((chapter * 7) % 5);
}

const word = (text: string, strongs: string, morph: string[] = [], grammar?: Grammar): Inline => ({
  type: "word",
  strongs: [strongs],
  lemma: [],
  morph,
  ...(grammar ? { grammar } : {}),
  children: [{ type: "text", text, marks: [] }],
});
/** A few invented chapters, the shapes the Reader has to draw. */
function fakeChapter(module: string, book: FakeBook, chapter: number): Chapter {
  const verses = fakeVerses(book.osis, chapter);
  const note = (n: number, label: string, t: string): Inline => ({
    type: "note",
    number: n,
    label,
    children: [{ type: "text", text: t, marks: [] }],
  });
  let blocks: Block[];
  if (book.osis === "Ps" && chapter === 23) {
    const line = (v: number, t: string, indent = 0): { indent: number; children: Inline[] } => ({
      indent,
      children: [{ type: "verse", number: v }, word(t, `H${1000 + v}`)],
    });
    blocks = [
      {
        type: "lines",
        lines: [
          line(1, "The Shepherd keeps me; I shall not lack."),
          line(2, "He makes me lie down in green pastures", 1),
          line(3, "He restores my soul.", 1),
          line(4, "Though I walk through the valley, I fear no evil."),
          line(5, "You prepare a table before me."),
          line(6, "Goodness and mercy will follow me."),
        ],
      },
    ];
  } else if (book.osis === "John" && chapter === 3) {
    blocks = [
      {
        type: "heading",
        level: 2,
        canonical: false,
        children: [{ type: "text", text: "Jesus and Nicodemus", marks: [] }],
      },
      {
        type: "paragraph",
        children: [
          { type: "verse", number: 1 },
          word("Now there was a man", "G444", ["robinson:V-IAI-3S"], {
            type: "greek_verb",
            tense: "imperfect",
            voice: "active",
            mood: "indicative",
          }),
          { type: "text", text: " of the Pharisees named Nicodemus.", marks: [] },
          note(1, "a", "An invented note on the name."),
          { type: "verse", number: 2 },
          { type: "text", text: "He came to Jesus by night and said, ", marks: [] },
          { type: "text", text: "“Rabbi, we know you are a teacher.”", marks: [] },
        ],
      },
      {
        type: "paragraph",
        children: [
          { type: "verse", number: 3 },
          { type: "text", text: "Jesus answered him, ", marks: [] },
          {
            type: "text",
            text: "“Unless one is born again, he cannot see the kingdom of God.”",
            marks: ["jesus"],
          },
          {
            type: "reference",
            target: "John.1.13",
            children: [{ type: "text", text: " (John 1:13)", marks: [] }],
          },
        ],
      },
      {
        type: "paragraph",
        children: [
          { type: "verse", number: 4 },
          { type: "text", text: "Nicodemus asked how a man can be born ", marks: [] },
          word("again", "G509", ["robinson:ADV"]),
          { type: "text", text: " when he is old.", marks: [] },
        ],
      },
    ];
  } else {
    // Many words with Strong's numbers, as in a real chapter: this is what makes Psalm 119 heavy.
    const filler = ["the", "word", "of", "the", "LORD", "endures", "for", "ever", "and", "ever"];
    blocks = [
      {
        type: "paragraph",
        children: Array.from({ length: verses }, (_, i): Inline[] => [
          { type: "verse", number: i + 1 },
          ...[`Invented`, "text", "of", `${book.name}`, `${chapter}:${i + 1}`, ...filler].map(
            (w, j): Inline => ({
              type: "word",
              strongs: [`G${100 + j}`],
              lemma: [`lemma${j}`],
              morph: [],
              children: [{ type: "text", text: `${w} `, marks: [] }],
            }),
          ),
        ]).flat(),
      },
    ];
  }
  return {
    module,
    book: book.osis,
    bookName: book.name,
    chapter,
    title: `${book.name} ${chapter}`,
    previous: null,
    next: null,
    direction: "ltr",
    language: "en",
    intro:
      chapter === 1
        ? [
            {
              type: "paragraph",
              children: [{ type: "text", text: `About ${book.name}.`, marks: [] }],
            },
          ]
        : [],
    blocks,
    empty: false,
    warnings: 0,
  };
}

const PARALLEL_VERB: Grammar = { type: "greek_verb", tense: "aorist", mood: "indicative" };

/** One verse of a version, as a cell of the Parallel view: many words with Strong's numbers. */
function fakeParallelBlocks(
  module: string,
  book: FakeBook,
  chapter: number,
  verse: number,
): Block[] {
  const filler = ["the", "word", "of", "the", "LORD", "endures", "for", "ever", "and", "ever"];
  return [
    {
      type: "paragraph",
      children: [
        { type: "verse", number: verse },
        ...[module, "text", "of", `${book.name}`, `${chapter}:${verse}`, ...filler].map(
          (w, j): Inline => ({
            type: "word",
            strongs: [`G${100 + j}`],
            lemma: [`lemma${j}`],
            morph: [],
            // One verb to a verse of John, for the grammar line and its key.
            ...(j === 0 && book.osis === "John" ? { grammar: PARALLEL_VERB } : {}),
            children: [{ type: "text", text: `${w} `, marks: [] }],
          }),
        ),
      ],
    },
  ];
}

function chapterBefore(books: FakeBook[], book: string, chapter: number): Place | null {
  const i = books.findIndex((b) => b.osis === book);
  if (chapter > 1) return { book, chapter: chapter - 1 };
  const prev = books[i - 1];
  return prev ? { book: prev.osis, chapter: prev.chapters } : null;
}

function chapterAfter(books: FakeBook[], book: string, chapter: number): Place | null {
  const i = books.findIndex((b) => b.osis === book);
  const b = books[i];
  if (b && chapter < b.chapters) return { book, chapter: chapter + 1 };
  const next = books[i + 1];
  return next ? { book: next.osis, chapter: 1 } : null;
}

/** What the next fake import does. By default it adds the ASV, as if a zip with it was chosen. */
export interface FakeImport {
  cancel?: boolean;
  fail?: { code: ErrorCode; message: string };
  report?: ImportReport;
  /** Modules added to the library when the import succeeds. */
  add?: ModuleSummary[];
  /** Waits for this before finishing, so a test can look at the screen meanwhile. */
  hold?: Promise<void>;
  /** Progress to report while running. */
  progress?: ImportProgress[];
}

export interface FakeOptions extends FakeSearchOptions, FakeRepositoryOptions, FakeCrossRefOptions {
  settings?: Partial<Settings>;
  modules?: ModuleSummary[];
  /** Milliseconds each call takes, to see loading states in the browser. */
  delay?: number;
  /** Make the next setSettings call fail with this message. */
  failSave?: string;
  /** Books a version has no text for (module id to OSIS ids). */
  bookless?: Record<string, string[]>;
  /** Chapters to use instead of the invented ones, keyed `module/Book/chapter`. */
  chapters?: Record<string, Partial<Chapter>>;
  /** Make the lexicon calls fail as if no lexicon module were installed. */
  noLexicon?: boolean;
  /** Where the reading state starts. */
  reading?: Partial<ReadingState>;
  /** Chapters that fail, keyed `module/Book/chapter`. */
  chapterErrors?: Record<string, { code: ErrorCode; message: string }>;
  /**
   * Parallel chapters to use instead of the invented, level ones: return `undefined` to fall back.
   * For the shapes that need real numbering (a cell that spans rows, an extra verse).
   */
  /** The word-by-word chapter to answer with; without it the fake has empty columns. */
  interlinear?: (
    modules: string[],
    book: string,
    chapter: number,
    lexicons: { greek: string; hebrew: string },
  ) => InterlinearChapter | null;
  parallel?: (
    modules: string[],
    book: string,
    chapter: number,
    differences: boolean,
  ) => ParallelChapter | undefined;
}

// ------------------------------------------------------------------------------------ study

const t = (text: string) => ({ kind: "text" as const, text });
const link = (number: string) => ({ kind: "link" as const, text: number.slice(1), number });

/** Invented entries (not Strong's text): enough to draw every shape the word panel has. */
/** STEP's senses, for the numbers the tests read them of. The words of the meanings are invented. */
const FAKE_SENSES: Record<string, Sense[]> = {
  G2424: [
    {
      number: "G2424G",
      gloss: "Jesus",
      headword: "Ἰησοῦς",
      transliteration: "Iēsous",
      partOfSpeech: "N:N-M-P",
      meaning: [
        { kind: "text", text: "JESUS", bold: true },
        { kind: "text", text: ": " },
        { kind: "ref", target: "John.4.1", text: "Jhn.4:1" },
      ],
    },
    {
      number: "G2424I",
      gloss: "Joshua",
      headword: "Ἰησοῦς",
      transliteration: "Iēsous",
      partOfSpeech: "N:N-M-P",
      meaning: [{ kind: "text", text: "Joshua, an invented note." }],
    },
  ],
};

const FAKE_ENTRIES: Record<string, Omit<LexiconEntry, "module" | "moduleName" | "number">> = {
  G2424: {
    headword: "Ἰησοῦς",
    transliteration: "Iēsous",
    etymology: [],
    meaning: [t("A name. An invented gloss.")],
    see: [],
  },
  G509: {
    headword: "ἄνωθεν",
    transliteration: "anōthen",
    pronunciation: "an'-o-then",
    etymology: [t("from "), link("G507")],
    meaning: [t("From above; by analogy, from the first, or anew. An invented gloss.")],
    renderings: "from above, again, from the beginning",
    see: [],
  },
  G507: {
    headword: "ἄνω",
    transliteration: "anō",
    etymology: [t("adverb from "), link("G473")],
    meaning: [t("Upward, or on the top. An invented gloss.")],
    renderings: "above, up",
    see: [],
  },
  G26: {
    headword: "ἀγάπη",
    transliteration: "agapē",
    etymology: [t("from "), link("G25")],
    meaning: [t("Love, goodwill. An invented gloss.")],
    renderings: "love, charity",
    see: [t(" see GREEK for "), link("G25"), t(" see HEBREW for "), t("0160")],
  },
  G444: {
    headword: "ἄνθρωπος",
    transliteration: "anthrōpos",
    etymology: [],
    meaning: [t("A human being. An invented gloss.")],
    renderings: "man",
    see: [],
  },
  H1254: {
    transliteration: "bara'",
    etymology: [],
    meaning: [t("To create. An invented gloss.")],
    see: [],
    hebrewVerb: true,
    related: ["H1001"],
  },
  H1001: {
    headword: "אֶרֶץ",
    headwordSource: "Open Scriptures Hebrew Lexicon (CC BY 4.0)",
    transliteration: "'erets",
    pronunciation: "eh'-rets",
    etymology: [],
    meaning: [t("Earth, land. An invented gloss.")],
    renderings: "country, earth, land",
    see: [],
  },
};

/** A joined Hebrew code, part by part; `HTz` is a part the tables lack, `HTa` one STEP lacks. */
function fakeHebrewMorph(code: string): Morphology {
  const codes = code.slice("oshm:".length).split("/");
  const word = codes.length - 1 - [...codes].reverse().findIndex((c) => !c.startsWith("S"));
  return {
    kind: "expanded",
    code,
    scheme: "oshm",
    source: codes.includes("HTa") ? "table+oshm" : "table",
    parts: codes.map((c, i) => {
      const label = codes.length > 1 ? { label: i < word ? "Prefix" : "Word" } : {};
      const suffix = i > word ? { label: "Suffix" } : {};
      if (c === "HTz") return { ...label, rows: [], sentence: [], unknown: c };
      const what = c.includes("N") ? "Noun" : c.startsWith("S") ? "Suffix" : "Preposition";
      return {
        ...label,
        ...suffix,
        rows: [{ label: "Function", value: what }],
        summary: what,
        sentence: [],
      };
    }),
  };
}

/** What the fake says of a code: `ZZ…` is not in its tables, the rest is invented words. */
function fakeMorph(code: string): Morphology {
  if (code.startsWith("oshm:")) return fakeHebrewMorph(code);
  if (/^[a-z]+:ZZ/i.test(code) || code.startsWith("strongsMorph:")) {
    return {
      kind: "unknown",
      code,
      reason: "The code is not in the app's morphology tables.",
    };
  }
  const plain = code.replace(/^[a-z]+:/i, "");
  return {
    kind: "expanded",
    code,
    scheme: code.split(":")[0] ?? "robinson",
    source: "table",
    parts: [
      {
        rows: [
          { label: "Part of speech", value: plain.startsWith("V") ? "Verb" : "Adverb" },
          { label: "Tense", value: "Present" },
        ],
        summary: plain.startsWith("V") ? "Verb Present" : "Adverb",
        sentence: [
          { text: "An invented ", strong: false },
          { text: "reading", strong: true },
          { text: " of the code.", strong: false },
        ],
      },
    ],
  };
}

/** An in-memory Api for tests and for running the UI in a plain browser. */
export function createFakeApi(options: FakeOptions = {}): Api & {
  saved: Settings[];
  finishIndex: (module: string, error?: string) => void;
  repositories: ReturnType<typeof createFakeRepositories>["state"];
  state: {
    settings: Settings;
    modules: ModuleSummary[];
    importNext: FakeImport;
    asked: string[];
    reading: ReadingState;
    chaptersAsked: string[];
    parallelAsked: string[];
    entriesAsked: string[];
    /** The outside addresses opened. */
    opened: string[];
    searches: SearchQuery[];
  };
} {
  const state = {
    settings: { ...defaultSettings, ...options.settings },
    modules: withRules(options.modules ?? sampleModules()),
    importNext: {} as FakeImport,
    asked: [] as string[],
    reading: {
      modules: [],
      compared: [],
      parallel: false,
      place: null,
      view: "normal",
      differences: false,
      ...options.reading,
    } as ReadingState,
    chaptersAsked: [] as string[],
    parallelAsked: [] as string[],
    entriesAsked: [] as string[],
    opened: [] as string[],
    searches: [] as SearchQuery[],
  };
  const search = createFakeSearch(options, (id) =>
    state.modules.some((m) => m.id === id && m.kind === "bible"),
  );
  state.searches = search.searches;
  const repositories = createFakeRepositories(options, {
    modules: () => state.modules,
    add: (id, description, kind) => {
      const downloaded = {
        included: false,
        required: false,
        canRemove: true,
        removeBlock: null,
      };
      const like =
        kind === "bible"
          ? bible(id, description, false)
          : { ...lexicon(id, description, "en"), ...downloaded };
      state.modules = withRules([...state.modules.filter((m) => m.id !== id), like]);
    },
  });
  const lacks = (module: string, book: string) =>
    options.bookless?.[module]?.includes(book) ?? false;
  const booksOf = (module: string): FakeBook[] => {
    if (!state.modules.some((m) => m.id === module && m.kind === "bible"))
      throw new IpcError("module_not_found", `No module named ${module} is installed.`);
    return FAKE_BOOKS;
  };
  const bookIn = (module: string, osis: string): FakeBook => {
    const book = booksOf(module).find((b) => b.osis === osis);
    if (!book) throw new IpcError("invalid_reference", `“${osis}” is not a book of ${module}.`);
    return book;
  };
  const withText = (module: string) => booksOf(module).filter((b) => !lacks(module, b.osis));
  /** As step-core does: installed Bibles only, the default when none is left, a place in range. */
  const resolveState = (r: ReadingState): ReadingState => {
    const bibles = state.modules.filter((m) => m.kind === "bible").map((m) => m.id);
    const kept = r.modules.filter((m, i) => bibles.includes(m) && r.modules.indexOf(m) === i);
    const first = bibles.includes("BSB") ? "BSB" : bibles[0];
    const modules = kept.length > 0 ? kept.slice(0, 4) : first ? [first] : [];
    return {
      modules,
      compared: r.compared.filter((m, i) => bibles.includes(m) && r.compared.indexOf(m) === i),
      parallel: r.parallel && modules.length > 1,
      place: r.place ?? { book: "John", chapter: 1 },
      view: r.view,
      differences: r.differences,
    };
  };
  const importListeners = new Set<(p: ImportProgress) => void>();
  const saved: Settings[] = [];
  const wait = () =>
    options.delay ? new Promise((r) => setTimeout(r, options.delay)) : Promise.resolve();
  const info: AppInfo = { name: "ma.a.lah", version: "0.0.1", libraryPath: "(in memory)" };
  return {
    saved,
    state,
    ...search.api,
    ...repositories.api,
    repositories: repositories.state,
    ...createFakeUserData(),
    ...createFakeCrossRefs(options),
    finishIndex: search.finishIndex,
    async getSettings() {
      await wait();
      return { ...state.settings };
    },
    async setSettings(settings) {
      await wait();
      if (options.failSave) throw new IpcError("io", options.failSave);
      if (settings.textSize < 14 || settings.textSize > 28) {
        throw new IpcError("invalid_text_size", "Use a size from 14 to 28.");
      }
      state.settings = { ...settings };
      saved.push({ ...settings });
      return { ...settings };
    },
    async listModules() {
      await wait();
      return state.modules.map((m) => ({ ...m }));
    },
    async removeModule(id) {
      await wait();
      const m = state.modules.find((x) => x.id === id);
      if (!m) throw new IpcError("module_not_found", `No module named ${id} is installed.`);
      if (!m.canRemove && m.removeBlock)
        throw new IpcError(m.removeBlock.code, m.removeBlock.message);
      state.modules = withRules(state.modules.filter((x) => x.id !== id));
    },
    async importModules(kind) {
      await wait();
      state.asked.push(kind);
      const next = state.importNext;
      state.importNext = {};
      if (next.cancel) return null;
      for (const p of next.progress ?? []) for (const l of importListeners) l(p);
      await next.hold;
      if (next.fail) throw new IpcError(next.fail.code, next.fail.message);
      const add = next.add ?? [bible("ASV", "American Standard Version", false)];
      const have = new Set(state.modules.map((m) => m.id));
      const fresh = add.filter((m) => !have.has(m.id));
      state.modules = withRules([...state.modules, ...fresh]);
      return (
        next.report ?? {
          imported: fresh.map((m) => m.id),
          skipped: add
            .filter((m) => have.has(m.id))
            .map((m) => ({ id: m.id, reason: "already_installed" })),
        }
      );
    },
    async onImportProgress(listener) {
      importListeners.add(listener);
      return () => importListeners.delete(listener);
    },
    async listBooks(module) {
      await wait();
      return booksOf(module).map(
        (b): BookInfo => ({
          osis: b.osis,
          name: b.name,
          shortName: b.shortName,
          chapters: b.chapters,
          verses: Array.from({ length: b.chapters }, (_, i) => fakeVerses(b.osis, i + 1)),
          testament: b.testament,
          hasText: !lacks(module, b.osis),
        }),
      );
    },
    async getChapter(module, book, chapter) {
      await wait();
      state.chaptersAsked.push(`${module}/${book}/${chapter}`);
      const failing = options.chapterErrors?.[`${module}/${book}/${chapter}`];
      if (failing) throw new IpcError(failing.code, failing.message);
      const b = bookIn(module, book);
      if (lacks(module, book))
        throw new IpcError("no_such_book", `${module} has no text for ${b.name}.`);
      if (chapter < 1 || chapter > b.chapters)
        throw new IpcError(
          "invalid_reference",
          `${b.name} has ${b.chapters} chapters, so chapter ${chapter} does not exist.`,
        );
      const books = withText(module);
      return {
        ...fakeChapter(module, b, chapter),
        previous: chapterBefore(books, book, chapter),
        next: chapterAfter(books, book, chapter),
        ...options.chapters?.[`${module}/${book}/${chapter}`],
      };
    },
    async getInterlinear(modules, book, chapter, lexicons) {
      const given = options.interlinear?.(modules, book, chapter, lexicons);
      if (given) return given;
      const parallel = await this.getParallel(modules, book, chapter);
      return {
        book: parallel.book,
        bookName: parallel.bookName,
        chapter: parallel.chapter,
        title: parallel.title,
        previous: parallel.previous,
        next: parallel.next,
        panes: parallel.panes.map((pane) => ({ pane, wordData: false, numbersSuspect: false })),
        verses: [],
      };
    },
    async getParallel(modules, book, chapter, differences = false) {
      await wait();
      state.parallelAsked.push(`${modules.join("+")}/${book}/${chapter}`);
      const first = modules[0];
      if (first === undefined || modules.length > 6)
        throw new IpcError("module", "Choose from one to 6 versions.");
      const given = options.parallel?.(modules, book, chapter, differences);
      if (given) return given;
      const b = bookIn(first, book);
      if (lacks(first, book))
        throw new IpcError("no_such_book", `${first} has no text for ${b.name}.`);
      if (chapter < 1 || chapter > b.chapters)
        throw new IpcError(
          "invalid_reference",
          `${b.name} has ${b.chapters} chapters, so chapter ${chapter} does not exist.`,
        );
      const panes = modules.map((module, i): ParallelPane => {
        const summary = state.modules.find((m) => m.id === module);
        const problem =
          i > 0 && lacks(module, book) ? `${module} has no text for ${b.name}.` : null;
        return {
          module,
          description: summary?.description ?? module,
          direction: "ltr",
          language: "en",
          problem,
          empty: false,
        };
      });
      const rows = Array.from(
        { length: fakeVerses(book, chapter) },
        (_, i): ParallelRow => ({
          label: String(i + 1),
          cells: panes.map((pane) =>
            pane.problem
              ? { kind: "empty" }
              : {
                  kind: "text",
                  verses: [i + 1],
                  book,
                  chapters: [chapter],
                  reference: `${b.name} ${chapter}:${i + 1}`,
                  span: 1,
                  blocks: fakeParallelBlocks(pane.module, b, chapter, i + 1),
                },
          ),
        }),
      );
      const books = withText(first);
      return {
        book,
        bookName: b.name,
        chapter,
        title: `${b.name} ${chapter}`,
        previous: chapterBefore(books, book, chapter),
        next: chapterAfter(books, book, chapter),
        panes,
        rows,
      };
    },
    async resolveReference(module, input) {
      await wait();
      const books = booksOf(module);
      const m = /^\s*(.+?)\s*(?:(\d+)(?:\s*[:.]\s*(\d+)(?:\s*-\s*(\d+))?)?)?\s*$/.exec(input);
      const key = (m?.[1] ?? "").toLowerCase().replace(/\.$/, "");
      const book = books.find((b) =>
        [b.osis, b.name, b.shortName].some((n) => n.toLowerCase() === key),
      );
      if (!m || !book) throw new IpcError("invalid_reference", `“${input}” is not a reference.`);
      if (!m[2]) return { book: book.osis, chapter: 1 };
      const chapter = Number(m[2]);
      if (chapter < 1 || chapter > book.chapters)
        throw new IpcError(
          "invalid_reference",
          `${book.name} has ${book.chapters} chapters, so chapter ${chapter} does not exist.`,
        );
      if (!m[3]) return { book: book.osis, chapter };
      const last = fakeVerses(book.osis, chapter);
      const verse = Number(m[3]);
      if (verse < 1 || verse > last)
        throw new IpcError(
          "invalid_reference",
          `${book.name} ${chapter} has ${last} verses, so verse ${verse} does not exist.`,
        );
      return m[4]
        ? { book: book.osis, chapter, verse, verseEnd: Math.min(Number(m[4]), last) }
        : { book: book.osis, chapter, verse };
    },
    async convertPlace(from, to, place) {
      await wait();
      booksOf(from);
      booksOf(to);
      if (lacks(to, place.book))
        throw new IpcError("no_such_book", `${to} has no text for ${place.book}.`);
      return { ...place };
    },
    async placeFromKjv(module, place) {
      await wait();
      booksOf(module);
      return { ...place };
    },
    async getLexiconEntry(strongs, source) {
      await wait();
      state.entriesAsked.push(strongs);
      if (options.noLexicon)
        throw new IpcError("no_lexicon", "No lexicon module is installed for this number.");
      const number = strongs.toUpperCase();
      // as the core, an entry is found by the number without its letter
      const base = number.replace(/[A-Z]$/, "");
      const entry = FAKE_ENTRIES[base];
      if (!entry) throw new IpcError("no_such_entry", `The lexicon has no entry for ${strongs}.`);
      const greek = number.startsWith("G");
      const moduleName = greek ? "Strong's Greek Dictionary" : "Strong's Hebrew Dictionary";
      const { pronunciation, ...rest } = entry;
      const own = {
        module: greek ? "StrongsGreek" : "StrongsHebrew",
        moduleName,
        number,
        ...rest,
      };
      // As the core: STEP's entry unless an installed lexicon is asked for. A number with no
      // senses written out here takes its meaning from Strong's, as STEP's Hebrew entries do.
      if (source !== "step") return pronunciation ? { ...own, pronunciation } : own;
      const senses = FAKE_SENSES[base];
      const plain = {
        number,
        gloss: `gloss of ${number}`,
        headword: entry.headword ?? "",
        transliteration: entry.transliteration ?? "",
        partOfSpeech: "",
        meaning: [],
      };
      const { etymology, meaning, renderings, see, ...head } = own;
      const step = { ...head, module: "step", moduleName: "STEP Bible (CC BY 4.0)" };
      if (senses) return { ...step, etymology: [], meaning: [], see: [], senses };
      return {
        ...step,
        etymology,
        meaning,
        see,
        ...(renderings ? { renderings } : {}),
        senses: [plain],
        meaningSource: moduleName,
      };
    },
    async listLexicons(language) {
      await wait();
      const greek = language === "greek";
      return [
        { id: "step", name: "STEP Bible (CC BY 4.0)" },
        {
          id: greek ? "StrongsGreek" : "StrongsHebrew",
          name: greek ? "Strong's Greek Dictionary" : "Strong's Hebrew Dictionary",
        },
      ];
    },
    async openExternal(url) {
      state.opened.push(url);
    },
    async expandMorphology(codes) {
      await wait();
      return codes.map(fakeMorph);
    },
    async getReadingState() {
      await wait();
      return resolveState(state.reading);
    },
    async setReadingState(reading) {
      await wait();
      state.reading = resolveState(reading);
      return { ...state.reading };
    },
    async appInfo() {
      return info;
    },
    async installStatus() {
      return { running: false, progress: null, error: null };
    },
    async onInstallProgress() {
      return () => {};
    },
    async onInstallDone() {
      return () => {};
    },
  };
}
