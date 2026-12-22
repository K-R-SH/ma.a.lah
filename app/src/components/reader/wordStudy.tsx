import { useCallback, useEffect, useState } from "react";
import { WordPanel } from "@/components/reader/WordPanel";
import { findWord, type PickedWord } from "@/components/reader/words";
import { useMediaQuery } from "@/hooks/media";

/** Under this width the word study is one column, as on a phone; from it, two. */
export const STACKED = "(max-width: 959.98px)";

/** Which word the word study shows, and what opens and closes it. */
export function useWordStudy(studyMarks: boolean) {
  const [picked, setPicked] = useState<{ word: PickedWord; byKeyboard: boolean } | null>(null);
  // Without Study marks the words are not marked, so nothing is left open for them.
  const current = studyMarks ? picked : null;
  useEffect(() => {
    if (!studyMarks) setPicked(null);
  }, [studyMarks]);
  const onPick = useCallback((word: PickedWord, byKeyboard: boolean) => {
    setPicked({ word, byKeyboard });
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
    /** What the text needs to draw the chosen word and to hear the person. */
    words: { selected: key ?? null, onPick, onClose },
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
      title={title}
      stacked={stacked}
      byKeyboard={study.byKeyboard}
      onClose={study.words.onClose}
    />
  );
}
