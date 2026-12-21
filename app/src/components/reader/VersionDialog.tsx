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

/**
 * Choose another version. The place goes with it through the verse mapping; when the new version
 * has no such book it stays as it was and says why.
 */
export function VersionDialog({
  module,
  place,
  onChoose,
  onClose,
}: {
  module: string;
  place: Place;
  onChoose: (module: string, place: Place) => void;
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
      onChoose(to, await api.convertPlace(module, to, place));
    } catch (e) {
      setError(toIpcError(e).message);
      setBusy(null);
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
                  <span className="inline-flex items-center gap-1 text-brand">
                    <Icon name="check" size={18} /> Open now
                  </span>
                ) : (
                  <Button
                    size="sm"
                    disabled={busy !== null || m.needsKey}
                    aria-label={`Read in ${m.description}`}
                    onClick={() => choose(m.id)}
                  >
                    {m.needsKey ? "Needs a key" : "Read"}
                  </Button>
                )
              }
            />
          </li>
        ))}
      </ul>
    </Dialog>
  );
}
