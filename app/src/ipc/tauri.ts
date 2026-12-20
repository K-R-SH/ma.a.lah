import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { type Api, toIpcError } from "./api";
import type {
  AppError,
  AppInfo,
  ImportProgress,
  ImportReport,
  InstallProgress,
  InstallStatus,
  ModuleSummary,
  Settings,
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
  appInfo: () => call<AppInfo>("app_info"),
  installStatus: () => call<InstallStatus>("install_status"),
  onInstallProgress: (listener) =>
    listen<InstallProgress>("install-progress", (e) => listener(e.payload)),
  onInstallDone: (listener) =>
    listen<AppError | null>("install-done", (e) => listener(e.payload ?? null)),
};
