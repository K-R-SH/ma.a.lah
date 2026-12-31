import { useQueryClient } from "@tanstack/react-query";
import { createContext, type ReactNode, useCallback, useContext, useMemo, useState } from "react";
import { useNavigate } from "react-router-dom";
import { toaster } from "@/components/ds/Toaster";
import { CrossRefsDock } from "@/components/reader/CrossRefs";
import { NoteDialog } from "@/components/reader/NoteDialog";
import { VerseMenu, type VerseMenuItem } from "@/components/reader/VerseMenu";
import { VerseWordsPopup } from "@/components/reader/VerseWordsPopup";
import {
  type ChapterRef,
  chapterKey,
  ITEM_KEY,
  ITEMS_KEY,
  MARKS_KEY,
  useMarks,
} from "@/components/reader/verses";
import { type PickedWord, shortNumber, type VerseRef } from "@/components/reader/words";
import { useVerseWords } from "@/hooks/search";
import { toIpcError } from "@/ipc/api";
import { useApi } from "@/ipc/context";
import { BOOK_NAMES } from "@/ipc/generated/BookNames";
import type { HighlightColour, Item, ItemKind, VerseWord } from "@/ipc/types";
import { relatedPath } from "@/lib/search";

const KIND_NAMES: Record<ItemKind, string> = {
  bookmark: "Bookmark",
  highlight: "Highlight",
  note: "Note",
};

const titleOf = ({ book, chapter, verse }: VerseRef) =>
  `${BOOK_NAMES[book] ?? book} ${chapter}:${verse}`;

const newItem = (at: VerseRef, kind: ItemKind): Item => ({
  id: "",
  kind,
  module: at.module,
  v11n: "",
  book: at.book,
  chapter: at.chapter,
  verse: at.verse,
  endVerse: at.verse,
  text: "",
  refs: [],
  created: 0,
  updated: 0,
});

/** A verse number that was pressed, and how to study a word of its verse. */
interface Opened {
  at: VerseRef;
  anchor: HTMLElement;
  pick: ((word: PickedWord, byKeyboard: boolean) => void) | undefined;
}

/** Save and delete the user's marks: the marks are read again, and a delete can be undone. */
export function useMarkChanges() {
  const api = useApi();
  const client = useQueryClient();
  /** Change something, then read the marks again. A failure is said, not thrown. */
  const change = async (action: () => Promise<unknown>): Promise<boolean> => {
    try {
      await action();
      return true;
    } catch (error) {
      toaster.create({ type: "error", title: toIpcError(error).message });
      return false;
    } finally {
      await Promise.all(
        [MARKS_KEY, ITEMS_KEY, ITEM_KEY].map((queryKey) => client.invalidateQueries({ queryKey })),
      );
    }
  };
  const remove = (id: string) =>
    change(async () => {
      const deleted = await api.deleteItem(id);
      toaster.create({
        title: `${KIND_NAMES[deleted.kind]} deleted`,
        action: { label: "Undo", onClick: () => void change(() => api.saveItem(deleted)) },
      });
    });
  return { change, remove };
}

/** The note being written. */
interface Writing {
  at: VerseRef;
  /** The note to change, or `null` for a new one. */
  id: string | null;
  quote: string;
  returnTo: HTMLElement;
}

const Notes = createContext<{ writing: boolean; write: (note: Writing) => void }>({
  writing: false,
  write: () => {},
});

/**
 * Holds the note being written, above the screens: Back, or a window made narrow, swaps the screen
 * under it and must not take the words with it.
 */
export function NoteProvider({ children }: { children: ReactNode }) {
  const api = useApi();
  const { change, remove } = useMarkChanges();
  const [note, setNote] = useState<Writing | null>(null);
  const value = useMemo(() => ({ writing: note !== null, write: setNote }), [note]);
  return (
    <Notes.Provider value={value}>
      {children}
      {note ? (
        <NoteDialog
          key={`${chapterKey(note.at)} ${note.at.verse} ${note.id ?? ""}`}
          title={titleOf(note.at)}
          quote={note.quote}
          id={note.id}
          onSave={(text, stored) =>
            change(() => api.saveItem({ ...(stored ?? newItem(note.at, "note")), text }))
          }
          onDelete={remove}
          onClose={() => setNote(null)}
          returnTo={note.returnTo}
        />
      ) : null}
    </Notes.Provider>
  );
}

/**
 * The reader's own marks on the chapters on show: what is drawn, the menu of a verse number and
 * the note being written. `quote` gives the words of a verse on the page.
 */
