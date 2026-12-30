import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { useNavigate, useParams } from "react-router-dom";
import { Button } from "@/components/ds/Button";
import { Dialog } from "@/components/ds/Dialog";
import { toaster } from "@/components/ds/Toaster";
import { isChanged, NEW, useDraft } from "@/components/notes/draft";
import { NoteDetail } from "@/components/notes/NoteDetail";
import { type Filter, NoteList } from "@/components/notes/NoteList";
import { ReferenceDialog } from "@/components/notes/ReferenceDialog";
import { placeOf, titleOf } from "@/components/notes/reference";
import { ITEMS_KEY, MARKS_KEY } from "@/components/reader/verses";
import { PHONE, useMediaQuery } from "@/hooks/media";
import { useModules, useReadingState } from "@/hooks/queries";
import { toIpcError } from "@/ipc/api";
import { useApi } from "@/ipc/context";
import type { Item, Place } from "@/ipc/types";

/** The Bible a new note is written on: the one being read, or else the first installed. */
function useCurrentBible(): string | undefined {
  const bibles = useModules().data?.filter((m) => m.kind === "bible" && !m.needsKey);
  const reading = useReadingState().data?.modules[0];
  return bibles?.find((m) => m.id === reading)?.id ?? bibles?.[0]?.id;
}

const newNote = (module: string, { book, chapter, verse = 1, verseEnd }: Place): Item => ({
  id: "",
  kind: "note",
  module,
  v11n: "",
  book,
  chapter,
  verse,
  endVerse: Math.max(verseEnd ?? verse, verse),
  text: "",
  refs: [],
  created: 0,
  updated: 0,
});

/** The export to a file and the import of one, each saying what it did. */
function useBackup() {
  const api = useApi();
  const client = useQueryClient();
  const say = async (action: () => Promise<string | null>) => {
    try {
      const title = await action();
      if (title) toaster.create({ title });
    } catch (error) {
      toaster.create({ type: "error", title: toIpcError(error).message });
    }
  };
  return {
    exportItems: () =>
      say(async () => {
        const count = await api.exportItems();
        return count === null ? null : `Exported ${count} ${count === 1 ? "item" : "items"}`;
      }),
    importItems: () =>
      say(async () => {
        const counts = await api.importItems();
        if (!counts) return null;
        await Promise.all(
          [ITEMS_KEY, MARKS_KEY].map((queryKey) => client.invalidateQueries({ queryKey })),
        );
        const { added, updated, unchanged } = counts;
        return `Import done: ${added} added, ${updated} updated, ${unchanged} already there`;
      }),
  };
}

export function Notes() {
  const api = useApi();
  const { id } = useParams();
  const navigate = useNavigate();
  const phone = useMediaQuery(PHONE);
  const { draft, setDraft } = useDraft();
  const [filter, setFilter] = useState<Filter>("all");
  const [query, setQuery] = useState("");
  const [starting, setStarting] = useState(false);
  /** What to do once the person agrees to lose the changes. */
  const [asking, setAsking] = useState<(() => void) | null>(null);
  const bible = useCurrentBible();
  const backup = useBackup();
  const list = useQuery({
    queryKey: [...ITEMS_KEY, filter, query],
    queryFn: () => api.listItems({ query, ...(filter === "all" ? {} : { kind: filter }) }),
    // The list stays while the next one is read, so typing does not blink.
    placeholderData: (previous) => previous,
  });
  const changed = isChanged(draft) || (draft?.id === NEW && draft.item.text !== "");

  // A phone shows the list or one item; a wider window shows both, with an item always open.
  const open = id ?? (phone ? undefined : (draft?.id ?? list.data?.[0]?.id));
  const selected = open === NEW && draft?.id !== NEW ? undefined : open;

  const leave = (then: () => void) => {
    const go = () => {
      setDraft(null);
      then();
    };
    if (changed) setAsking(() => go);
    else go();
  };
  const show = (to: string | null) => navigate(to ? `/notes/${to}` : "/notes");
  const start = (module: string, place: Place) => {
    const item = newNote(module, place);
    setStarting(false);
    setDraft({ id: NEW, base: item, item });
    show(NEW);
  };

  const detail = selected ? (
    <NoteDetail
      key={selected}
      id={selected}
      onBack={phone ? () => leave(() => show(null)) : undefined}
      onSaved={show}
      onDeleted={() => navigate("/notes", { replace: true })}
    />
  ) : null;

  return (
    <div className="notes">
      {phone && detail ? null : (
        <NoteList
          items={list.data}
          selected={selected ?? null}
          filter={filter}
          query={query}
          onFilter={setFilter}
          onQuery={setQuery}
          onPick={(to) => {
            if (to !== selected) leave(() => show(to));
          }}
          onNew={() => leave(() => setStarting(true))}
          onExport={backup.exportItems}
          onImport={backup.importItems}
          onRead={() => navigate("/read")}
        />
      )}
      {detail}
      {list.isError ? (
        <p role="alert" className="p-5">
          {toIpcError(list.error).message}
        </p>
      ) : null}
      {starting && bible ? (
        <ReferenceDialog
          title="New note"
          action="Start the note"
          module={bible}
          onClose={() => setStarting(false)}
          onPlace={(place) => start(bible, place)}
        />
      ) : null}
      {asking && draft ? (
        <Dialog
          title="Discard your changes?"
          onClose={() => setAsking(null)}
          actions={
            <>
              <Button onClick={() => setAsking(null)}>Keep editing</Button>
              <Button
                variant="danger"
                onClick={() => {
                  setAsking(null);
                  asking();
                }}
              >
                Discard
              </Button>
            </>
          }
        >
          <p>Your edits to the item on {titleOf(placeOf(draft.item))} are not saved.</p>
        </Dialog>
      ) : null}
    </div>
  );
}
