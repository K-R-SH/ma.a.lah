import { type Api, IpcError } from "./api";
import type {
  AppInfo,
  ErrorCode,
  ImportProgress,
  ImportReport,
  ModuleSummary,
  Settings,
} from "./types";

export const defaultSettings: Settings = {
  theme: "system",
  textSize: 19,
  redLetters: true,
  verseNumbers: true,
  studyMarks: false,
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

export interface FakeOptions {
  settings?: Partial<Settings>;
  modules?: ModuleSummary[];
  /** Milliseconds each call takes, to see loading states in the browser. */
  delay?: number;
  /** Make the next setSettings call fail with this message. */
  failSave?: string;
}

/** An in-memory Api for tests and for running the UI in a plain browser. */
export function createFakeApi(options: FakeOptions = {}): Api & {
  saved: Settings[];
  state: { settings: Settings; modules: ModuleSummary[]; importNext: FakeImport; asked: string[] };
} {
  const state = {
    settings: { ...defaultSettings, ...options.settings },
    modules: withRules(options.modules ?? sampleModules()),
    importNext: {} as FakeImport,
    asked: [] as string[],
  };
  const importListeners = new Set<(p: ImportProgress) => void>();
  const saved: Settings[] = [];
  const wait = () =>
    options.delay ? new Promise((r) => setTimeout(r, options.delay)) : Promise.resolve();
  const info: AppInfo = { name: "ma.a.lah", version: "0.0.1", libraryPath: "(in memory)" };
  return {
    saved,
    state,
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
