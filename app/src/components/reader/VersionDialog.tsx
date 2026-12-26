import { useState } from "react";
import { Banner } from "@/components/ds/Banner";
import { Button } from "@/components/ds/Button";
import { Dialog } from "@/components/ds/Dialog";
import { Icon } from "@/components/ds/Icon";
import { ListRow } from "@/components/ds/ListRow";
import { useModules } from "@/hooks/queries";
import { toIpcError } from "@/ipc/api";
import { useApi } from "@/ipc/context";
import type { Place } from "@/ipc/types";

/** What ends each row has one width, wide enough for "Needs a key", so the column lines up. */
export const END_WIDTH = "w-28";

/**
 * Choose another version. The place goes with it through the verse mapping; when the new version
 * has no such book it stays as it was and says why. Beside other versions (`taken`), a version
 * that is already shown cannot be chosen, and `convert` is false when the place is not this
 * version's to carry over (any pane but the first).
 */
export function VersionDialog({
  module,
  place,
  taken = [],
  convert = true,
  onChoose,
  onStop,
  onClose,
}: {
  module: string;
  place: Place;
  taken?: readonly string[];
  convert?: boolean;
  onChoose: (module: string, place: Place) => void;
  /** Beside other versions: stop showing this one. Rejects with a message when it cannot be done. */
  onStop?: () => Promise<void>;
  onClose: () => void;
}) {
  const api = useApi();
  const modules = useModules();
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const bibles = modules.data?.filter((m) => m.kind === "bible") ?? [];

  async function choose(to: string) {
    if (to === module) return onClose();
    setBusy(to);
    setError(null);
    try {
      onChoose(to, convert ? await api.convertPlace(module, to, place) : place);
    } catch (e) {
      setError(toIpcError(e).message);
      setBusy(null);
    }
  }

  async function stop() {
    setError(null);
    try {
      await onStop?.();
    } catch (e) {
      setError(toIpcError(e).message);
    }
  }

  return (
    <Dialog
      title="Choose a version"
      onClose={onClose}
      actions={<Button onClick={onClose}>Close</Button>}
    >
      {error ? (
        <Banner tone="warn" title="The version was not changed" className="mb-3">
          {error}
        </Banner>
      ) : null}
      {modules.isPending ? <p className="text-muted">Loading the versions…</p> : null}
      <ul className="m-0 flex list-none flex-col gap-1 p-0" aria-label="Versions">
        {bibles.map((m) => (
          <li key={m.id}>
            <ListRow
              title={m.description}
              meta={m.id}
              trailing={
                m.id === module ? (
                  <span
                    className={`inline-flex items-center justify-center gap-1 text-brand ${END_WIDTH}`}
                  >
                    <Icon name="check" size={18} /> Open now
                  </span>
                ) : (
                  <Button
                    size="sm"
                    className={END_WIDTH}
                    disabled={busy !== null || m.needsKey || taken.includes(m.id)}
                    aria-label={
                      m.needsKey
                        ? `Needs a key: ${m.description}`
                        : taken.includes(m.id)
                          ? `Shown: ${m.description}`
                          : `Read in ${m.description}`
                    }
                    onClick={() => choose(m.id)}
                  >
                    {m.needsKey ? "Needs a key" : taken.includes(m.id) ? "Shown" : "Read"}
                  </Button>
                )
              }
            />
          </li>
        ))}
      </ul>
      {onStop ? (
        <section
          className="mt-4 border-t border-t-[var(--hairline)] pt-3"
          aria-label="Side by side"
        >
          <Button variant="secondary" icon="x" onClick={stop}>
            Stop showing {module}
          </Button>
        </section>
      ) : null}
    </Dialog>
  );
}
