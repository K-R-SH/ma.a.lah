import { useMutation, useQueries, useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useState } from "react";
import type { Api, ImportSource } from "@/ipc/api";
import { toIpcError } from "@/ipc/api";
import { useApi } from "@/ipc/context";
import type {
  AppError,
  ImportProgress,
  InstallProgress,
  Place,
  ReadingState,
  Scope,
  SearchQuery,
  Settings,
  StrongsLanguage,
} from "@/ipc/types";

export const keys = {
  settings: ["settings"] as const,
  modules: ["modules"] as const,
  repositories: ["repositories"] as const,
  /** The saved lists of the repositories, which say what is installed too. */
  catalogs: ["catalog"] as const,
  catalog: (repository: string) => ["catalog", repository] as const,
  appInfo: ["appInfo"] as const,
  reading: ["reading"] as const,
  recent: ["recent"] as const,
  books: (module: string) => ["books", module] as const,
  chapter: (module: string, book: string, chapter: number) =>
    ["chapter", module, book, chapter] as const,
  parallel: (modules: readonly string[], book: string, chapter: number, differences: boolean) =>
    ["parallel", modules.join("+"), book, chapter, differences] as const,
  /** Everything the word study read from lexicons and morphology tables. */
  study: ["study"] as const,
  lexicon: (strongs: string, source: string) => ["study", "lexicon", source, strongs] as const,
  lexicons: (language: StrongsLanguage) => ["study", "lexicons", language] as const,
  morphology: (codes: readonly string[]) => ["study", "morphology", codes.join(" ")] as const,
  /** Everything read from the search indexes. */
  found: ["found"] as const,
  results: (query: SearchQuery | null) => ["found", "results", query] as const,
  subjects: (modules: string[], text: string, scope: Scope) =>
    ["found", "subjects", modules, text, scope] as const,
  subjectVerses: (modules: string[], id: number, scope: Scope, page: number) =>
    ["found", "subject-verses", modules, id, scope, page] as const,
  index: (module: string) => ["found", "index", module] as const,
  count: (module: string, number: string) => ["found", "count", module, number] as const,
  words: (text: string, language: string, module: string, limit: number) =>
    ["found", "words", text, language, module, limit] as const,
  word: (number: string, gloss: string | null, module: string) =>
    ["found", "word", module, number, gloss] as const,
  related: (module: string, place: Place, by: string) =>
    ["found", "related", module, place.book, place.chapter, place.verse, by] as const,
  verseWords: (module: string, place: Place) =>
    ["found", "words", module, place.book, place.chapter, place.verse] as const,
  range: (module: string, text: string) => ["found", "range", module, text] as const,
};

export function useSettings() {
  const api = useApi();
  return useQuery({
    queryKey: keys.settings,
    queryFn: () => api.getSettings(),
    staleTime: Infinity,
  });
}

/**
 * Change settings. The screen shows the new value at once (the cache is updated before the call
 * returns); if saving fails the old value comes back and `error` says why. Saves run one after
 * the other so a fast slider cannot leave an older value on disk.
 */
export function useUpdateSettings() {
  const api = useApi();
  const qc = useQueryClient();
  const mutation = useMutation({
    scope: { id: "settings" },
    mutationFn: ({ next }: { next: Settings; previous: Settings }) => api.setSettings(next),
    onError: (_e, { previous }) => {
      qc.setQueryData(keys.settings, previous);
    },
  });
  return {
    update(patch: Partial<Settings>) {
      const previous = qc.getQueryData<Settings>(keys.settings);
      if (!previous) return;
      const next = { ...previous, ...patch };
      qc.setQueryData(keys.settings, next); // on screen at once, before the file is written
      mutation.mutate({ next, previous });
    },
    error: mutation.isError ? toIpcError(mutation.error) : null,
    reset: mutation.reset,
  };
}

export function useModules() {
  const api = useApi();
  return useQuery({ queryKey: keys.modules, queryFn: () => api.listModules() });
}

export function useRemoveModule() {
  const api = useApi();
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (id: string) => api.removeModule(id),
    onSettled: () => {
      qc.invalidateQueries({ queryKey: keys.modules });
      qc.invalidateQueries({ queryKey: keys.catalogs });
      // A removed Bible leaves the list of those searched with other word forms.
      qc.invalidateQueries({ queryKey: keys.settings });
      // Nothing read from the removed module, or the place that names it, may be shown again.
      for (const queryKey of [keys.reading, ["chapter"], ["parallel"], ["interlinear"], ["books"]])
        qc.removeQueries({ queryKey });
      qc.invalidateQueries({ queryKey: keys.study });
      qc.invalidateQueries({ queryKey: keys.found });
    },
  });
}

