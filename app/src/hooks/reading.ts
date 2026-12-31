import { useQueryClient } from "@tanstack/react-query";
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { useLocation, useNavigationType } from "react-router-dom";
import { keys, samePlace, useReadingState, useRememberReading } from "@/hooks/queries";
import { useApi } from "@/ipc/context";
import type { Place, ReadingView } from "@/ipc/types";
import type { Look } from "@/lib/place";

const MAX_VERSIONS = 6;

/** How long the marked verses stay marked, unless the person prefers no motion. */
export const MARK_MS = 2500;

export const prefersReducedMotion = () =>
  window.matchMedia("(prefers-reduced-motion: reduce)").matches;

/**
 * The layout to remember. The interlinear view stands alone too; left for the normal view, it is
 * not kept.
 */
function layoutToKeep(
  kept: ReadingView,
  shown: boolean,
  phone: boolean,
  look: Look | undefined,
): ReadingView {
  if (look && (shown || look.view === "interlinear")) return look.view;
  return !phone && kept === "interlinear" ? "normal" : kept;
}

/** How long a chapter must stay open to count as a place visited. */
const VISIT_MS = 2000;

/** Keep the chapter among the recent places, once the person has stayed on it. */
function useRecordPlace(module: string, { book, chapter }: Place, opened: boolean) {
  const api = useApi();
  const client = useQueryClient();
  useEffect(() => {
    if (!opened) return;
    const timer = setTimeout(async () => {
      try {
        await api.recordPlace(module, { book, chapter });
        await client.invalidateQueries({ queryKey: keys.recent });
      } catch {
        // A list of recent places is not worth a message over the text being read.
      }
    }, VISIT_MS);
    return () => clearTimeout(timer);
  }, [api, client, module, book, chapter, opened]);
}

/** Remember where the person is, once the chapter has opened. */
export function useRememberPlace(
  module: string,
  place: Place,
  opened: boolean,
  also: readonly string[],
  /** Where Parallel is not offered (a phone): leave the remembered choice of Parallel as it is. */
  keepParallel = false,
  /** The layout of the versions on show; it is kept as it was while none are side by side. */
  look?: Look,
) {
  const reading = useReadingState().data;
  const remember = useRememberReading();
  useRecordPlace(module, place, opened);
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
    const view = layoutToKeep(reading.view, shown, keepParallel, look);
    const differences = shown && look ? look.differences : reading.differences;
    if (
      reading.view === view &&
      reading.differences === differences &&
      reading.parallel === parallel &&
      samePlace(reading.place, place) &&
      reading.modules.length === modules.length &&
      reading.modules.every((m, i) => m === modules[i]) &&
      reading.compared.join() === compared.join()
    )
      return;
    remember({ modules, compared, parallel, place, view, differences });
  }, [opened, reading, module, place, remember, also, keepParallel, look]);
}

/** A place the page was scrolled to, and the chapter it belongs to. */
interface Kept {
  at: string;
  top: number;
}

/** For each scrolling area: the last such place, and one for each step of the history. */
const scrolled = new WeakMap<Element, { last: Kept; steps: Map<string, Kept> }>();

/**
 * Where to scroll to when the person is coming back, not asking for a place: Read in the
 * navigation returns to where they last were, and Back to where that step was left.
 */
function useKeptScroll() {
  const { state, key } = useLocation();
  const type = useNavigationType();
  const resume = (state as { resume?: boolean } | null)?.resume === true;
  const step = useRef(key);
  step.current = key;
  // Back from one step to another of the same chapter changes nothing else, so it is named here.
  const back = type === "POP" ? key : null;
  return useMemo(
    () => ({
      find(area: Element, at: string): number | null {
        const kept = scrolled.get(area);
        // Back goes to its own step, also when that step was first reached by resuming.
        const found = back ? kept?.steps.get(back) : resume ? kept?.last : undefined;
        return found?.at === at ? found.top : null;
      },
      keep(area: Element, at: string) {
        const last = { at, top: area.scrollTop };
        const steps = scrolled.get(area)?.steps ?? new Map<string, Kept>();
        steps.set(step.current, last);
        scrolled.set(area, { last, steps });
      },
    }),
    [resume, back],
  );
}

/**
 * Bring the verse into view and mark it for a short time; a chapter opens at its top. Coming back
 * to the chapter that was open (`at` names it) returns to where it was scrolled to instead.
 * Returns whether the mark has faded (with reduced motion it never does).
 */
export function useShowVerse(
  opened: boolean,
  range: { from: number; to: number } | null,
  at: string,
) {
  const top = useRef<HTMLDivElement>(null);
  const kept = useKeptScroll();
  const type = useNavigationType();
  const shown = useRef("");
  const [faded, setFaded] = useState(false);
  const from = range?.from;
  useLayoutEffect(() => {
    if (!opened) return;
    const reduced = prefersReducedMotion();
    const area = top.current?.closest("main") ?? null;
    // A view or a mark that changes the address in place asks for no verse: the page stays.
    const stay = type === "REPLACE" && shown.current === `${at} ${from}`;
    const resume = area ? kept.find(area, at) : null;
    if (!stay) setFaded(resume !== null && !reduced);
    const keep = () => area && kept.keep(area, at);
    let left = false;
    // A frame later: Parallel draws its panes again once it has measured its width, which in a
    // narrow window moves the verse after this effect has run.
    const frame = requestAnimationFrame(() => {
      if (area && resume !== null) area.scrollTop = resume;
      // Only now: before this the area still has the scroll of the screen before.
      keep();
      area?.addEventListener("scroll", keep, { passive: true });
      shown.current = `${at} ${from}`;
      if (resume !== null || stay) return;
      const show = () => {
        const target = from ? document.getElementById(`v${from}`) : top.current;
        target?.scrollIntoView?.({
          block: from ? "center" : "start",
          behavior: reduced ? "auto" : "smooth",
        });
      };
      // While the text font is still loading, rows wrap differently and a verse would move away
      // after the scroll. Reading the scroll position above laid the page out, so the fonts the
      // chapter needs have been asked for.
      if (from && document.fonts?.status === "loading") {
        document.fonts.ready.then(() => {
          if (!left) show();
        });
      } else show();
    });
    const timer =
      from && !reduced && resume === null ? setTimeout(() => setFaded(true), MARK_MS) : undefined;
    return () => {
      left = true;
      area?.removeEventListener("scroll", keep);
      cancelAnimationFrame(frame);
      clearTimeout(timer);
    };
  }, [opened, from, at, kept, type]);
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
