import { type FormEvent, useState } from "react";
import { Button } from "@/components/ds/Button";
import { Dialog } from "@/components/ds/Dialog";
import { TextField } from "@/components/ds/Field";
import { toIpcError } from "@/ipc/api";
import { useApi } from "@/ipc/context";
import type { Place } from "@/ipc/types";

/** Ask for a verse, as the version `module` names it. */
export function ReferenceDialog({
  title,
  action,
  module,
  onPlace,
  onClose,
}: {
  title: string;
  /** The words on the button. */
  action: string;
  module: string;
  onPlace: (place: Place) => void;
  onClose: () => void;
}) {
  const api = useApi();
  const [text, setText] = useState("");
  const [error, setError] = useState<string | null>(null);
  const submit = async (e: FormEvent) => {
    e.preventDefault();
    try {
      const place = await api.resolveReference(module, text);
      if (place.verse) onPlace(place);
      else setError("Add a verse, as in John 3:16.");
    } catch (err) {
      setError(toIpcError(err).message);
    }
  };
  return (
    <Dialog title={title} onClose={onClose}>
      <form onSubmit={submit} className="flex flex-col gap-3">
        <TextField
          label="Reference"
          hint="For example John 3:16 or Ps 23:1-3."
          error={error}
          value={text}
          autoFocus
          autoComplete="off"
          onChange={(e) => {
            setText(e.target.value);
            setError(null);
          }}
        />
        <div>
          <Button type="submit" variant="primary" disabled={!text.trim()}>
            {action}
          </Button>
        </div>
      </form>
    </Dialog>
  );
}
