import { type FocusEvent, useEffect, useRef } from "react";

/**
 * A button that starts something is often replaced by what it started (a progress bar, a chip), and
 * the browser then drops the focus on the page. This puts it on the region the button was in, so
 * that the keyboard carries on from there. Spread the result on the element around that region.
 */
export function useKeepFocus() {
  const ref = useRef<HTMLDivElement>(null);
  const last = useRef<Element | null>(null);
  useEffect(() => {
    if (last.current && !last.current.isConnected && document.activeElement === document.body) {
      last.current = null;
      ref.current?.focus({ preventScroll: true });
    }
  });
  return {
    ref,
    tabIndex: -1,
    onFocus: (event: FocusEvent) => {
      // A dialog is elsewhere in the page: its buttons are not part of the region.
      if (ref.current?.contains(event.target)) last.current = event.target;
    },
  };
}
