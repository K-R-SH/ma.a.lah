import { type RefObject, useEffect } from "react";

/**
 * Keep the grips of the pane handles in the middle of the part of the lines that can be seen: the
 * lines start under the top bar and run past the bottom of the window. Sets `--grip`, the distance
 * from the top of the grid, on the grid.
 */
export function useCentredGrips(wrap: RefObject<HTMLElement | null>) {
  useEffect(() => {
    const grid = wrap.current;
    if (!grid) return;
    const main = grid.closest("main");
    const place = () => {
      const box = grid.getBoundingClientRect();
      const view = main?.getBoundingClientRect();
      const bar = main?.querySelector("header")?.getBoundingClientRect();
      const top = Math.max(box.top, bar?.bottom ?? view?.top ?? 0);
      const bottom = Math.min(box.bottom, view?.bottom ?? window.innerHeight);
      grid.style.setProperty("--grip", `${(top + bottom) / 2 - box.top}px`);
    };
    place();
    // Scroll events do not bubble: hear them on the way down, whichever box scrolls.
    document.addEventListener("scroll", place, { capture: true, passive: true });
    const sizes = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(place);
    sizes?.observe(grid);
    if (main) sizes?.observe(main);
    return () => {
      document.removeEventListener("scroll", place, { capture: true });
      sizes?.disconnect();
    };
  }, [wrap]);
}
