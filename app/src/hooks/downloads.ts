import {
  useMutation,
  useMutationState,
  useQueries,
  useQuery,
  useQueryClient,
} from "@tanstack/react-query";
import { useEffect, useState } from "react";
import { toaster } from "@/components/ds/Toaster";
import { toIpcError } from "@/ipc/api";
import { useApi } from "@/ipc/context";
import type { Catalog, DownloadProgress, Repository } from "@/ipc/types";
import { keys } from "./queries";

export function useRepositories() {
  const api = useApi();
  return useQuery({ queryKey: keys.repositories, queryFn: () => api.listRepositories() });
}

/** The saved list of each repository. Sends nothing. */
export function useSavedCatalogs(repositories: readonly Repository[]) {
  const api = useApi();
  return useQueries({
    queries: repositories.map((r) => ({
      queryKey: keys.catalog(r.id),
      queryFn: () => api.getSavedCatalog(r.id),
      staleTime: Infinity,
    })),
    combine: (results) => ({
      catalogs: results.map((r) => r.data).filter((c): c is Catalog => !!c),
      pending: results.some((r) => r.isPending),
    }),
  });
}

/** A repository whose list could not be had at all. */
export interface Unreached {
  id: string;
  message: string;
}

/** Fetch the lists of repositories from the network. Requests may overlap. */
export function useRefreshCatalogs() {
  const api = useApi();
  const qc = useQueryClient();
  const [batches, setBatches] = useState<string[][]>([]);
  const [unreached, setUnreached] = useState<Unreached[]>([]);
  const refresh = async (ids: string[]) => {
    setBatches((now) => [...now, ids]);
    setUnreached((now) => now.filter((u) => !ids.includes(u.id)));
    await Promise.all(
      ids.map(async (id) => {
        try {
          qc.setQueryData(keys.catalog(id), await api.getCatalog(id, true));
        } catch (e) {
          const failed = { id, message: toIpcError(e).message };
          setUnreached((now) => [...now.filter((u) => u.id !== id), failed]);
        }
      }),
    );
    setBatches((now) => now.filter((batch) => batch !== ids));
  };
  return {
    refresh,
    /** The ids being asked, while they are. */
    asking: [...new Set(batches.flat())],
    unreached,
  };
}

export interface Wanted {
  repository: string;
  id: string;
  name: string;
  update: boolean;
}

const DOWNLOAD = ["download"] as const;

/**
 * The one download. It goes on when the screen is left, and the screen finds it again when it is
 * opened: what was asked for and how it ended are kept with the query client.
 */
export function useDownload() {
  const api = useApi();
  const qc = useQueryClient();
  const [progress, setProgress] = useState<DownloadProgress | null>(null);
  const mutation = useMutation({
    mutationKey: DOWNLOAD,
    mutationFn: (w: Wanted) => api.downloadModule(w.repository, w.id),
    onMutate: () => setProgress(null),
    onSuccess: (_, w) => {
      toaster.create({ type: "success", title: `${w.update ? "Updated" : "Added"} ${w.name}` });
    },
    onSettled: () => {
      qc.invalidateQueries({ queryKey: keys.modules });
      qc.invalidateQueries({ queryKey: keys.catalogs });
      for (const queryKey of [keys.reading, ["chapter"], ["parallel"], ["interlinear"], ["books"]])
        qc.removeQueries({ queryKey });
      qc.invalidateQueries({ queryKey: keys.study });
      qc.invalidateQueries({ queryKey: keys.found });
    },
  });
  const all = useMutationState({
    filters: { mutationKey: DOWNLOAD },
    select: (m) => ({
      status: m.state.status,
      wanted: m.state.variables as Wanted,
      error: m.state.error,
    }),
  });
  const last = all.at(-1);
  useEffect(() => {
    let stopped = false;
    let stop: (() => void) | undefined;
    api.onDownloadProgress(setProgress).then((s) => {
      if (stopped) s();
      else stop = s;
    });
    return () => {
      stopped = true;
      stop?.();
    };
  }, [api]);
  const running = last?.status === "pending" ? last.wanted : null;
  const error = last?.status === "error" ? toIpcError(last.error) : null;
  return {
    running,
    percent:
      running && progress?.module === running.id && progress.total
        ? (progress.received / progress.total) * 100
        : undefined,
    failed: error && error.code !== "download_cancelled" && last ? { ...last.wanted, error } : null,
    start: (w: Wanted) => mutation.mutate(w),
    cancel: () => api.cancelDownload(),
    dismiss: () => {
      const cache = qc.getMutationCache();
      for (const m of cache.findAll({ mutationKey: DOWNLOAD }))
        if (m.state.status !== "pending") cache.remove(m);
    },
  };
}
