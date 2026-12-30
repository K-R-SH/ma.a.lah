import { type Api, IpcError } from "./api";
import type {
  Catalog,
  CatalogEntry,
  CatalogState,
  DownloadProgress,
  ErrorCode,
  ModuleKind,
  Repository,
} from "./types";

export interface FakeRepositoryOptions {
  /** The notice has been accepted before. */
  noticeAccepted?: boolean;
  /** Start with the list of every repository that is on saved. */
  savedLists?: boolean;
  /** No repository answers. */
  offline?: boolean;
}

/** What the next fake download does. By default it succeeds at once. */
export interface FakeDownload {
  fail?: { code: ErrorCode; message: string };
  /** Keeps the download running, half way, until it resolves. */
  hold?: Promise<void>;
}

type Offer = Omit<CatalogEntry, "state" | "installedVersion"> & {
  unusable?: Extract<CatalogState, "needs_key" | "unreadable_format">;
};

const offer = (
  id: string,
  description: string,
  version = "1.0",
  kind: ModuleKind = "bible",
  language = "en",
): Offer => ({
  id,
  description,
  kind,
  language,
  version,
  sizeBytes: 1_600_000,
  licence: "Public Domain",
});

/** Invented lists: one of everything the screen has to draw. */
const OFFERS: Record<string, Offer[]> = {
  crosswire: [
    offer("ASV", "American Standard Version"),
    offer("KJV", "King James Version", "3.1"),
    offer("YLT", "Young's Literal Translation"),
    { ...offer("Locked", "A locked translation"), unusable: "needs_key" },
    { ...offer("Old", "An older-format Bible"), unusable: "unreadable_format" },
    offer("Easton", "Easton's Bible Dictionary", "1.0", "lexicon"),
    offer("Byz", "Byzantine Greek New Testament", "1.0", "bible", "grc"),
  ],
  ebible: [offer("engWEB", "World English Bible")],
  "crosswire-beta": [offer("Beta", "A Bible still being tested")],
};

/** The versions of what the fake library starts with; the rest count as current. */
const INSTALLED_VERSIONS: Record<string, string> = { KJV: "2.9" };

const builtIn = (id: string, name: string, host: string, enabled: boolean): Repository => ({
  id,
  name,
  catalogUrl: `https://${host}/raw`,
  packageUrl: `https://${host}/zip`,
  enabled,
  builtIn: true,
});

interface Library {
  modules(): { id: string }[];
  add(id: string, description: string, kind: ModuleKind): void;
}

export function createFakeRepositories(options: FakeRepositoryOptions, library: Library) {
  const state = {
    repositories: [
      builtIn("crosswire", "CrossWire", "crosswire.org", true),
      builtIn("ebible", "eBible.org", "ebible.org", true),
      builtIn("crosswire-beta", "CrossWire Beta", "crosswire.org", false),
    ],
    noticeAccepted: options.noticeAccepted ?? false,
    offline: options.offline ?? false,
    downloadNext: {} as FakeDownload,
    /** Every request that would have gone to the network. */
    sent: [] as string[],
  };
  const saved = new Set<string>(
    options.savedLists ? state.repositories.filter((r) => r.enabled).map((r) => r.id) : [],
  );
  const versions = new Map(Object.entries(INSTALLED_VERSIONS));
  const listeners = new Set<(p: DownloadProgress) => void>();
  let cancel: (() => void) | undefined;

  const find = (id: string) => {
    const r = state.repositories.find((x) => x.id === id);
    if (!r) throw new IpcError("invalid_repository", `There is no repository named ${id}.`);
    return r;
  };
  const request = (what: string) => {
    if (!state.noticeAccepted)
      throw new IpcError(
        "notice_required",
        "Nothing is downloaded before the notice about it has been accepted.",
      );
    state.sent.push(what);
    if (state.offline)
      throw new IpcError("repository_unreachable", "The repository cannot be reached.");
  };
  const catalog = (id: string): Catalog => {
    const installed = new Set(library.modules().map((m) => m.id));
    return {
      repository: id,
      fetchedAt: Date.UTC(2026, 11, 26) / 1000,
      refreshError: null,
      entries: (OFFERS[id] ?? []).map(({ unusable, ...entry }) => {
        const have = versions.get(entry.id) ?? entry.version;
        const state: CatalogState = !installed.has(entry.id)
          ? (unusable ?? "not_installed")
          : have === entry.version
            ? "installed"
            : "update_available";
        return { ...entry, state, installedVersion: state === "update_available" ? have : null };
      }),
    };
  };

  const api = {
    async listRepositories() {
      return {
        repositories: state.repositories.map((r) => ({ ...r })),
        noticeAccepted: state.noticeAccepted,
      };
    },
    async acceptNetworkNotice() {
      state.noticeAccepted = true;
    },
    async addRepository(name, catalogUrl, packageUrl) {
      if (!name.trim()) throw new IpcError("invalid_repository", "Give the repository a name.");
      if (![catalogUrl, packageUrl].every((u) => u.startsWith("https://")))
        throw new IpcError("invalid_repository", "Only addresses that start with https://.");
      const added: Repository = {
        id: `added-${state.repositories.length}`,
        name: name.trim(),
        catalogUrl,
        packageUrl,
        enabled: true,
        builtIn: false,
      };
      state.repositories.push(added);
      return { ...added };
    },
    async setRepositoryEnabled(id, enabled) {
      find(id).enabled = enabled;
    },
    async removeRepository(id) {
      find(id);
      state.repositories = state.repositories.filter((r) => r.id !== id);
      saved.delete(id);
    },
    async getCatalog(repository, refresh) {
      find(repository);
      if (!refresh && saved.has(repository)) return catalog(repository);
      try {
        request(`list ${repository}`);
      } catch (e) {
        if (!saved.has(repository) || !(e instanceof IpcError)) throw e;
        return {
          ...catalog(repository),
          refreshError: { code: "repository_unreachable", message: e.message },
        };
      }
      saved.add(repository);
      return catalog(repository);
    },
    async getSavedCatalog(repository) {
      find(repository);
      return saved.has(repository) ? catalog(repository) : null;
    },
    async downloadModule(repository, id) {
      const next = state.downloadNext;
      state.downloadNext = {};
      request(`${repository}/${id}`);
      const found = OFFERS[repository]?.find((o) => o.id === id);
      if (!found) throw new IpcError("module_not_found", `${id} is not in this repository.`);
      const tell = (received: number) => {
        for (const l of listeners) l({ module: id, received, total: 100 });
      };
      tell(42);
      if (next.hold) {
        const cancelled = new Promise<never>((_, reject) => {
          cancel = () => reject(new IpcError("download_cancelled", "The download was cancelled."));
        });
        await Promise.race([next.hold, cancelled]);
      }
      if (next.fail) throw new IpcError(next.fail.code, next.fail.message);
      tell(100);
      versions.set(id, found.version);
      library.add(id, found.description, found.kind);
    },
    async cancelDownload() {
      cancel?.();
    },
    async onDownloadProgress(listener) {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
  } satisfies Partial<Api>;

  return { api, state };
}
