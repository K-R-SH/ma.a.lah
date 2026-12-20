import type {
  AppError,
  AppInfo,
  ErrorCode,
  ImportProgress,
  ImportReport,
  InstallProgress,
  InstallStatus,
  ModuleSummary,
  Settings,
} from "./types";

export type ImportSource = "zip" | "folder";

/** Everything the UI asks of the Rust side. Screens depend on this, never on Tauri. */
export interface Api {
  getSettings(): Promise<Settings>;
  setSettings(settings: Settings): Promise<Settings>;
  listModules(): Promise<ModuleSummary[]>;
  removeModule(id: string): Promise<void>;
  /**
   * Let the user choose a zip file or a folder (the system dialog is opened by Rust, the window
   * never names a path) and import the modules in it. Resolves to `null` when the user cancels.
   */
  importModules(kind: ImportSource): Promise<ImportReport | null>;
  /** Progress of an import. Returns a function that stops listening. */
  onImportProgress(listener: (p: ImportProgress) => void): Promise<() => void>;
  appInfo(): Promise<AppInfo>;
  /** Where the first-start installation stands, for a window that opens after it began. */
  installStatus(): Promise<InstallStatus>;
  /** Progress of the first-start installation. Returns a function that stops listening. */
  onInstallProgress(listener: (p: InstallProgress) => void): Promise<() => void>;
  /** Tells when the first-start installation has finished (or failed). */
  onInstallDone(listener: (error: AppError | null) => void): Promise<() => void>;
}

/** An error from the Rust side: a stable code and a message for people. */
export class IpcError extends Error {
  readonly code: ErrorCode | "unknown";
  constructor(code: ErrorCode | "unknown", message: string) {
    super(message);
    this.name = "IpcError";
    this.code = code;
  }
}

/** Turn whatever a failed call threw into an IpcError. */
export function toIpcError(e: unknown): IpcError {
  if (e instanceof IpcError) return e;
  if (e && typeof e === "object" && "code" in e && "message" in e) {
    const { code, message } = e as { code: ErrorCode; message: string };
    return new IpcError(code, String(message));
  }
  return new IpcError("unknown", typeof e === "string" ? e : "Something went wrong.");
}
