import { type RefObject, useLayoutEffect, useState, useSyncExternalStore } from "react";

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

/**
 * The width of an element, kept up to date as the window changes. Without layout (a test, or a
 * browser too old to tell) it is `fallback`, so a screen still draws all that it was asked to.
 */
export function useElementWidth(ref: RefObject<HTMLElement | null>, fallback = 1200): number {
  const [width, setWidth] = useState(0);
  useLayoutEffect(() => {
    const el = ref.current;
    if (!el) return;
    const measure = () => setWidth(el.getBoundingClientRect().width);
    measure();
    if (typeof ResizeObserver === "undefined") return;
    const watcher = new ResizeObserver(measure);
    watcher.observe(el);
    return () => watcher.disconnect();
  }, [ref]);
  return width > 0 ? width : fallback;
}