/**
 * Import modules: the user chooses a zip file or a folder in the system dialog, Rust does the
 * work, and `progress` follows it. `report` is what the last import did; it stays until dismissed.
 */
export function useImportModules() {
  const api = useApi();
  const qc = useQueryClient();
  const [progress, setProgress] = useState<ImportProgress | null>(null);
  const mutation = useMutation({
    mutationFn: (kind: ImportSource) => api.importModules(kind),
    onMutate: () => setProgress(null),
    onSettled: () => {
      setProgress(null);
      qc.invalidateQueries({ queryKey: keys.modules });
      qc.invalidateQueries({ queryKey: keys.catalogs });
      // A lexicon or a morphology module that came or went changes what a word can say.
      qc.invalidateQueries({ queryKey: ["interlinear"] });
      qc.invalidateQueries({ queryKey: keys.study });
      qc.invalidateQueries({ queryKey: keys.found });
    },
  });
  useEffect(() => {
    let stopped = false;
    let stop: (() => void) | undefined;
    api
      .onImportProgress((p) => setProgress(p))
      .then((s) => {
        if (stopped) s();
        else stop = s;
      });
    return () => {
      stopped = true;
      stop?.();
    };
  }, [api]);
  return {
    start: (kind: ImportSource) => mutation.mutate(kind),
    running: mutation.isPending,
    progress,
    /** `null` when nothing was imported yet, the user cancelled, or it failed. */
    report: mutation.data ?? null,
    error: mutation.isError ? toIpcError(mutation.error) : null,
    dismiss: mutation.reset,
  };
}

/** The books of a version. Waits until a version is known. */
export function useBooks(module: string | undefined) {
  const api = useApi();
  return useQuery({
    queryKey: keys.books(module ?? ""),
    queryFn: () => api.listBooks(module ?? ""),
    enabled: !!module,
    staleTime: 60_000,
  });
}

/** The books of each version, in the order asked; `undefined` until a list is there. */
export function useBooksOf(modules: readonly string[]) {
  const api = useApi();
  return useQueries({
    queries: modules.map((module) => ({
      queryKey: keys.books(module),
      queryFn: () => api.listBooks(module),
      staleTime: 60_000,
    })),
  }).map((q) => q.data);
}

/** One chapter. Kept for a minute so going back and forth costs no call. */
export function useChapter(module: string | undefined, book: string, chapter: number) {
  const api = useApi();
  return useQuery({
    queryKey: keys.chapter(module ?? "", book, chapter),
    queryFn: () => api.getChapter(module ?? "", book, chapter),
    enabled: !!module,
    staleTime: 60_000,
  });
}

const lexiconQuery = (api: Api, strongs: string, source: string) => ({
  queryKey: keys.lexicon(strongs, source),
  queryFn: () => api.getLexiconEntry(strongs, source),
  staleTime: 60_000,
  retry: false,
});

/** The setting that holds the lexicon chosen for a number's language. */
export const lexiconSetting = (strongs: string) =>
  strongs.startsWith("H") ? "hebrewLexicon" : "greekLexicon";

/**
 * What the chosen lexicon says of a Strong's number. A missing lexicon or entry is an error to
 * show, not to retry.
 */
export function useLexiconEntry(strongs: string | null) {
  const api = useApi();
  const settings = useSettings().data;
  const source = settings?.[lexiconSetting(strongs ?? "")] ?? "step";
  return useQuery({
    ...lexiconQuery(api, strongs ?? "", source),
    enabled: !!strongs && !!settings,
  });
}

/** The lexicons to choose from for a language. */
export function useLexicons(language: StrongsLanguage) {
  const api = useApi();
  return useQuery({
    queryKey: keys.lexicons(language),
    queryFn: () => api.listLexicons(language),
    staleTime: 60_000,
  });
}

/** The related numbers of each of `numbers`, as far as their entries have been read. */
export function useRelatedNumbers(numbers: readonly string[]): string[] {
  const api = useApi();
  return useQueries({
    // The related numbers are the same whichever lexicon is chosen; STEP's has nearly all.
    queries: numbers.map((n) => lexiconQuery(api, n, "step")),
    combine: (entries) => entries.flatMap((e) => e.data?.related ?? []),
  });
}

