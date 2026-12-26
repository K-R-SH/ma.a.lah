import { useCallback, useEffect, useState } from "react";
import { WordPanel } from "@/components/reader/WordPanel";
import { contentNumber, findWord, type PickedWord, shortNumber } from "@/components/reader/words";
import { useMediaQuery } from "@/hooks/media";

/** Under this width the word study is one column, as on a phone; from it, two. */
export const STACKED = "(max-width: 959.98px)";

/** Which word the word study shows, and what opens and closes it. */
export function useWordStudy(studyMarks: boolean) {
  const [picked, setPicked] = useState<{
    word: PickedWord;
    byKeyboard: boolean;
    /** The number on show: the word's own, or one that an entry sent the person to. */
    viewing: string | null;
  } | null>(null);
  // Without Study marks the words are not marked, so nothing is left open for them.
  const current = studyMarks ? picked : null;
  useEffect(() => {
    if (!studyMarks) setPicked(null);
  }, [studyMarks]);
  const onPick = useCallback((word: PickedWord, byKeyboard: boolean) => {
    setPicked({ word, byKeyboard, viewing: contentNumber(word.strongs) });
  }, []);
  const onView = useCallback((viewing: string) => {
    setPicked((p) => p && { ...p, viewing });
  }, []);
  const key = current?.word.key;
  const onClose = useCallback(() => {
    setPicked(null);
    // The person is back in the text, on the word they were studying.
    if (key) setTimeout(() => findWord(document, key)?.focus(), 0);
  }, [key]);
  return {
    word: current?.word ?? null,
    byKeyboard: current?.byKeyboard ?? false,
    viewing: current?.viewing ?? null,
    onView,
    /** Study marks are on. */
    marks: studyMarks,
    /** What the text needs to draw the chosen word and to hear the person. */
    words: {
      selected: key ?? null,
      related: current?.viewing ? shortNumber(current.viewing) : undefined,
      onPick,
      onClose,
    },
  };
}

/**
 * The panel for the chosen word, if there is one. It goes last in the column of the text, which
 * it sticks to the bottom of. `title` names the passage (`John 3`).
 */
export function WordStudyPanel({
  study,
  title,
}: {
  study: ReturnType<typeof useWordStudy>;
  title: string;
}) {
  const stacked = useMediaQuery(STACKED);
  if (!study.word) return null;
  return (
    <WordPanel
      word={study.word}
      viewing={study.viewing}
      onView={study.onView}
      title={title}
      stacked={stacked}
      byKeyboard={study.byKeyboard}
      onClose={study.words.onClose}
    />
  );
}
