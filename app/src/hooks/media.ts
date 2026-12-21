import { useSyncExternalStore } from "react";

/** The width under which the app is laid out for a phone; the same limit as the tab bar's. */
export const PHONE = "(max-width: 639.98px)";

/** Follows a media query, so a screen can choose its layout in code. */
export function useMediaQuery(query: string): boolean {
  return useSyncExternalStore(
    (changed) => {
      const list = window.matchMedia(query);
      list.addEventListener("change", changed);
      return () => list.removeEventListener("change", changed);
    },
    () => window.matchMedia(query).matches,
  );
}