/** What morphology codes say in words. */
export function useMorphology(codes: readonly string[]) {
  const api = useApi();
  return useQuery({
    queryKey: keys.morphology(codes),
    queryFn: () => api.expandMorphology([...codes]),
    enabled: codes.length > 0,
    staleTime: 60_000,
    retry: false,
  });
}

/** One chapter in several versions, with the first version giving the rows. */
export function useParallel(
  modules: readonly string[],
  book: string,
  chapter: number,
  differences: boolean,
) {
  const api = useApi();
  const queryKey = keys.parallel(modules, book, chapter, differences);
  return useQuery({
    queryKey,
    queryFn: () => api.getParallel([...modules], book, chapter, differences),
    staleTime: 60_000,
    // Turning the marks on or off keeps the text on the page until the marked text arrives.
    placeholderData: (previous, query) =>
      query?.queryKey.slice(0, 4).join() === queryKey.slice(0, 4).join() ? previous : undefined,
  });
}

/** One chapter word by word, the first version giving the columns. */
export function useInterlinear(modules: readonly string[], book: string, chapter: number) {
  const api = useApi();
  const settings = useSettings().data;
  // The dictionary forms come from the lexicons chosen in the word panel.
  const greek = settings?.greekLexicon ?? "step";
  const hebrew = settings?.hebrewLexicon ?? "step";
  const queryKey = ["interlinear", modules.join(), book, chapter, greek, hebrew] as const;
  return useQuery({
    queryKey,
    queryFn: () => api.getInterlinear([...modules], book, chapter, { greek, hebrew }),
    enabled: !!settings,
    staleTime: 60_000,
    // Choosing another lexicon keeps the text, and the place in it, until the new forms arrive.
    placeholderData: (previous, query) =>
      query?.queryKey.slice(0, 4).join() === queryKey.slice(0, 4).join() ? previous : undefined,
  });
}

/** Where the Reader was left: versions, parallel on or off, and the place. */
export function useReadingState() {
  const api = useApi();
  return useQuery({
    queryKey: keys.reading,
    queryFn: () => api.getReadingState(),
    staleTime: Infinity,
  });
}

/** Remember the reading state. The screen does not wait for the file to be written. */
export function useRememberReading() {
  const api = useApi();
  const qc = useQueryClient();
  const mutation = useMutation({
    scope: { id: "reading" },
    mutationFn: (next: ReadingState) => api.setReadingState(next),
    onSuccess: (saved) => qc.setQueryData(keys.reading, saved),
  });
  const { mutate } = mutation; // stable between renders, so effects that call it do not loop
  return mutate;
}

export function samePlace(a: Place | null | undefined, b: Place | null | undefined): boolean {
  return (
    !!a &&
    !!b &&
    a.book === b.book &&
    a.chapter === b.chapter &&
    a.verse === b.verse &&
    a.verseEnd === b.verseEnd
  );
}

export function useAppInfo() {
  const api = useApi();
  return useQuery({ queryKey: keys.appInfo, queryFn: () => api.appInfo(), staleTime: Infinity });
}

export interface InstallState {
  running: boolean;
  progress: InstallProgress | null;
  error: AppError | null;
}

/** Follows the installation of the included modules on first start. */
export function useInstallState(): InstallState {
  const api = useApi();
  const qc = useQueryClient();
  const [state, setState] = useState<InstallState>({ running: false, progress: null, error: null });
  useEffect(() => {
    let stopped = false;
    const stops: Array<() => void> = [];
    // The installation may have started before this window was listening.
    api.installStatus().then((s) => {
      if (stopped) return;
      setState((now) =>
        now.running ? now : { running: s.running, progress: s.progress, error: s.error },
      );
      qc.invalidateQueries({ queryKey: keys.modules });
    });
    api
      .onInstallProgress((progress) => {
        setState({ running: true, progress, error: null });
        qc.invalidateQueries({ queryKey: keys.modules });
      })
      .then((stop) => (stopped ? stop() : stops.push(stop)));
    api
      .onInstallDone((error) => {
        setState({ running: false, progress: null, error });
        qc.invalidateQueries({ queryKey: keys.modules });
      })
      .then((stop) => (stopped ? stop() : stops.push(stop)));
    return () => {
      stopped = true;
      for (const stop of stops) stop();
    };
  }, [api, qc]);
  return state;
}
