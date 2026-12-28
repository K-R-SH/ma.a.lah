import { useCallback, useEffect, useMemo, useState } from "react";
import { useLocation } from "react-router-dom";
import { type Highlight, isCommon, litNumbers } from "@/components/reader/highlight";
import { WordPanel } from "@/components/reader/WordPanel";
import { findWord, type PickedWord } from "@/components/reader/words";
import { useMediaQuery } from "@/hooks/media";
import { useRelatedNumbers } from "@/hooks/queries";
import type { Place } from "@/ipc/types";

/** Under this width the word study is one column, as on a phone; from it, two. */
export const STACKED = "(max-width: 959.98px)";

interface Picked {
  word: PickedWord;
  byKeyboard: boolean;
  /** The number on show: the word's own, or one that an entry sent the person to. */
  viewing: string | null;
  /** The passage the word was tapped in, once the text has moved on from it. */
  from?: string;
}

/** What a move to another passage carries along, so that the panel stays open there. */
export interface Carried {
  study: Picked;
}

/** Which word the word study shows, and what opens and closes it. */
export function useWordStudy(studyMarks: boolean) {
  // A new chapter is a new screen: it starts with nothing open, unless a verse link brought the
  // panel with it.
  const carried = (useLocation().state as Carried | null)?.study;
  const [picked, setPicked] = useState<Picked | null>(carried ?? null);
  // Without Study marks the words are not marked, so nothing is left open for them.
  const current = studyMarks ? picked : null;
  useEffect(() => {
    if (!studyMarks) setPicked(null);
  }, [studyMarks]);
  const onPick = useCallback((word: PickedWord, byKeyboard: boolean) => {
    setPicked({ word, byKeyboard, viewing: word.strongs[0] ?? null });
  }, []);
  const onView = useCallback((viewing: string) => {
    setPicked((p) => p && { ...p, viewing });
  }, []);
  const highlight = useHighlight(current?.word.strongs, current?.viewing ?? null);
  const key = current?.word.key;
  const onClose = useCallback(() => {
    setPicked(null);
    // The person is back in the text, on the word they were studying.
    if (key) setTimeout(() => findWord(document, key)?.focus(), 0);
  }, [key]);
  return {
    word: current?.word ?? null,
    byKeyboard: current?.byKeyboard ?? false,
    from: current?.from,
    /** The panel as it is now, to take to the passage `title` is leaving. */
    carry: (title: string): Carried | undefined =>
      current
        ? {
            study: {
              ...current,
              byKeyboard: false,
              from: current.from ?? title,
              // No word of the next passage is the tapped one.
              word: { ...current.word, key: "" },
            },
          }
        : undefined,
    viewing: current?.viewing ?? null,
    onView,
    /** Study marks are on. */
    marks: studyMarks,
    /** What the text needs to draw the chosen word and to hear the person. */
    words: {
      selected: key ?? null,
      highlight,
      onPick,
      onClose,
    },
  };
}

/** Which words light up with the chosen one. It changes only when they do. */
function useHighlight(strongs: readonly string[] | undefined, viewing: string | null) {
  // Joined, so that what follows is made again only when the numbers themselves change.
  const lit = strongs ? litNumbers(strongs, viewing).join(" ") : "";
  const numbers = useMemo(() => (lit ? lit.split(" ") : []), [lit]);
  const related = useRelatedNumbers(numbers.filter((n) => !isCommon(n))).join(" ");
  return useMemo<Highlight | undefined>(
    () =>
      numbers.length > 0
        ? { numbers, similar: new Set(related ? related.split(" ") : []) }
        : undefined,
    [numbers, related],
  );
}

/** `Matt.1.21` as a place. */
function placeOf(target: string): Place {
  const [book = "", chapter, verse] = target.split(".");
  return { book, chapter: Number(chapter), verse: Number(verse) };
}

/**
 * The panel for the chosen word, if there is one. It goes last in the column of the text, which
 * it sticks to the bottom of. `title` names the passage (`John 3`).
 */
export function WordStudyPanel({
  study,
  title,
  onVerse,
}: {
  study: ReturnType<typeof useWordStudy>;
  title: string;
  /** Show a verse a lexicon entry names. */
  onVerse: (place: Place, carried: Carried | undefined) => void;
}) {
  const stacked = useMediaQuery(STACKED);
  if (!study.word) return null;
  return (
    <WordPanel
      word={study.word}
      viewing={study.viewing}
      onView={study.onView}
      title={study.from ?? title}
      stacked={stacked}
      byKeyboard={study.byKeyboard}
      onVerse={(target) => onVerse(placeOf(target), study.carry(title))}
      onClose={study.words.onClose}
    />
  );
}
