import type { Api } from "./api";
import { createFakeApi } from "./fake";
import { tauriApi } from "./tauri";

/** Inside the Tauri window the real commands; in a plain browser (pnpm dev) an in-memory fake. */
export function defaultApi(): Api {
  const inTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
  return inTauri ? tauriApi : createFakeApi({ delay: 120 });
}
