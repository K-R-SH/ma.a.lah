import { useEffect, useRef, useState } from "react";
import { samePlace, useReadingState, useRememberReading } from "@/hooks/queries";
import type { Place } from "@/ipc/types";

const MAX_VERSIONS = 4;

/** How long the marked verses stay marked, unless the person prefers no motion. */
export const MARK_MS = 2500;

export const prefersReducedMotion = () =>
  window.matchMedia("(prefers-reduced-motion: reduce)").matches;

/** Remember where the person is, once the chapter has opened. */
export function useRememberPlace(
  module: string,
  place: Place,
  opened: boolean,
  also: readonly string[],
  /** Where Parallel is not offered (a phone): leave the remembered choice of Parallel as it is. */
  keepParallel = false,
) {
  const reading = useReadingState().data;
  const remember = useRememberReading();
  useEffect(() => {
    if (!opened || !reading) return;
    // The versions side by side are the ones in the address; with none, the choice is kept for
    // the next time Parallel is turned on.
    const shown = also.length > 0;
    const parallel = keepParallel ? reading.parallel : shown;
    // What was last side by side is kept apart from what is read: reading one version after
    // another is not a choice to compare them. (A file from before this has it in `modules`.)
    const kept = reading.compared.length > 1 ? reading.compared : reading.modules;
    const compared = shown ? [module, ...also] : kept;
    // Its partners: the others, or all but the first when the one read is not among them.
    const partners = compared.includes(module)
      ? compared.filter((m) => m !== module)
      : compared.slice(1);
    const modules = [module, ...partners.slice(0, MAX_VERSIONS - 1)];
    if (
      reading.parallel === parallel &&
      samePlace(reading.place, place) &&
      reading.modules.length === modules.length &&
      reading.modules.every((m, i) => m === modules[i]) &&
      reading.compared.join() === compared.join()
    )
      return;
    remember({ modules, compared, parallel, place });
  }, [opened, reading, module, place, remember, also, keepParallel]);
}

/**
 * Bring the verse into view and mark it for a short time; a chapter opens at its top. Returns
 * whether the mark has faded (with reduced motion it never does).
 */
export function useShowVerse(opened: boolean, range: { from: number; to: number } | null) {
  const top = useRef<HTMLDivElement>(null);
  const [faded, setFaded] = useState(false);
  const from = range?.from;
  useEffect(() => {
    if (!opened) return;
    setFaded(false);
    const reduced = prefersReducedMotion();
    // A frame later: Parallel draws its panes again once it has measured its width, which in a
    // narrow window moves the verse after this effect has run.
    const frame = requestAnimationFrame(() => {
      const target = from ? document.getElementById(`v${from}`) : top.current;
      target?.scrollIntoView?.({
        block: from ? "center" : "start",
        behavior: reduced ? "auto" : "smooth",
      });
    });
    const timer = from && !reduced ? setTimeout(() => setFaded(true), MARK_MS) : undefined;
    return () => {
      cancelAnimationFrame(frame);
      clearTimeout(timer);
    };
  }, [opened, from]);
  return { top, faded };
}

/** Alt+Left and Alt+Right turn the page. */
export function useTurnPages(
  chapter: { previous: Place | null; next: Place | null } | undefined,
  active: boolean,
  go: (to: Place) => void,
) {
  useEffect(() => {
    if (!chapter || !active) return;
    const onKey = (e: KeyboardEvent) => {
      if (!e.altKey) return;
      const to =
        e.key === "ArrowLeft" ? chapter.previous : e.key === "ArrowRight" ? chapter.next : null;
      if (!to) return;
      e.preventDefault();
      go(to);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [chapter, active, go]);
}
