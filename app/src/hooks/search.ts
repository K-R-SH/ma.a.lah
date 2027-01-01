import { useInfiniteQuery, useQueries, useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect } from "react";
import { keys } from "@/hooks/queries";
import type { RelatedBy } from "@/ipc/api";
import { useApi } from "@/ipc/context";
import type { Scope, SearchQuery, WordLanguage } from "@/ipc/types";

export const PAGE = 25;
/** How often to ask again while an index is being built. */
const BUILDING_MS = 700;

/**
 * One page of a search. While the Bible's index is being built the answer says how far it got,
 * and it is asked again until the results are there.
 */
export function useSearch(query: SearchQuery | null, page: number) {
  const api = useApi();
  return useQuery({
    queryKey: [...keys.results(query), page],
    queryFn: () => api.search(query as SearchQuery, (page - 1) * PAGE, PAGE),
    enabled: query !== null,
    // Another page of the same search: keep this one up until it is there.
    placeholderData: (previous, last) =>
      JSON.stringify(last?.queryKey[2]) === JSON.stringify(query) ? previous : undefined,
    // Not after a failed build, which stays failed until the person asks to try again.
    refetchInterval: (q) =>
      !q.state.error && q.state.data && q.state.data.building.length > 0 ? BUILDING_MS : false,
    staleTime: 60_000,
    retry: false,
  });
}

/** How many verses the word panel adds at a time. */
export const VERSES_PAGE = 20;

/**
 * The verses of a Bible that have a Strong's number, in Bible order, a page more each time it is
 * asked. Like `useSearch`, it waits for the index.
 */
export function useNumberVerses(module: string, number: string) {
  const api = useApi();
  const query: SearchQuery = {
    modules: [module],
    mode: "strongs",
    text: number,
    scope: { kind: "all" },
    sort: "bible",
    forms: false,
    match: "all",
  };
  return useInfiniteQuery({
    queryKey: [...keys.results(query), "verses"],
    queryFn: ({ pageParam }) => api.search(query, pageParam, VERSES_PAGE),
    initialPageParam: 0,
    getNextPageParam: (last, pages) => {
      const next = pages.length * VERSES_PAGE;
      return next < last.total ? next : undefined;
    },
    refetchInterval: (q) =>
      !q.state.error && q.state.data?.pages[0]?.building.length ? BUILDING_MS : false,
    staleTime: 60_000,
    retry: false,
  });
}

/** The topics and headings for the words; asked again while headings are still being indexed. */
export function useSubjects(query: { modules: string[]; text: string; scope: Scope } | null) {
  const api = useApi();
  const { modules = [], text = "", scope = { kind: "all" } as const } = query ?? {};
  return useQuery({
    queryKey: keys.subjects(modules, text, scope),
    queryFn: () => api.searchSubjects(modules, text, scope),
    enabled: query !== null,
    refetchInterval: (q) =>
      !q.state.error && q.state.data && q.state.data.building.length > 0 ? BUILDING_MS : false,
    staleTime: 60_000,
    retry: false,
  });
}

/** One page of the verses of an opened subheading. */
export function useSubjectVerses(modules: string[], id: number, scope: Scope, page: number) {
  const api = useApi();
  return useQuery({
    queryKey: keys.subjectVerses(modules, id, scope, page),
    queryFn: () => api.getSubjectVerses(modules, id, scope, (page - 1) * PAGE, PAGE),
    placeholderData: (previous) => previous,
    staleTime: 60_000,
    retry: false,
  });
}

/** Where the index of each Bible stands. */
export function useIndexStatuses(modules: readonly string[]) {
  const api = useApi();
  const results = useQueries({
    queries: modules.map((module) => ({
      queryKey: keys.index(module),
      queryFn: () => api.indexStatus(module),
      refetchInterval: (q: { state: { data?: { state: string } | undefined } }) =>
        q.state.data?.state === "building" ? BUILDING_MS : false,
      retry: false,
    })),
  });
  return new Map(modules.map((module, i) => [module, results[i]?.data]));
}

