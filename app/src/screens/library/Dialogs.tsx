import { Button } from "@/components/ds/Button";
import { Dialog } from "@/components/ds/Dialog";
import type { ModuleSummary } from "@/ipc/types";
import { sizeText } from "./format";
import type { Update } from "./remote";

/** Shown once, before the first request is sent. */
export function NoticeDialog({ onAccept, onClose }: { onAccept: () => void; onClose: () => void }) {
  return (
    <Dialog
      title="Before you connect"
      onClose={onClose}
      actions={
        <>
          <Button onClick={onClose}>Cancel</Button>
          <Button variant="primary" onClick={onAccept}>
            Continue
          </Button>
        </>
      }
    >
      <p>
        Downloading connects this device to the repositories you have turned on, such as
        crosswire.org and ebible.org.
      </p>
      <p>
        Where having Bible software is dangerous, that connection can put you at risk. Importing a
        module from a file needs no internet.
      </p>
      <p className="muted">You see this once. Nothing has been sent yet.</p>
    </Dialog>
  );
}

export function UpdateDialog({
  module,
  update: { entry, repository },
  onUpdate,
  onClose,
}: {
  module: ModuleSummary;
  update: Update;
  onUpdate: () => void;
  onClose: () => void;
}) {
  return (
    <Dialog
      title={`Update ${module.description}?`}
      onClose={onClose}
      actions={
        <>
          <Button onClick={onClose}>Cancel</Button>
          <Button variant="primary" onClick={onUpdate}>
            Update
          </Button>
        </>
      }
    >
      <p>
        Version {entry.installedVersion} on this device will be replaced by {entry.version} from{" "}
        <b>{repository.name}</b>
        {entry.sizeBytes === null ? "" : ` (${sizeText(entry.sizeBytes)})`}.
      </p>
      <p>
        {module.kind === "bible" ? "The search index is built again afterwards. " : ""}
        If the update fails, you keep {entry.installedVersion}.
      </p>
    </Dialog>
  );
}

export function RemoveDialog({
  module,
  onRemove,
  onClose,
}: {
  module: ModuleSummary;
  onRemove: () => void;
  onClose: () => void;
}) {
  return (
    <Dialog
      title={`Remove ${module.description}?`}
      onClose={onClose}
      actions={
        <>
          <Button onClick={onClose}>Cancel</Button>
          <Button variant="danger" onClick={onRemove}>
            Remove
          </Button>
        </>
      }
    >
      <p>
        Its files are deleted from this device.
        {module.included ? " It comes with the app, but it will not be added again." : ""} You can
        add it again by downloading or importing it.
      </p>
    </Dialog>
  );
}
