import { useInfiniteQuery, useQueries, useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect } from "react";
import { keys } from "@/hooks/queries";
import { useApi } from "@/ipc/context";
import type { SearchQuery } from "@/ipc/types";

export const PAGE = 100;
/** How often to ask again while an index is being built. */
const BUILDING_MS = 700;

/**
 * A search, a page at a time. While the Bible's index is being built the first page says how far
 * it got, and it is asked again until the results are there.
 */
export function useSearch(query: SearchQuery | null) {
  const api = useApi();
  return useInfiniteQuery({
    queryKey: keys.results(query),
    queryFn: ({ pageParam }) => api.search(query as SearchQuery, pageParam, PAGE),
    enabled: query !== null,
    initialPageParam: 0,
    getNextPageParam: (_last, pages) => {
      const shown = pages.reduce((n, p) => n + p.hits.length, 0);
      return shown > 0 && shown < (pages[0]?.total ?? 0) ? shown : undefined;
    },
    // Not after a failed build: asking again would start it again, over and over.
    refetchInterval: (q) =>
      !q.state.error && q.state.data?.pages[0]?.state === "building" ? BUILDING_MS : false,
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

/** How a typed range reads in a Bible. */
export function useReadRange(module: string, text: string) {
  const api = useApi();
  return useQuery({
    queryKey: keys.range(module, text),
    queryFn: () => api.readSearchRange(module, text),
    enabled: !!module && !!text,
    staleTime: 60_000,
    retry: false,
  });
}
