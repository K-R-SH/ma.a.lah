import { useEffect, useState } from "react";
import { Banner } from "@/components/ds/Banner";
import { Button } from "@/components/ds/Button";
import { Card, CardHead } from "@/components/ds/Card";
import { Chip } from "@/components/ds/Chip";
import { Dialog } from "@/components/ds/Dialog";
import { Icon } from "@/components/ds/Icon";
import { ListRow } from "@/components/ds/ListRow";
import { Progress } from "@/components/ds/Progress";
import { toaster } from "@/components/ds/Toaster";
import {
  useAppInfo,
  useImportModules,
  useInstallState,
  useModules,
  useRemoveModule,
} from "@/hooks/queries";
import { toIpcError } from "@/ipc/api";
import type {
  ImportProgress,
  ImportReport,
  ModuleKind,
  ModuleSummary,
  SkipReason,
} from "@/ipc/types";

const KIND_LABEL: Record<ModuleKind, string> = {
  bible: "Bible",
  lexicon: "Lexicon",
  commentary: "Commentary",
  other: "Other",
};

// The order of the groups in the Installed list.
const KIND_GROUPS: [ModuleKind, string][] = [
  ["bible", "Bibles"],
  ["commentary", "Commentaries"],
  ["lexicon", "Lexicons"],
  ["other", "Other"],
];

// Browsers have no names for some codes SWORD modules use.
const LANGUAGE_NAMES: Record<string, string> = {
  grc: "Greek",
  heb: "Hebrew",
  he: "Hebrew",
  hbo: "Hebrew",
};

export function languageName(code: string): string {
  const known = LANGUAGE_NAMES[code.toLowerCase()];
  if (known) return known;
  try {
    return new Intl.DisplayNames(["en"], { type: "language" }).of(code) ?? code;
  } catch {
    return code;
  }
}

function describe(m: ModuleSummary): string {
  const parts = [KIND_LABEL[m.kind], languageName(m.language), m.licence ?? "No licence stated"];
  if (m.needsKey) parts.push("Needs a key to be read");
  if (m.removeBlock) parts.push(m.removeBlock.message);
  return parts.join(" · ");
}

function ModuleGroups({
  modules,
  onRemove,
}: {
  modules: ModuleSummary[];
  onRemove: (m: ModuleSummary) => void;
}) {
  return KIND_GROUPS.map(([kind, title]) => {
    const group = modules.filter((m) => m.kind === kind);
    if (group.length === 0) return null;
    return (
      <section key={kind} aria-label={title}>
        <h3 className="module-group">{title}</h3>
        {group.map((m) => (
          <ModuleRow key={m.id} m={m} onRemove={onRemove} />
        ))}
      </section>
    );
  });
}

function ModuleRow({ m, onRemove }: { m: ModuleSummary; onRemove: (m: ModuleSummary) => void }) {
  return (
    <ListRow
      title={m.description}
      meta={describe(m)}
      trailing={
        <div className="row-actions">
          {m.included ? <Chip tone="warn">Included</Chip> : null}
          {m.required ? <Chip tone="warn">Required</Chip> : null}
          {m.needsKey ? <Chip tone="warn">Needs a key</Chip> : null}
          <Button
            size="sm"
            disabled={!m.canRemove}
            aria-label={`Remove ${m.description}`}
            onClick={() => onRemove(m)}
          >
            Remove
          </Button>
        </div>
      }
    />
  );
}

const SKIP_TEXT: Record<SkipReason, string> = {
  already_installed: "is already installed",
  unsupported: "is a kind of module this app cannot read",
  conflict: "has files that would replace files already in the library",
};

function importProgressLabel(p: ImportProgress | null): string {
  if (!p) return "Importing…";
  return p.stage === "reading"
    ? `Reading files: ${p.done} of ${p.total}`
    : `Adding modules: ${p.done} of ${p.total}`;
}

/** A bar with a value once the total is known; otherwise one that only shows activity. */
function progressValue(p: ImportProgress | null): { value?: number } {
  return p && p.total > 0 ? { value: (p.done / p.total) * 100 } : {};
}

function ImportResult({ report, onDismiss }: { report: ImportReport; onDismiss: () => void }) {
  const added = report.imported.length;
  const skipped = report.skipped.map((s) => `${s.id} ${SKIP_TEXT[s.reason]}`).join("; ");
  return (
    <Banner
      tone={added > 0 ? "ok" : "warn"}
      title={added > 0 ? `Added ${report.imported.join(", ")}` : "Nothing was added to the library"}
      className="mb-5"
      actions={
        <Button size="sm" onClick={onDismiss}>
          Dismiss
        </Button>
      }
    >
      {skipped ? `Skipped: ${skipped}.` : null}
    </Banner>
  );
}

