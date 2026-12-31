import { useCallback, useEffect, useMemo, useState } from "react";
import { useLocation, useNavigate } from "react-router-dom";
import { type Highlight, isCommon, litNumbers } from "@/components/reader/highlight";
import { QuickLexicon } from "@/components/reader/QuickLexicon";
import { useQuickLexicon } from "@/components/reader/useQuickLexicon";
import { type PanelTab, WordPanel } from "@/components/reader/WordPanel";
import { findWord, type PickedWord } from "@/components/reader/words";
import { useMediaQuery } from "@/hooks/media";
import { useRelatedNumbers, useSettings } from "@/hooks/queries";
import { IpcError, toIpcError } from "@/ipc/api";
import { useApi } from "@/ipc/context";
import { BOOK_NAMES } from "@/ipc/generated/BookNames";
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
  /** The tab the panel opens on, when a verse of its list moved the text. */
  tab?: PanelTab;
  /** How far that list was scrolled. */
  scroll?: number;
}

/** What a move to another passage carries along, so that the panel stays open there. */
export interface Carried {
  study: Picked;
}

/** Which word the word study shows, and what opens and closes it. */
export function useWordStudy(studyMarks: boolean) {
  // A new chapter is a new screen: it starts with nothing open, unless a verse link brought the
  // panel with it.
  const { pathname, search, state } = useLocation();
  const carried = (state as Carried | null)?.study;
  const navigate = useNavigate();
  const [picked, setPicked] = useState<Picked | null>(carried ?? null);
  // Taken once: left in the history, Back would open a panel the person has since closed.
  useEffect(() => {
    if (carried) navigate({ pathname, search }, { replace: true, state: null });
  }, [carried, navigate, pathname, search]);
  // Without Study marks the words are not marked, so nothing is left open for them. A word chosen
  // from a list was never marked, and stays.
  const current = studyMarks || picked?.word.listedFrom ? picked : null;
  useEffect(() => {
    if (!studyMarks) setPicked((p) => (p?.word.listedFrom ? p : null));
  }, [studyMarks]);
  const open = useCallback((word: PickedWord, byKeyboard: boolean) => {
    setPicked({ word, byKeyboard, viewing: word.strongs[0] ?? null });
  }, []);
  // The popup is for glancing before the panel is there; with it open a word changes it at once.
  const quickOn = useSettings().data?.quickLexicon ?? false;
  const quick = useQuickLexicon(!studyMarks || !quickOn || current !== null);
  const { tap } = quick;
  const onPick = useCallback(
    (word: PickedWord, byKeyboard: boolean) => {
      // A word without a number has nothing to glance at.
      // A word chosen from a list has no place in the text for the popup to stand by.
      if (!word.listedFrom && word.strongs.length > 0 && tap(word, byKeyboard)) return;
      open(word, byKeyboard);
    },
    [open, tap],
  );
  const onView = useCallback((viewing: string) => {
    setPicked((p) => p && { ...p, viewing });
  }, []);
  const onScrolled = useCallback(() => {
    setPicked((p) => p && { ...p, scroll: 0 });
  }, []);
  const highlight = useHighlight(
    current?.word.strongs ?? quick.word?.strongs,
    current?.viewing ?? quick.word?.strongs[0] ?? null,
  );
  const key = current?.word.key;
  const listedFrom = current?.word.listedFrom;
  const onClose = useCallback(() => {
    setPicked(null);
    // The person is back in the text: on the word they were studying, or the verse number.
    if (listedFrom instanceof HTMLElement) setTimeout(() => listedFrom.focus(), 0);
    else if (key) setTimeout(() => findWord(document, key)?.focus(), 0);
  }, [key, listedFrom]);
  return {
    word: current?.word ?? null,
    byKeyboard: current?.byKeyboard ?? false,
    from: current?.from,
    /** The panel as it is now, to take to the passage `title` is leaving. */
    tab: current?.tab ?? "lexicon",
    scroll: current?.scroll ?? 0,
    carry: (title: string, tab?: PanelTab, scroll?: number): Carried | undefined =>
      current
        ? {
            study: {
              ...current,
              tab: tab ?? "lexicon",
              scroll: scroll ?? 0,
              // The link that was pressed goes with this screen: the focus goes to the panel.
              byKeyboard: true,
              from: current.from ?? title,
              // No word of the next passage is the tapped one.
              word: {
                ...current.word,
                key: "",
                // A listed word is still listed, but its number stays behind: the history takes
                // no page element.
                ...(current.word.listedFrom ? { listedFrom: "moved" as const } : {}),
              },
            },
          }
        : undefined,
    viewing: current?.viewing ?? null,
    onView,
    /** The quick lexicon: its word, if one is shown, and the way from it to the panel. */
    quick: {
      word: quick.word,
      stay: quick.stay,
      leave: quick.leave,
      more: (byKeyboard: boolean) => {
        const { word } = quick;
        quick.close();
        if (word) open(word, byKeyboard);
      },
    },
    onScrolled,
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
 * it sticks to the bottom of. `title` names the passage (`John 3`), `module` the version whose
 * numbering a verse link is shown in.
 */
export function WordStudyPanel({
  study,
  title,
  onAddNote,
  module,
  onVerse,
}: {
  onAddNote: (word: PickedWord) => void;
  study: ReturnType<typeof useWordStudy>;
  title: string;
  module: string;
  /** Show a verse a lexicon entry names. */
  onVerse: (place: Place, carried: Carried | undefined) => void;
}) {
  const stacked = useMediaQuery(STACKED);
  const api = useApi();
  // A link that led nowhere is said under the word and number it was followed from.
  const [missing, setMissing] = useState<{
    word: PickedWord;
    number: string | null;
    text: string;
  } | null>(null);
  if (!study.word)
    return study.quick.word ? (
      <QuickLexicon
        word={study.quick.word}
        onMore={study.quick.more}
        onStay={study.quick.stay}
        onLeave={study.quick.leave}
      />
    ) : null;
  const { word, viewing } = study;
  const open = async (target: string) => {
    const kjv = placeOf(target);
    setMissing(null);
    let place = kjv;
    try {
      place = await api.placeFromKjv(module, kjv);
    } catch (error) {
      // The KJV's numbers would open another verse here. Other failures, such as a book the
      // version does not have, are said by the reader once it is asked to show the place.
      if (error instanceof IpcError && error.code === "invalid_reference") {
        const text = `${kjv.book} ${kjv.chapter}:${kjv.verse} was not found in this version.`;
        setMissing({ word, number: viewing, text });
        return;
      }
    }
    show(place);
  };
  // The list of the Verses tab is numbered as the Bible the word was tapped in, which in Parallel
  // need not be the version the screen's places are numbered by.
  const openListed = async (listed: Place, scroll: number) => {
    setMissing(null);
    let place = listed;
    if (word.group !== module) {
      try {
        place = await api.convertPlace(word.group, module, listed);
      } catch (error) {
        const name = BOOK_NAMES[listed.book] ?? listed.book;
        const text =
          error instanceof IpcError && error.code === "invalid_reference"
            ? `${name} ${listed.chapter}:${listed.verse} was not found in the ${module}.`
            : toIpcError(error).message;
        setMissing({ word, number: viewing, text });
        return;
      }
    }
    show(place, "verses", scroll);
  };
  const show = (place: Place, tab?: PanelTab, scroll?: number) => {
    onVerse(place, study.carry(title, tab, scroll));
    // Asked for again, the verse on show is already where the screen was taken to.
    requestAnimationFrame(() =>
      document.getElementById(`v${place.verse}`)?.scrollIntoView?.({ block: "center" }),
    );
  };
  return (
    <WordPanel
      word={word}
      viewing={viewing}
      onView={study.onView}
      title={study.from ?? title}
      stacked={stacked}
      byKeyboard={study.byKeyboard}
      onVerse={open}
      onPlace={openListed}
      initialTab={study.tab}
      initialScroll={study.scroll}
      onScrolled={study.onScrolled}
      notice={missing?.word === word && missing.number === viewing ? missing.text : null}
      onClose={study.words.onClose}
      onAddNote={onAddNote}
    />
  );
}
