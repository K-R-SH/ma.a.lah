import { useQueryClient } from "@tanstack/react-query";
import { useCallback, useState } from "react";
import { toaster } from "@/components/ds/Toaster";
import { NoteDialog } from "@/components/reader/NoteDialog";
import { VerseMenu, type VerseMenuItem } from "@/components/reader/VerseMenu";
import { type ChapterRef, chapterKey, MARKS_KEY, useMarks } from "@/components/reader/verses";
import type { PickedWord, VerseRef } from "@/components/reader/words";
import { toIpcError } from "@/ipc/api";
import { useApi } from "@/ipc/context";
import { BOOK_NAMES } from "@/ipc/generated/BookNames";
import type { HighlightColour, Item, ItemKind } from "@/ipc/types";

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

/**
 * The reader's own marks on the chapters on show: what is drawn, the menu of a verse number and
 * the note being written. `quote` gives the words of a verse on the page.
 */
export function useVerseStudy(chapters: readonly ChapterRef[], quote: (verse: VerseRef) => string) {
  const api = useApi();
  const client = useQueryClient();
  const marks = useMarks(chapters);
  const [menu, setMenu] = useState<{ at: VerseRef; anchor: HTMLElement } | null>(null);
  const [note, setNote] = useState<{
    at: VerseRef;
    id: string | null;
    returnTo: HTMLElement;
  } | null>(null);
  const onVerse = useCallback((at: VerseRef, anchor: HTMLElement) => setMenu({ at, anchor }), []);

  /** Change something, then read the marks again. A failure is said, not thrown. */
  const change = async (action: () => Promise<unknown>): Promise<boolean> => {
    try {
      await action();
      return true;
    } catch (error) {
      toaster.create({ type: "error", title: toIpcError(error).message });
      return false;
    } finally {
      await client.invalidateQueries({ queryKey: MARKS_KEY });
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

  const items = (at: VerseRef, anchor: HTMLElement): VerseMenuItem[] => {
    const on = marks.get(chapterKey(at))?.get(at.verse);
    const colour = (chosen: HighlightColour | null) => {
      const id = on?.highlight?.id;
      if (chosen) void change(() => api.saveItem({ ...newItem(at, "highlight"), colour: chosen }));
      else if (id) void remove(id);
    };
    const notes = on?.notes ?? [];
    return [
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
        onSelect: () => setNote({ at, id: null, returnTo: anchor }),
      },
      ...notes.map((id, i) => ({
        id,
        label: notes.length > 1 ? `Edit note ${i + 1}` : "Edit note",
        icon: "pen" as const,
        onSelect: () => setNote({ at, id, returnTo: anchor }),
      })),
    ];
  };

  /** "Add note" from the word panel, for the verse the word is in. */
  const addNoteAt = (word: PickedWord) => {
    const { group: module, book, chapter, verse } = word;
    const returnTo = document.activeElement;
    if (book && chapter && verse > 0 && returnTo instanceof HTMLElement)
      setNote({ at: { module, book, chapter, verse }, id: null, returnTo });
  };

  const layer = (
    <>
      {menu ? (
        <VerseMenu
          title={titleOf(menu.at)}
          anchor={menu.anchor}
          items={items(menu.at, menu.anchor)}
          onClose={() => setMenu(null)}
        />
      ) : null}
      {note ? (
        <NoteDialog
          key={`${chapterKey(note.at)} ${note.at.verse} ${note.id ?? ""}`}
          title={titleOf(note.at)}
          quote={quote(note.at)}
          id={note.id}
          onSave={(text, stored) =>
            change(() => api.saveItem({ ...(stored ?? newItem(note.at, "note")), text }))
          }
          onDelete={remove}
          onClose={() => setNote(null)}
          returnTo={note.returnTo}
        />
      ) : null}
    </>
  );

  return { marks, onVerse, addNoteAt, layer, busy: menu !== null || note !== null };
}
