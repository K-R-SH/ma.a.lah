import type {
  AppError,
  AppInfo,
  BookInfo,
  Catalog,
  Chapter,
  CrossReferences,
  DownloadProgress,
  ErrorCode,
  ImportCounts,
  ImportProgress,
  ImportReport,
  IndexEvent,
  IndexStatus,
  InstallProgress,
  InstallStatus,
  InterlinearChapter,
  Item,
  ItemFilter,
  LexiconEntry,
  LexiconSource,
  ModuleSummary,
  Morphology,
  ParallelChapter,
  PassageText,
  Place,
  ReadingState,
  Repository,
  RepositoryList,
  Scope,
  SearchQuery,
  SearchResults,
  Settings,
  StrongsCount,
  StrongsLanguage,
  SubjectResults,
  VerseMarks,
  VerseWords,
  WordDetail,
  WordLanguage,
  WordSuggestions,
} from "./types";

export type ImportSource = "zip" | "folder";

/** What two verses have to share to be related. */
export type RelatedBy = "meaning" | "vocabulary";

/** Everything the UI asks of the Rust side. Screens depend on this, never on Tauri. */
export interface Api {
  getSettings(): Promise<Settings>;
  setSettings(settings: Settings): Promise<Settings>;
  listModules(): Promise<ModuleSummary[]>;
  removeModule(id: string): Promise<void>;
  /**
   * Let the user choose a zip file or a folder (the system dialog is opened by Rust, the window
   * never names a path) and import the modules in it. Resolves to `null` when the user cancels.
   */
  importModules(kind: ImportSource): Promise<ImportReport | null>;
  /** Progress of an import. Returns a function that stops listening. */
  onImportProgress(listener: (p: ImportProgress) => void): Promise<() => void>;
  /** The module repositories, and whether the notice before the first request was accepted. */
  listRepositories(): Promise<RepositoryList>;
  /** The user has read the notice: requests may be sent from now on. */
  acceptNetworkNotice(): Promise<void>;
  addRepository(name: string, catalogUrl: string, packageUrl: string): Promise<Repository>;
  setRepositoryEnabled(id: string, enabled: boolean): Promise<void>;
  removeRepository(id: string): Promise<void>;
  /** What a repository offers; asks the network when `refresh` is set or nothing is saved. */
  getCatalog(repository: string, refresh: boolean): Promise<Catalog>;
  /** What it offered when last asked, or `null`. Sends nothing. */
  getSavedCatalog(repository: string): Promise<Catalog | null>;
  /** Install or update a module. One download runs at a time. */
  downloadModule(repository: string, id: string): Promise<void>;
  cancelDownload(): Promise<void>;
  /** Progress of the download. Returns a function that stops listening. */
  onDownloadProgress(listener: (p: DownloadProgress) => void): Promise<() => void>;
  /** The books of a version, in its own order. */
  listBooks(module: string): Promise<BookInfo[]>;
  /** One chapter of a version, ready to draw. */
  getChapter(module: string, book: string, chapter: number): Promise<Chapter>;
  /**
   * One chapter in one to six versions, verses level across them. The place is in the
   * numbering of the first version, which gives the rows.
   */
  getParallel(
    modules: string[],
    book: string,
    chapter: number,
    /** Mark where the other versions of the first one's language differ from it. */
    differences?: boolean,
  ): Promise<ParallelChapter>;
  /**
   * One chapter word by word: the first of the versions in columns, with the matching words of
   * the others and the dictionary forms under each.
   */
  getInterlinear(
    modules: string[],
    book: string,
    chapter: number,
    lexicons: { greek: string; hebrew: string },
  ): Promise<InterlinearChapter>;
  /** What the user typed (`Jn 3:16`) as a place of this version; fails with a message for people. */
  resolveReference(module: string, text: string): Promise<Place>;
  /** The same place in another version, through the verse mapping. */
  convertPlace(from: string, to: string, place: Place): Promise<Place>;
  /** A place in the KJV's numbering, as a lexicon names verses, in a version's own. */
  placeFromKjv(module: string, place: Place): Promise<Place>;
  /**
   * The lexicon entry of a Strong's number (`G26`, `H0430`) from `source`, which is `step` or a
   * lexicon module's id; without it, from the installed lexicon. Fails when no entry or no lexicon.
   */
  getLexiconEntry(strongs: string, source?: string): Promise<LexiconEntry>;
  /** The lexicons the word panel offers for Greek or Hebrew, STEP's first. */
  listLexicons(language: StrongsLanguage): Promise<LexiconSource[]>;
  /** What morphology codes say in words; a code the tables do not know comes back as `unknown`. */
  expandMorphology(codes: string[]): Promise<Morphology[]>;
  /** One page of a search. A Bible without an index is queued and answers `building`. */
  search(query: SearchQuery, offset: number, limit: number): Promise<SearchResults>;
  /**
   * The topics and headings that hold the words. Topics need no index; a Bible without one is
   * queued and named in `building` until its headings are there.
   */
  searchSubjects(modules: string[], text: string, scope: Scope): Promise<SubjectResults>;
  /** One page of the verses of a subheading. */
  getSubjectVerses(
    modules: string[],
    id: number,
    scope: Scope,
    offset: number,
    limit: number,
  ): Promise<SearchResults>;
  /** How a typed search range reads (`mt 5-7` is `Matthew 5-7`); fails when it cannot be used. */
  readSearchRange(module: string, text: string): Promise<string>;
  indexStatus(module: string): Promise<IndexStatus>;
  ensureIndex(module: string): Promise<void>;
  /** In how many verses of a Bible a Strong's number stands. */
  countStrongs(module: string, number: string): Promise<StrongsCount>;
  /**
   * The words the Word search offers for what was typed, at most `limit` a group, with their
   * verses in a Bible. Without its index the counts are left out and one is queued.
   */
  suggestWords(
    text: string,
    language: WordLanguage,
    module: string,
    limit: number,
  ): Promise<WordSuggestions>;
  /** A word with the verses of each form and its related words; `gloss` picks among names. */
  getWord(number: string, gloss: string | null, module: string): Promise<WordDetail | null>;
  /**
   * The words of a verse with their counts. Without an index the counts are left out, one is
   * queued and `state` is `building`. A Bible without Strong's numbers has no words.
   */
  getVerseWords(module: string, place: Place): Promise<VerseWords>;
  /**
   * The verses related to a verse: those the built-in list puts close in meaning, in Bible
   * order, or those sharing its less common words, which needs Strong's numbers and an index.
   */
  getRelatedVerses(module: string, place: Place, by: RelatedBy): Promise<SearchResults>;
  /** How the builds of the search indexes go. Returns a function that stops listening. */
  onIndexEvent(listener: (e: IndexEvent) => void): Promise<() => void>;
  getReadingState(): Promise<ReadingState>;
  setReadingState(reading: ReadingState): Promise<ReadingState>;
  appInfo(): Promise<AppInfo>;
  /** The notes, bookmarks and highlights on the verses of a chapter. */
  chapterMarks(module: string, book: string, chapter: number): Promise<VerseMarks[]>;
  /** The passage tables' rows and TSK's entry for a verse. */
  crossReferences(
    module: string,
    book: string,
    chapter: number,
    verse: number,
  ): Promise<CrossReferences>;
  /** The words of a referenced passage, at most ten verses of it. */
  passageText(module: string, target: string): Promise<PassageText>;
  /** The user's items, the newest change first. */
  listItems(filter: ItemFilter): Promise<Item[]>;
  getItem(id: string): Promise<Item>;
  /**
   * Save an item: a new one has an empty `id`. A stored one keeps its verse; a deleted one, saved
   * again, comes back as it was.
   */
  saveItem(item: Item): Promise<Item>;
  /** Delete an item and resolve to it, for Undo. */
  deleteItem(id: string): Promise<Item>;
  /** Export to a file the user chooses; how many items, or `null` when they cancel. */
  exportItems(): Promise<number | null>;
  /** Import a backup the user chooses, or `null` when they cancel. */
  importItems(): Promise<ImportCounts | null>;
  /** The places visited, newest first, in the numbering of this version. */
  recentPlaces(module: string): Promise<Place[]>;
  recordPlace(module: string, place: Place): Promise<void>;
  /** Something to tell the user once about their data, or `null`. */
  userDataNotice(): Promise<string | null>;
  /** Open a web address in the system's browser. Needs internet. */
  openExternal(url: string): Promise<void>;
  /** Where the first-start installation stands, for a window that opens after it began. */
  installStatus(): Promise<InstallStatus>;
  /** Progress of the first-start installation. Returns a function that stops listening. */
  onInstallProgress(listener: (p: InstallProgress) => void): Promise<() => void>;
  /** Tells when the first-start installation has finished (or failed). */
  onInstallDone(listener: (error: AppError | null) => void): Promise<() => void>;
}

/** An error from the Rust side: a stable code and a message for people. */
export class IpcError extends Error {
  readonly code: ErrorCode | "unknown";
  constructor(code: ErrorCode | "unknown", message: string) {
    super(message);
    this.name = "IpcError";
    this.code = code;
  }
}

/** Turn whatever a failed call threw into an IpcError. */
export function toIpcError(e: unknown): IpcError {
  if (e instanceof IpcError) return e;
  if (e && typeof e === "object" && "code" in e && "message" in e) {
    const { code, message } = e as { code: ErrorCode; message: string };
    return new IpcError(code, String(message));
  }
  return new IpcError("unknown", typeof e === "string" ? e : "Something went wrong.");
}
