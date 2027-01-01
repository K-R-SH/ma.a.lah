import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";
import { type Api, toIpcError } from "./api";
import type {
  AppError,
  AppInfo,
  BookInfo,
  Catalog,
  Chapter,
  CrossReferences,
  DownloadProgress,
  ImportCounts,
  ImportProgress,
  ImportReport,
  IndexEvent,
  IndexStatus,
  InstallProgress,
  InstallStatus,
  InterlinearChapter,
  Item,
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
  SearchResults,
  Settings,
  StrongsCount,
  SubjectResults,
  VerseMarks,
  VerseWords,
  WordDetail,
  WordSuggestions,
} from "./types";

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (e) {
    throw toIpcError(e);
  }
}

/** The real thing: one Tauri command per method, events for the first-start installation. */
export const tauriApi: Api = {
  getSettings: () => call<Settings>("get_settings"),
  setSettings: (settings) => call<Settings>("set_settings", { settings }),
  listModules: () => call<ModuleSummary[]>("list_modules"),
  removeModule: (id) => call<void>("remove_module", { id }),
  importModules: (kind) => call<ImportReport | null>("import_modules", { kind }),
  onImportProgress: (listener) =>
    listen<ImportProgress>("import-progress", (e) => listener(e.payload)),
  listRepositories: () => call<RepositoryList>("list_repositories"),
  acceptNetworkNotice: () => call<void>("accept_network_notice"),
  addRepository: (name, catalogUrl, packageUrl) =>
    call<Repository>("add_repository", { name, catalogUrl, packageUrl }),
  setRepositoryEnabled: (id, enabled) => call<void>("set_repository_enabled", { id, enabled }),
  removeRepository: (id) => call<void>("remove_repository", { id }),
  getCatalog: (repository, refresh) => call<Catalog>("get_catalog", { repository, refresh }),
  getSavedCatalog: (repository) => call<Catalog | null>("get_saved_catalog", { repository }),
  downloadModule: (repository, id) => call<void>("download_module", { repository, id }),
  cancelDownload: () => call<void>("cancel_download"),
  onDownloadProgress: (listener) =>
    listen<DownloadProgress>("download-progress", (e) => listener(e.payload)),
  listBooks: (module) => call<BookInfo[]>("list_books", { module }),
  getChapter: (module, book, chapter) => call<Chapter>("get_chapter", { module, book, chapter }),
  getParallel: (modules, book, chapter, differences) =>
    call<ParallelChapter>("get_parallel", { modules, book, chapter, differences }),
  getInterlinear: (modules, book, chapter, lexicons) =>
    call<InterlinearChapter>("get_interlinear", { modules, book, chapter, lexicons }),
  resolveReference: (module, text) => call<Place>("resolve_reference", { module, text }),
  convertPlace: (from, to, place) => call<Place>("convert_place", { from, to, place }),
  placeFromKjv: (module, place) => call<Place>("place_from_kjv", { module, place }),
  getLexiconEntry: (strongs, source) =>
    call<LexiconEntry>("get_lexicon_entry", { strongs, source }),
  listLexicons: (language) => call<LexiconSource[]>("list_lexicons", { language }),
  expandMorphology: (codes) => call<Morphology[]>("expand_morphology", { codes }),
  search: (query, offset, limit) => call<SearchResults>("search", { query, offset, limit }),
  searchSubjects: (modules, text, scope) =>
    call<SubjectResults>("search_subjects", { modules, text, scope }),
  getSubjectVerses: (modules, id, scope, offset, limit) =>
    call<SearchResults>("get_subject_verses", { modules, id, scope, offset, limit }),
  readSearchRange: (module, text) => call<string>("read_search_range", { module, text }),
  indexStatus: (module) => call<IndexStatus>("index_status", { module }),
  ensureIndex: (module) => call<void>("ensure_index", { module }),
  countStrongs: (module, number) => call<StrongsCount>("count_strongs", { module, number }),
  suggestWords: (text, language, module, limit) =>
    call<WordSuggestions>("suggest_words", { text, language, module, limit }),
  getWord: (number, gloss, module) =>
    call<WordDetail | null>("get_word", { number, gloss, module }),
  getVerseWords: (module, place) => call<VerseWords>("get_verse_words", { module, place }),
  getRelatedVerses: (module, place, by) =>
    call<SearchResults>("get_related_verses", { module, place, by }),
  onIndexEvent: async (listener) => {
    const stops = await Promise.all(
      ["index-progress", "index-done"].map((name) =>
        listen<IndexEvent>(name, (e) => listener(e.payload)),
      ),
    );
    return () => {
      for (const stop of stops) stop();
    };
  },
  getReadingState: () => call<ReadingState>("get_reading_state"),
  setReadingState: (reading) => call<ReadingState>("set_reading_state", { reading }),
  chapterMarks: (module, book, chapter) =>
    call<VerseMarks[]>("chapter_marks", { module, book, chapter }),
  crossReferences: (module, book, chapter, verse) =>
    call<CrossReferences>("cross_references", { module, book, chapter, verse }),
  passageText: (module, target) => call<PassageText>("passage_text", { module, target }),
  listItems: (filter) => call<Item[]>("list_items", { filter }),
  getItem: (id) => call<Item>("get_item", { id }),
  saveItem: (item) => call<Item>("save_item", { item }),
  deleteItem: (id) => call<Item>("delete_item", { id }),
  exportItems: () => call<number | null>("export_items"),
  importItems: () => call<ImportCounts | null>("import_items"),
  recentPlaces: (module) => call<Place[]>("recent_places", { module }),
  recordPlace: (module, place) => call<void>("record_place", { module, place }),
  userDataNotice: () => call<string | null>("user_data_notice"),
  openExternal: (url) => openUrl(url),
  appInfo: () => call<AppInfo>("app_info"),
  installStatus: () => call<InstallStatus>("install_status"),
  onInstallProgress: (listener) =>
    listen<InstallProgress>("install-progress", (e) => listener(e.payload)),
  onInstallDone: (listener) =>
    listen<AppError | null>("install-done", (e) => listener(e.payload ?? null)),
};
