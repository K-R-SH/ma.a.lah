import { useQuery } from "@tanstack/react-query";
import { useRef, useState } from "react";
import { Banner } from "@/components/ds/Banner";
import { Button } from "@/components/ds/Button";
import { Dialog } from "@/components/ds/Dialog";
import { ITEM_KEY } from "@/components/reader/verses";
import { PHONE, useMediaQuery } from "@/hooks/media";
import { toIpcError } from "@/ipc/api";
import { useApi } from "@/ipc/context";
import type { Item } from "@/ipc/types";

interface Props {
  /** The verse, as `John 3:3`. */
  title: string;
  /** The verse's words. */
  quote: string;
  /** The note to change, or none for a new one. */
  id: string | null;
  onSave: (text: string, stored: Item | null) => Promise<boolean>;
  onDelete: (id: string) => Promise<boolean>;
  onClose: () => void;
  /** The verse number or button that opened it, where the focus goes back to. */
  returnTo: HTMLElement;
}

/** Write or change one note. Closing with changes not saved asks first. */
export function NoteDialog(props: Props) {
  const api = useApi();
  const { id, title, onClose } = props;
  const stored = useQuery({
    queryKey: [...ITEM_KEY, id],
    queryFn: () => api.getItem(id ?? ""),
    enabled: id !== null,
    // The words being edited must not change under the person.
    staleTime: Number.POSITIVE_INFINITY,
    gcTime: 0,
  });
  if (id !== null && !stored.data) {
    if (!stored.isError) return null;
    return (
      <Dialog title={title} onClose={onClose} returnTo={props.returnTo}>
        <Banner tone="danger" title="Could not open the note">
          {toIpcError(stored.error).message}
        </Banner>
      </Dialog>
    );
  }
  return <Editor {...props} stored={stored.data ?? null} />;
}

function Editor({
  title,
  quote,
  stored,
  onSave,
  onDelete,
  onClose,
  returnTo,
}: Props & { stored: Item | null }) {
  const phone = useMediaQuery(PHONE);
  const [text, setText] = useState(stored?.text ?? "");
  const [asking, setAsking] = useState(false);
  const [busy, setBusy] = useState(false);
  const field = useRef<HTMLTextAreaElement>(null);
  const changed = text !== (stored?.text ?? "");
  const leave = () => (changed ? setAsking(true) : onClose());
  const run = async (action: () => Promise<boolean>) => {
    setBusy(true);
    if (await action()) onClose();
    else setBusy(false);
  };
  return (
    <>
      <Dialog title={title} onClose={leave} sheet={phone} returnTo={returnTo} focusRef={field}>
        <div className={phone ? "flex flex-col gap-2 overflow-y-auto p-4" : "flex flex-col gap-2"}>
          {quote ? <p className="ml-quote">{quote}</p> : null}
          <label className="label" htmlFor="note-text">
            Your note
          </label>
          <textarea
            id="note-text"
            ref={field}
            className="ml-note"
            rows={8}
            value={text}
            onChange={(e) => setText(e.target.value)}
          />
          <div className="mt-2 flex flex-wrap gap-2">
            <Button
              variant="primary"
              disabled={busy || !text.trim()}
              onClick={() => run(() => onSave(text, stored))}
            >
              Save
            </Button>
            {stored ? (
              <Button disabled={busy} onClick={() => run(() => onDelete(stored.id))}>
                Delete note
              </Button>
            ) : null}
          </div>
        </div>
      </Dialog>
      {asking ? (
        <Dialog
          title="Discard your changes?"
          // Both dialogs close together on "Discard", so both send the focus to the same place.
          onClose={() => setAsking(false)}
          actions={
            <>
              <Button onClick={() => setAsking(false)}>Keep editing</Button>
              <Button variant="danger" onClick={onClose}>
                Discard
              </Button>
            </>
          }
        >
          <p>Your edits to the note on {title} are not saved.</p>
        </Dialog>
      ) : null}
    </>
  );
}