export function useVerseStudy(chapters: readonly ChapterRef[], quote: (verse: VerseRef) => string) {
  const api = useApi();
  const marks = useMarks(chapters);
  const notes = useContext(Notes);
  const navigate = useNavigate();
  const [menu, setMenu] = useState<Opened | null>(null);
  const [listed, setListed] = useState<Opened | null>(null);
  const onVerse = useCallback(
    (at: VerseRef, anchor: HTMLElement, pick?: Opened["pick"]) => setMenu({ at, anchor, pick }),
    [],
  );
  // Asked for when the menu opens: a Bible without Strong's numbers has no words to offer.
  const words = useVerseWords(menu?.at ?? listed?.at ?? null);

  const { change, remove } = useMarkChanges();
  const [related, setRelated] = useState<{ at: VerseRef; anchor: HTMLElement } | null>(null);
  const closeRelated = (replaced?: boolean) => {
    setRelated(null);
    // Back to the number, unless another panel has taken the dock.
    if (!replaced && related?.anchor.isConnected) related.anchor.focus();
  };

  const write = (at: VerseRef, id: string | null, returnTo: HTMLElement) =>
    notes.write({ at, id, quote: quote(at), returnTo });

  const items = ({ at, anchor, pick }: Opened): VerseMenuItem[] => {
    const on = marks.get(chapterKey(at))?.get(at.verse);
    const colour = (chosen: HighlightColour | null) => {
      const id = on?.highlight?.id;
      if (chosen) void change(() => api.saveItem({ ...newItem(at, "highlight"), colour: chosen }));
      else if (id) void remove(id);
    };
    const written = on?.notes ?? [];
    const vocabulary: VerseMenuItem[] =
      pick && words.data?.words.length
        ? [
            {
              id: "words",
              label: "Words in this verse",
              icon: "read",
              onSelect: () => setListed({ at, anchor, pick }),
            },
          ]
        : [];
    return [
      ...vocabulary,
      {
        id: "related",
        label: "Related verses",
        icon: "link",
        onSelect: () => navigate(relatedPath(at.module, at)),
      },
      {
        id: "cross-references",
        label: "Cross-references",
        icon: "link",
        onSelect: () => setRelated({ at, anchor }),
      },
      {
        id: "bookmark",
        label: on?.bookmark ? "Remove bookmark" : "Bookmark",
        icon: "notes",
        onSelect: () => {
          if (on?.bookmark) void remove(on.bookmark);
          else void change(() => api.saveItem(newItem(at, "bookmark")));
        },
      },
      { id: "highlight", current: on?.highlight?.colour, onChoose: colour },
      {
        id: "note",
        label: "Add note",
        icon: "note",
        onSelect: () => write(at, null, anchor),
      },
      ...written.map((id, i) => ({
        id,
        label: written.length > 1 ? `Edit note ${i + 1}` : "Edit note",
        icon: "pen" as const,
        onSelect: () => write(at, id, anchor),
      })),
    ];
  };

  /** "Add note" from the word panel, for the verse the word is in. */
  const addNoteAt = (word: PickedWord) => {
    const { group: module, book, chapter, verse } = word;
    const returnTo = document.activeElement;
    if (book && chapter && verse > 0 && returnTo instanceof HTMLElement)
      write({ module, book, chapter, verse }, null, returnTo);
  };

  /** Study a word of the list, as if it had been tapped in the verse. */
  const study = ({ at, anchor, pick }: Opened, word: VerseWord, byKeyboard: boolean) => {
    setListed(null);
    pick?.(
      {
        key: "",
        group: at.module,
        text: word.headword ?? shortNumber(word.number),
        strongs: [word.number],
        lemma: [],
        morph: word.morph,
        ...(word.matched ? { matched: [word.matched] } : {}),
        verse: at.verse,
        book: at.book,
        chapter: at.chapter,
        listedFrom: anchor,
      },
      byKeyboard,
    );
  };

  const popup = menu ? (
    <VerseMenu
      title={titleOf(menu.at)}
      anchor={menu.anchor}
      items={items(menu)}
      onClose={() => setMenu(null)}
    />
  ) : listed ? (
    <VerseWordsPopup
      verse={listed.at}
      title={titleOf(listed.at)}
      anchor={listed.anchor}
      data={words.data}
      error={words.error}
      onWord={(word, byKeyboard) => study(listed, word, byKeyboard)}
      onClose={() => setListed(null)}
    />
  ) : null;
  const layer = (
    <>
      {popup}
      {related ? (
        <CrossRefsDock at={related.at} chosen={related} focus onClose={closeRelated} />
      ) : null}
    </>
  );

  const open = menu !== null || listed !== null;
  return { marks, onVerse, addNoteAt, layer, busy: open || notes.writing };
}
