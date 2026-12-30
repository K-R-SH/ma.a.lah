import { useEffect, useRef } from "react";

/**
 * A button that starts something is often replaced by what it started (a progress bar, a chip), and
 * the browser then drops the focus on the page. This puts it on the region the button was in, so
 * that the keyboard carries on from there. Spread the result on the element around that region.
 */
export function useKeepFocus() {
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const region = ref.current;
    if (!region) return;
    let last: Element | null = null;
    const focused = ({ target }: FocusEvent) => {
      if (!(target instanceof Element)) return;
      // A dialog, even one inside the region, gives the focus back to what opened it: going into
      // one changes nothing.
      if (target.closest('[role="dialog"]')) return;
      last = region.contains(target) ? target : null;
    };
    // The page is watched, not this component: what goes away may be drawn by one inside it.
    const observer = new MutationObserver(() => {
      if (!last || last.isConnected || document.activeElement !== document.body) return;
      last = null;
      region.focus({ preventScroll: true });
    });
    document.addEventListener("focusin", focused);
    observer.observe(document.body, { childList: true, subtree: true });
    return () => {
      document.removeEventListener("focusin", focused);
      observer.disconnect();
    };
  }, []);
  return { ref, tabIndex: -1 };
}
