import { useQuery } from "@tanstack/react-query";
import { useState } from "react";
import { useNavigate } from "react-router-dom";
import { Banner } from "@/components/ds/Banner";
import { Button, IconButton } from "@/components/ds/Button";
import { Chip } from "@/components/ds/Chip";
import { type Draft, NEW, useDrafts } from "@/components/notes/draft";
import { KIND_LABELS } from "@/components/notes/NoteList";
import { ReferenceDialog } from "@/components/notes/ReferenceDialog";
import { osisOf, parseOsis, placeOf, titleOf, useQuote } from "@/components/notes/reference";
import { COLOURS } from "@/components/reader/VerseMenu";
import { useMarkChanges } from "@/components/reader/verseStudy";
import { ITEM_KEY } from "@/components/reader/verses";
import { toIpcError } from "@/ipc/api";
import { useApi } from "@/ipc/context";
import type { Item } from "@/ipc/types";
import { readPath } from "@/lib/place";

interface Props {
  /** An item's id, or `NEW` for the note being started. */
  id: string;
  /** On a phone: the way back to the list. */
  onBack?: (() => void) | undefined;
  /** The new note was saved under this id. */
  onSaved: (id: string) => void;
  onDeleted: () => void;
}

export function NoteDetail(props: Props) {
  const api = useApi();
  const { id } = props;
  const { drafts } = useDrafts();
  const stored = useQuery({
    queryKey: [...ITEM_KEY, id],
    queryFn: () => api.getItem(id),
    enabled: id !== NEW,
  });
  const held = drafts.get(id);
  // What is being edited stays as typed, whatever happens to the stored item meanwhile.
  const shown: Draft | null =
    held ?? (stored.data ? { id, base: stored.data, item: stored.data } : null);
  if (!shown) {
    if (stored.isError)
      return (
        <Banner tone="danger" title="Could not open the item">
          {toIpcError(stored.error).message}
        </Banner>
      );
    return null;
  }
  return <Detail {...props} draft={shown} />;
}

function Detail({ draft, onBack, onSaved, onDeleted }: Props & { draft: Draft }) {
  const api = useApi();
  const navigate = useNavigate();
  const { setDraft, dropDraft } = useDrafts();
  const { change, remove } = useMarkChanges();
  const [busy, setBusy] = useState(false);
  const [adding, setAdding] = useState(false);
  const { item, base, id } = draft;
  const { quote, installed, module, path } = useQuote(item);
  const title = titleOf(placeOf(item));
  const edit = (patch: Partial<Item>) => setDraft({ id, base, item: { ...item, ...patch } });
  const changed = JSON.stringify(item) !== JSON.stringify(base) || id === NEW;
  const noun = KIND_LABELS[item.kind].toLowerCase();
  // With the list hidden, on a phone, this is the page's heading.
  const Title = onBack ? "h1" : "h2";
  const Sub = onBack ? "h2" : "h3";

  const save = async () => {
    setBusy(true);
    let saved: Item | undefined;
    const done = await change(async () => {
      saved = await api.saveItem(item);
    });
    setBusy(false);
    if (!done || !saved) return;
    dropDraft(id);
    onSaved(saved.id);
  };
  const erase = async () => {
    setBusy(true);
    const done = await remove(item.id);
    setBusy(false);
    if (!done) return;
    dropDraft(id);
    onDeleted();
  };

  return (
    <article className="notes__detail" aria-label={`${KIND_LABELS[item.kind]} on ${title}`}>
      <div className="flex flex-wrap items-center gap-3">
        {onBack ? <IconButton icon="left" label="Back to the list" onClick={onBack} /> : null}
        <Chip>{KIND_LABELS[item.kind]}</Chip>
        <Title className="font-semibold" style={{ marginRight: "auto" }}>
          {title}
        </Title>
        <Button size="sm" disabled={!path} onClick={() => path && navigate(path)}>
          Open in reader
        </Button>
      </div>
      {quote ? <p className="ml-quote">{quote}</p> : null}
      {installed === false ? (
        <p className="text-muted">The Bible this was made on ({item.module}) is not installed.</p>
      ) : null}

      {item.kind === "highlight" ? (
        <fieldset className="ml-sws" style={{ padding: 0 }}>
          <legend className="label" style={{ marginBottom: 8 }}>
            Colour
          </legend>
          {COLOURS.map((colour) => (
            <button
              key={colour}
              type="button"
              aria-pressed={item.colour === colour}
              aria-label={`Highlight ${colour}`}
              className={`ml-swatch ml-hl--${colour}`}
              onClick={() => edit({ colour })}
            />
          ))}
        </fieldset>
      ) : (
        <div className="flex flex-col gap-2">
          <label className="label" htmlFor="item-text">
            Your note
          </label>
          <textarea
            id="item-text"
            className="ml-note"
            rows={8}
            value={item.text}
            onChange={(e) => edit({ text: e.target.value })}
          />
        </div>
      )}

      {item.kind === "note" ? (
        <section aria-labelledby="item-refs">
          <Sub id="item-refs" className="label" style={{ margin: "0 0 8px" }}>
            Your references
          </Sub>
          <div className="flex flex-wrap items-center gap-2">
            {item.refs.map((ref, i) => {
              const place = parseOsis(ref.osis);
              const name = place ? titleOf(place) : ref.osis;
              return (
                // The same reference can be listed twice.
                // biome-ignore lint/suspicious/noArrayIndexKey: the list has no other identity
                <span key={`${i}-${ref.osis}`} className="inline-flex items-center">
                  <Button
                    size="sm"
                    disabled={!place || !module}
                    onClick={() => place && module && navigate(readPath(module, place))}
                  >
                    {name}
                  </Button>
                  <IconButton
                    icon="x"
                    size="sm"
                    label={`Remove the reference ${name}`}
                    onClick={() => edit({ refs: item.refs.filter((_, at) => at !== i) })}
                  />
                </span>
              );
            })}
            {/* A reference is kept in the numbering of the note's Bible, so it must be there. */}
            <Button
              variant="ghost"
              size="sm"
              icon="plus"
              disabled={!installed}
              onClick={() => setAdding(true)}
            >
              Add reference
            </Button>
          </div>
        </section>
      ) : null}

      <div className="flex flex-wrap gap-2">
        <Button
          variant="primary"
          disabled={busy || !changed || (item.kind === "note" && !item.text.trim())}
          onClick={save}
        >
          Save
        </Button>
        {id === NEW ? null : (
          <Button disabled={busy} onClick={erase}>
            Delete {noun}
          </Button>
        )}
      </div>
      {adding ? (
        <ReferenceDialog
          title="Add a reference"
          action="Add"
          module={item.module}
          onClose={() => setAdding(false)}
          onPlace={(place) => {
            // The core fills in the numbering: it is the item's own.
            edit({ refs: [...item.refs, { v11n: "", osis: osisOf(place) }] });
            setAdding(false);
          }}
        />
      ) : null}
    </article>
  );
}
