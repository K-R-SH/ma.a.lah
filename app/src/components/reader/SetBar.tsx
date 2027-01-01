import { Portal } from "@ark-ui/react/portal";
import { useState } from "react";
import { Button, IconButton } from "@/components/ds/Button";
import { Dialog } from "@/components/ds/Dialog";
import { TextField } from "@/components/ds/Field";
import { Select } from "@/components/ds/Select";
import { type NamedSet, READY_MADE, sameStyle } from "@/components/reader/grammarSets";
import type { Settings } from "@/ipc/types";

type Change = (patch: Partial<Settings>) => void;

/** Not a set's name: the entry that opens the list of saved sets to delete from. */
const DELETE = "\u0000delete";

function SaveAs({
  settings,
  onChange,
  onClose,
}: {
  settings: Settings;
  onChange: Change;
  onClose: () => void;
}) {
  const [name, setName] = useState("");
  const trimmed = name.trim();
  const taken = READY_MADE.some((s) => s.name.toLowerCase() === trimmed.toLowerCase());
  return (
    <Dialog title="Save these marks" width={390} onClose={onClose}>
      <form
        className="flex flex-col gap-4"
        onSubmit={(e) => {
          e.preventDefault();
          if (!trimmed || taken) return;
          onChange({ grammarSets: { ...settings.grammarSets, [trimmed]: settings.grammarStyle } });
          onClose();
        }}
      >
        <TextField
          label="Name"
          value={name}
          maxLength={40}
          autoFocus
          error={taken ? "A ready-made set has this name" : null}
          onChange={(e) => setName(e.target.value)}
        />
        <Button variant="primary" type="submit" disabled={!trimmed || taken}>
          Save
        </Button>
      </form>
    </Dialog>
  );
}

function Delete({
  settings,
  onChange,
  onClose,
}: {
  settings: Settings;
  onChange: Change;
  onClose: () => void;
}) {
  const names = Object.keys(settings.grammarSets);
  return (
    <Dialog title="Delete a saved set" width={390} onClose={onClose}>
      <ul className="m-0 flex list-none flex-col gap-1 p-0">
        {names.map((name) => (
          <li key={name} className="flex items-center gap-3">
            <span className="min-w-0 flex-1">{name}</span>
            <IconButton
              icon="trash"
              label={`Delete ${name}`}
              onClick={() => {
                const left = { ...settings.grammarSets };
                delete left[name];
                onChange({ grammarSets: left });
                if (names.length === 1) onClose();
              }}
            />
          </li>
        ))}
      </ul>
    </Dialog>
  );
}

/** The ready-made sets and the reader's own: choose one, or keep the marks by a name. */
export function SetBar({ settings, onChange }: { settings: Settings; onChange: Change }) {
  const [asking, setAsking] = useState<"save" | "delete">();
  const own: NamedSet[] = Object.entries(settings.grammarSets).flatMap(([name, style]) =>
    style ? [{ name, style }] : [],
  );
  const sets = [...READY_MADE, ...own];
  const chosen = sets.find((s) => sameStyle(s.style, settings.grammarStyle));
  const close = () => setAsking(undefined);
  return (
    <div className="flex items-center gap-2">
      <span className="label">Set</span>
      <Select
        label="Set of marks"
        value={chosen?.name ?? ""}
        placeholder="Your changes, not saved"
        className="min-w-0 flex-1"
        options={[
          ...sets.map((s, i) => ({
            value: s.name,
            label: s.name,
            separated: i === READY_MADE.length,
            ...(i === READY_MADE.length ? { heading: "Saved by you" } : {}),
          })),
          ...(own.length > 0
            ? [{ value: DELETE, label: "Delete a saved set…", danger: true }]
            : []),
        ]}
        onChange={(value) => {
          if (value === DELETE) return setAsking("delete");
          const set = sets.find((s) => s.name === value);
          if (set) onChange({ grammarStyle: set.style });
        }}
      />
      <Button size="sm" onClick={() => setAsking("save")}>
        Save as
      </Button>
      {asking ? (
        <Portal>
          {asking === "save" ? (
            <SaveAs settings={settings} onChange={onChange} onClose={close} />
          ) : (
            <Delete settings={settings} onChange={onChange} onClose={close} />
          )}
        </Portal>
      ) : null}
    </div>
  );
}