/** Ask again for everything read from an index when a build ends. */
export function useFollowIndexes() {
  const api = useApi();
  const qc = useQueryClient();
  useEffect(() => {
    let stopped = false;
    let stop: (() => void) | undefined;
    api
      .onIndexEvent((e) => {
        if (e.kind === "done") qc.invalidateQueries({ queryKey: keys.found });
      })
      .then((s) => {
        if (stopped) s();
        else stop = s;
      });
    return () => {
      stopped = true;
      stop?.();
    };
  }, [api, qc]);
}

/** The words of a verse. Without an index they come at once, and their counts when it is built. */
export function useVerseWords(
  at: { module: string; book: string; chapter: number; verse: number } | null,
) {
  const api = useApi();
  const { module = "", book = "", chapter = 0, verse = 0 } = at ?? {};
  return useQuery({
    queryKey: keys.verseWords(module, { book, chapter, verse }),
    queryFn: () => api.getVerseWords(module, { book, chapter, verse }),
    enabled: at !== null,
    refetchInterval: (q) => (q.state.data?.state === "building" ? BUILDING_MS : false),
    staleTime: 60_000,
    retry: false,
  });
}

/** The verses related to a verse, all of them. By vocabulary it waits for the index. */
export function useRelatedVerses(
  module: string,
  place: { book: string; chapter: number; verse: number },
  by: RelatedBy,
) {
  const api = useApi();
  return useQuery({
    queryKey: keys.related(module, place, by),
    queryFn: () => api.getRelatedVerses(module, place, by),
    refetchInterval: (q) =>
      !q.state.error && q.state.data && q.state.data.building.length > 0 ? BUILDING_MS : false,
    staleTime: 60_000,
    retry: false,
  });
}

/** In how many verses of a Bible a number stands. Waits for the index, which it queues. */
export function useCountStrongs(module: string, number: string | null) {
  const api = useApi();
  return useQuery({
    queryKey: keys.count(module, number ?? ""),
    queryFn: () => api.countStrongs(module, number ?? ""),
    enabled: !!number && !!module,
    refetchInterval: (q) => (q.state.data?.state === "building" ? BUILDING_MS : false),
    staleTime: 60_000,
    retry: false,
  });
}

/** The words that match what was typed in a word search. */
export function useSuggestions(
  text: string,
  language: WordLanguage,
  module: string,
  limit: number,
) {
  const api = useApi();
  return useQuery({
    queryKey: keys.words(text, language, module, limit),
    queryFn: () => api.suggestWords(text, language, module, limit),
    enabled: !!text,
    // The list stays up while the next letters are looked up; nothing typed has no list.
    placeholderData: (previous) => (text ? previous : undefined),
    staleTime: 60_000,
    retry: false,
  });
}

/** The word a word search is of. */
export function useWord(number: string | null, gloss: string | null, module: string) {
  const api = useApi();
  return useQuery({
    queryKey: keys.word(number ?? "", gloss, module),
    queryFn: () => api.getWord(number ?? "", gloss, module),
    enabled: !!number,
    // The card stays, and keeps the focus in it, while another word is looked up.
    placeholderData: (previous) => (number ? previous : undefined),
    staleTime: 60_000,
    retry: false,
  });
}

/** How a typed range reads in the first of the Bibles that has it, or why none does. */
export function useReadRange(modules: string[], text: string) {
  const api = useApi();
  return useQuery({
    queryKey: keys.range(modules.join(), text),
    queryFn: async () => {
      let refused: unknown;
      for (const module of modules) {
        try {
          return await api.readSearchRange(module, text);
        } catch (error) {
          refused ??= error;
        }
      }
      throw refused;
    },
    enabled: modules.length > 0 && !!text,
    staleTime: 60_000,
    retry: false,
  });
}

/**
 * The place that typed text names, when it reads as a reference with a number (`John 3:16`).
 * A bare book name is left as a word to search for: "job" and "mark" are words too.
 */
export function useTypedReference(module: string, text: string) {
  const api = useApi();
  const typed = text.trim();
  return useQuery({
    queryKey: ["found", "reference", module, typed],
    queryFn: () => api.resolveReference(module, typed),
    enabled: !!module && /\p{L}\.?\s*\d/u.test(typed),
    staleTime: 60_000,
    retry: false,
  });
}
