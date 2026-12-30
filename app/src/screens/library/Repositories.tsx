import { type FormEvent, useState } from "react";
import { Banner } from "@/components/ds/Banner";
import { Button } from "@/components/ds/Button";
import { Card } from "@/components/ds/Card";
import { Dialog } from "@/components/ds/Dialog";
import { TextField } from "@/components/ds/Field";
import { Switch } from "@/components/ds/Switch";
import { toIpcError } from "@/ipc/api";
import type { Repository } from "@/ipc/types";
import { hostOf } from "./format";

/** The repositories, each with its switch, and the way to add one. */
export function Repositories({
  repositories,
  onEnable,
  onRemove,
  onAdd,
}: {
  repositories: Repository[];
  onEnable: (r: Repository, enabled: boolean) => void;
  onRemove: (r: Repository) => Promise<void>;
  onAdd: (name: string, catalogUrl: string, packageUrl: string) => Promise<void>;
}) {
  const [adding, setAdding] = useState(false);
  const [removing, setRemoving] = useState<Repository | null>(null);
  const [error, setError] = useState<string | null>(null);
  return (
    <Card aria-label="Repositories" className="mb-5">
      <div>
        <h2 className="label" style={{ marginBottom: 8 }}>
          Repositories
        </h2>
        {error ? (
          <Banner tone="danger" title="The repository was not removed">
            {error}
          </Banner>
        ) : null}
        {repositories.map((r) => (
          <div key={r.id} className="flex items-center gap-2 py-1">
            <div className="min-w-0 flex-1">
              <p className="font-semibold">{r.name}</p>
              <p className="muted truncate" style={{ fontSize: 13 }}>
                {r.id === "crosswire-beta" ? "Modules still being tested" : hostOf(r.catalogUrl)}
              </p>
            </div>
            {r.builtIn ? null : (
              <Button
                size="sm"
                variant="ghost"
                aria-label={`Remove ${r.name}`}
                onClick={() => setRemoving(r)}
              >
                Remove
              </Button>
            )}
            <Switch
              label={`Use ${r.name}`}
              checked={r.enabled}
              onChange={(on) => onEnable(r, on)}
            />
          </div>
        ))}
        <Button icon="plus" className="mt-3" onClick={() => setAdding(true)}>
          Add repository
        </Button>
      </div>

      {adding ? <AddDialog onAdd={onAdd} onClose={() => setAdding(false)} /> : null}
      {removing ? (
        <Dialog
          title={`Remove ${removing.name}?`}
          onClose={() => setRemoving(null)}
          actions={
            <>
              <Button onClick={() => setRemoving(null)}>Cancel</Button>
              <Button
                variant="danger"
                onClick={() => {
                  setError(null);
                  onRemove(removing).catch((e) => setError(toIpcError(e).message));
                  setRemoving(null);
                }}
              >
                Remove
              </Button>
            </>
          }
        >
          <p>Its list is deleted. Modules you downloaded from it stay installed.</p>
        </Dialog>
      ) : null}
    </Card>
  );
}

const PLAIN = "Use an address that starts with https://";
const wrong = (address: string) =>
  address.trim() && !address.trim().toLowerCase().startsWith("https://") ? PLAIN : null;

function AddDialog({
  onAdd,
  onClose,
}: {
  onAdd: (name: string, catalogUrl: string, packageUrl: string) => Promise<void>;
  onClose: () => void;
}) {
  const [name, setName] = useState("");
  const [list, setList] = useState("");
  const [modules, setModules] = useState("");
  const [error, setError] = useState<string | null>(null);
  const ready = name.trim() && list.trim() && modules.trim() && !wrong(list) && !wrong(modules);
  const submit = (e: FormEvent) => {
    e.preventDefault();
    if (!ready) return;
    onAdd(name, list, modules).then(onClose, (x) => setError(toIpcError(x).message));
  };
  return (
    <Dialog
      title="Add repository"
      onClose={onClose}
      actions={
        <>
          <Button onClick={onClose}>Cancel</Button>
          <Button variant="primary" type="submit" form="add-repository" disabled={!ready}>
            Add
          </Button>
        </>
      }
    >
      <form id="add-repository" className="flex flex-col gap-3" onSubmit={submit}>
        <TextField
          label="Name"
          placeholder="For example, My church"
          value={name}
          onChange={(e) => setName(e.target.value)}
        />
        <TextField
          label="List folder address"
          placeholder="https://…"
          hint="The folder that holds mods.d.tar.gz"
          error={wrong(list)}
          value={list}
          onChange={(e) => setList(e.target.value)}
        />
        <TextField
          label="Module folder address"
          placeholder="https://…"
          hint="The folder that holds one zip file for each module"
          error={wrong(modules)}
          value={modules}
          onChange={(e) => setModules(e.target.value)}
        />
        {error ? (
          <Banner tone="danger" title="The repository was not added">
            {error}
          </Banner>
        ) : null}
        <p className="muted">
          Only add a repository you trust. The app cannot check that its texts are unaltered.
        </p>
      </form>
    </Dialog>
  );
}
