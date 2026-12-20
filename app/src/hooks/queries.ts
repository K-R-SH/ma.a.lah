import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useState } from "react";
import { toIpcError } from "@/ipc/api";
import { useApi } from "@/ipc/context";
import type { AppError, InstallProgress, Settings } from "@/ipc/types";

export const keys = {
  settings: ["settings"] as const,
  modules: ["modules"] as const,
  appInfo: ["appInfo"] as const,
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
    onSettled: () => qc.invalidateQueries({ queryKey: keys.modules }),
  });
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
