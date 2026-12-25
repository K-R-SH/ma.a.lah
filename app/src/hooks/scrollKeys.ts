import { type RefObject, useEffect } from "react";

const LINE = 40;
/** How much of the window one page moves; the rest stays in view. */
const PAGE = 0.9;

/**
 * The screens scroll inside `<main>`, not the window, so the scroll keys do nothing until
 * something in there has the keyboard. While nothing has it, scroll `<main>` for them. Focus is
 * not moved: Tab still starts at the navigation.
 */
export function useScrollKeys(main: RefObject<HTMLElement | null>) {
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const box = main.current;
      if (!box || e.target !== document.body) return;
      if (e.defaultPrevented || e.altKey || e.ctrlKey || e.metaKey) return;
      // Shift with an arrow, Home or End grows a text selection.
      if (e.shiftKey && e.key !== " ") return;
      const page = box.clientHeight * PAGE;
      const by: Record<string, number> = {
        ArrowDown: LINE,
        ArrowUp: -LINE,
        PageDown: page,
        PageUp: -page,
        " ": e.shiftKey ? -page : page,
        Home: -box.scrollHeight,
        End: box.scrollHeight,
      };
      const top = by[e.key];
      if (top === undefined) return;
      e.preventDefault();
      box.scrollBy({ top });
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [main]);
}