export function Library() {
  const modules = useModules();
  const info = useAppInfo();
  const install = useInstallState();
  const remove = useRemoveModule();
  const importer = useImportModules();
  const [asking, setAsking] = useState<ModuleSummary | null>(null);

  // All went in: a toast says so, and the list shows the rest. Anything skipped stays on a banner.
  const { report, dismiss } = importer;
  const allAdded = !!report && report.imported.length > 0 && report.skipped.length === 0;
  useEffect(() => {
    if (!report || !allAdded) return;
    toaster.create({ id: "import", type: "success", title: `Added ${report.imported.join(", ")}` });
    dismiss();
  }, [report, allAdded, dismiss]);

  const confirm = () => {
    if (!asking) return;
    remove.mutate(asking.id);
    setAsking(null);
  };

  return (
    <div className="page">
      <h1 className="page__title">Library</h1>

      {install.running && install.progress ? (
        <Progress
          className="mb-5"
          label={`Adding the modules that come with the app: ${install.progress.module} (${install.progress.index} of ${install.progress.total})`}
        />
      ) : null}
      {install.error ? (
        <Banner tone="danger" title="The included modules could not be added" className="mb-5">
          {install.error.message}
        </Banner>
      ) : null}
      {importer.running ? (
        <Progress
          className="mb-5"
          label={importProgressLabel(importer.progress)}
          {...progressValue(importer.progress)}
        />
      ) : null}
      {importer.error ? (
        <Banner
          tone="danger"
          title="Nothing was imported, and the library is unchanged"
          className="mb-5"
          actions={
            <Button size="sm" onClick={importer.dismiss}>
              Dismiss
            </Button>
          }
        >
          {importer.error.message}
        </Banner>
      ) : null}
      {report && !allAdded ? <ImportResult report={report} onDismiss={dismiss} /> : null}
      {remove.isError ? (
        <Banner
          tone="danger"
          title="The module was not removed"
          className="mb-5"
          actions={
            <Button size="sm" onClick={remove.reset}>
              Dismiss
            </Button>
          }
        >
          {toIpcError(remove.error).message}
        </Banner>
      ) : null}

      <div className="page__cols">
        <div className="page__main">
          <Card flush aria-label="Installed">
            <CardHead>Installed</CardHead>
            {modules.isPending ? (
              <p className="module-note" role="status">
                Loading the library…
              </p>
            ) : modules.isError ? (
              <div style={{ padding: "0 18px 18px" }}>
                <Banner tone="danger" title="The library could not be read">
                  {toIpcError(modules.error).message}
                </Banner>
              </div>
            ) : modules.data.length === 0 ? (
              <p className="module-note">No modules are installed.</p>
            ) : (
              <ModuleGroups modules={modules.data} onRemove={setAsking} />
            )}
            <p className="module-note">
              Included modules come with the app. The lexicons are required. A Bible can be removed
              while another Bible remains.
            </p>
          </Card>
        </div>

        <aside className="page__aside" aria-label="Import a module">
          <Card aria-label="Import a module">
            <div>
              <h2 className="label" style={{ marginBottom: 12 }}>
                Import a module
              </h2>
              <div className="import-box__drop">
                <Icon name="upload" size={28} />
                <span>Choose a module .zip file, or a folder that holds modules</span>
                <div className="row-actions">
                  <Button
                    variant="primary"
                    disabled={importer.running}
                    onClick={() => importer.start("zip")}
                  >
                    Choose zip file…
                  </Button>
                  <Button disabled={importer.running} onClick={() => importer.start("folder")}>
                    Choose folder…
                  </Button>
                </div>
              </div>
              <p className="muted" style={{ fontSize: 13, marginTop: 12 }}>
                Modules already in the library are not replaced. Nothing is added if the file is
                damaged or unsafe.
              </p>
            </div>
          </Card>
          {info.data ? (
            <p className="muted" style={{ fontSize: 12, marginTop: 12, wordBreak: "break-all" }}>
              Modules are kept in {info.data.libraryPath}
            </p>
          ) : null}
        </aside>
      </div>

      {asking ? (
        <Dialog
          title={`Remove ${asking.description}?`}
          onClose={() => setAsking(null)}
          actions={
            <>
              <Button onClick={() => setAsking(null)}>Cancel</Button>
              <Button variant="danger" onClick={confirm}>
                Remove
              </Button>
            </>
          }
        >
          <p>
            Its files are deleted from this device.
            {asking.included ? " It comes with the app, but it will not be added again." : ""} You
            can add it again by importing the module.
          </p>
        </Dialog>
      ) : null}
    </div>
  );
}
