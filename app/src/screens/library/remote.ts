import { useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import {
  useDownload,
  useRefreshCatalogs,
  useRepositories,
  useSavedCatalogs,
  type Wanted,
} from "@/hooks/downloads";
import { keys } from "@/hooks/queries";
import { useApi } from "@/ipc/context";
import type { CatalogEntry, Repository } from "@/ipc/types";

/** A newer version that a repository offers for an installed module. */
export interface Update {
  repository: Repository;
  entry: CatalogEntry;
}

/**
 * Everything the Library does with repositories. What needs the network waits until the user has
 * accepted the notice about it.
 */
export function useRemote() {
  const api = useApi();
  const qc = useQueryClient();
  const list = useRepositories();
  const all = list.data?.repositories ?? [];
  const enabled = all.filter((r) => r.enabled);
  const saved = useSavedCatalogs(enabled);
  const lists = useRefreshCatalogs();
  const download = useDownload();
  const [waiting, setWaiting] = useState<{ go: () => void } | null>(null);
  const accepted = !!list.data?.noticeAccepted;
  const online = (go: () => void) => {
    if (accepted) go();
    else setWaiting({ go });
  };
  const changed = () => qc.invalidateQueries({ queryKey: keys.repositories });

  // Each repository offers only the updates that are its to make.
  const updates = new Map<string, Update>();
  for (const repository of enabled)
    for (const entry of saved.catalogs.find((c) => c.repository === repository.id)?.entries ?? [])
      if (entry.state === "update_available" && !updates.has(entry.id))
        updates.set(entry.id, { repository, entry });

  return {
    all,
    enabled,
    saved,
    lists,
    download,
    updates,
    loading: list.isPending || saved.pending,
    waiting: !!waiting,
    decline: () => setWaiting(null),
    accept: async () => {
      const next = waiting;
      setWaiting(null);
      await api.acceptNetworkNotice();
      await changed();
      next?.go();
    },
    refresh: (ids: string[]) => online(() => lists.refresh(ids)),
    start: (wanted: Wanted) => online(() => download.start(wanted)),
    enable: async (r: Repository, on: boolean) => {
      await api.setRepositoryEnabled(r.id, on);
      await changed();
      // Turned on and never asked: ask, if the user has agreed to the network.
      if (on && accepted && !(await api.getSavedCatalog(r.id))) lists.refresh([r.id]);
    },
    remove: async (r: Repository) => {
      await api.removeRepository(r.id);
      qc.removeQueries({ queryKey: keys.catalog(r.id) });
      await changed();
    },
    add: async (name: string, catalogUrl: string, packageUrl: string) => {
      const added = await api.addRepository(name, catalogUrl, packageUrl);
      await changed();
      if (accepted) lists.refresh([added.id]);
    },
  };
}
