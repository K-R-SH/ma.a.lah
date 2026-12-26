import { useState } from "react";
import { Banner } from "@/components/ds/Banner";
import { Button } from "@/components/ds/Button";
import { Dialog } from "@/components/ds/Dialog";
import { Icon } from "@/components/ds/Icon";
import { ListRow } from "@/components/ds/ListRow";
import { END_WIDTH } from "@/components/reader/VersionDialog";
import { useModules } from "@/hooks/queries";
import { toIpcError } from "@/ipc/api";

/**
 * The versions shown side by side: add one that is installed, or take one away. Taking away down
 * to one version goes back to the Reader. `room` is how many versions the window can show, and
 * `why` says what limits it, so that a disabled Add button explains itself.
 */
export function VersionsDialog({
  shown,
  room,
  why,
  onAdd,
  onRemove,
  onClose,
}: {
  shown: readonly string[];
  room: number;
  why: string;
  onAdd: (module: string) => void;
  /** Rejects with a message when the version cannot be taken away (the first one carries the place). */
  onRemove: (module: string) => Promise<void>;
  onClose: () => void;
}) {
  const modules = useModules();
  const [error, setError] = useState<string | null>(null);
  const bibles = modules.data?.filter((m) => m.kind === "bible") ?? [];
  const full = shown.length >= room;

  async function remove(id: string) {
    setError(null);
    try {
      await onRemove(id);
    } catch (e) {
      setError(toIpcError(e).message);
    }
  }

  return (
    <Dialog
      title="Versions side by side"
      onClose={onClose}
      actions={<Button onClick={onClose}>Close</Button>}
    >
      {error ? (
        <Banner tone="warn" title="The version was not removed" className="mb-3">
          {error}
        </Banner>
      ) : null}
      {modules.isPending ? <p className="text-muted">Loading the versions…</p> : null}
      {full && bibles.some((m) => !shown.includes(m.id)) ? (
        <p className="text-muted mb-2" role="status" style={{ fontSize: 13.5 }}>
          {why}
        </p>
      ) : null}
      <ul className="m-0 flex list-none flex-col gap-1 p-0" aria-label="Versions">
        {bibles.map((m) => {
          const index = shown.indexOf(m.id);
          return (
            <li key={m.id}>
              <ListRow
                title={m.description}
                meta={index >= 0 ? `${m.id} · shown ${index + 1} of ${shown.length}` : m.id}
                trailing={
                  index >= 0 ? (
                    <Button
                      size="sm"
                      className={END_WIDTH}
                      aria-label={`Stop showing ${m.description}`}
                      onClick={() => remove(m.id)}
                    >
                      Remove
                    </Button>
                  ) : (
                    <Button
                      size="sm"
                      className={END_WIDTH}
                      disabled={full || m.needsKey}
                      aria-label={`Show ${m.description} beside`}
                      onClick={() => onAdd(m.id)}
                    >
                      <Icon name="plus" size={16} />
                      {m.needsKey ? "Needs a key" : "Add"}
                    </Button>
                  )
                }
              />
            </li>
          );
        })}
      </ul>
    </Dialog>
  );
}
