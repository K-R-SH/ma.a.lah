import { useState } from "react";
import { Banner } from "@/components/ds/Banner";
import { Button } from "@/components/ds/Button";
import { Card, CardHead } from "@/components/ds/Card";
import { Chip } from "@/components/ds/Chip";
import { EmptyState } from "@/components/ds/EmptyState";
import { TextField } from "@/components/ds/Field";
import { ListRow } from "@/components/ds/ListRow";
import { Pagination } from "@/components/ds/Pagination";
import { Progress } from "@/components/ds/Progress";
import { SegmentedControl } from "@/components/ds/SegmentedControl";
import { Select } from "@/components/ds/Select";
import type { Unreached, useDownload } from "@/hooks/downloads";
import { PHONE, useMediaQuery } from "@/hooks/media";
import type { Catalog, CatalogEntry, Repository } from "@/ipc/types";
import { languageName } from "@/lib/language";
import { Downloading } from "./Download";
import { dateText, sizeText } from "./format";

const PAGE = 25;
const ALL = "all";

type Kind = typeof ALL | "bible" | "lexicon";

interface Chosen {
  kind: Kind;
  from: string;
  language: string;
  find: string;
}

interface Row {
  repository: Repository;
  entry: CatalogEntry;
}

/** What the enabled repositories offer, with filters and the one download. */
export function Available({
  repositories,
  catalogs,
  loading,
  asking,
  unreached,
  download,
  onDownload,
  onRefresh,
}: {
  /** The repositories that are on. */
  repositories: Repository[];
  catalogs: Catalog[];
  /** The saved lists are being read. */
  loading: boolean;
  /** Repositories being asked over the network. */
  asking: string[];
  unreached: Unreached[];
  download: ReturnType<typeof useDownload>;
  onDownload: (row: Row) => void;
  onRefresh: (ids: string[]) => void;
}) {
  const [{ kind, from, language, find }, setFilters] = useState<Chosen>({
    kind: ALL,
    from: ALL,
    language: languageName("en"),
    find: "",
  });
  const [page, setPage] = useState(1);

  const rows: Row[] = repositories.flatMap((repository) =>
    (catalogs.find((c) => c.repository === repository.id)?.entries ?? []).map((entry) => ({
      repository,
      entry,
    })),
  );
  // By the name shown: several codes can stand for one language.
  const languages = [...new Set(rows.map((r) => languageName(r.entry.language)))].sort((a, b) =>
    a.localeCompare(b),
  );
  // A list with nothing in English starts on everything.
  const chosen = language === ALL || languages.includes(language) ? language : ALL;
  const source = repositories.some((r) => r.id === from) ? from : ALL;
  const words = find.trim().toLowerCase();
  const found = rows
    .filter(
      ({ repository, entry }) =>
        (kind === ALL || entry.kind === kind) &&
        (source === ALL || repository.id === source) &&
        (chosen === ALL || languageName(entry.language) === chosen) &&
        (!words ||
          entry.description.toLowerCase().includes(words) ||
          entry.id.toLowerCase().includes(words)),
    )
    .sort((a, b) => a.entry.description.localeCompare(b.entry.description));
  const at = Math.min(page, Math.max(1, Math.ceil(found.length / PAGE)));
  const none = unreached.filter(
    (u) => repositories.some((r) => r.id === u.id) && !catalogs.some((c) => c.repository === u.id),
  );
  const dates = catalogs
    .filter((c) => repositories.some((r) => r.id === c.repository))
    .map((c) => c.fetchedAt);

  const clear = () => {
    setFilters({ kind: ALL, from: ALL, language: ALL, find: "" });
    setPage(1);
  };

  return (
    <Card flush aria-label="Available to download">
      <CardHead>Available to download</CardHead>

      <Messages
        repositories={repositories}
        catalogs={catalogs}
        asking={asking}
        unreached={rows.length > 0 ? none : []}
        download={download}
        onRefresh={onRefresh}
      />
      <Unshown
        download={download}
        repositories={repositories}
        rows={found.slice((at - 1) * PAGE, at * PAGE)}
      />

      {repositories.length === 0 ? (
        <EmptyState icon="download" title="All repositories are off">
          Turn a repository on to see what you can download.
        </EmptyState>
      ) : loading ? (
        <p className="module-note" role="status">
          Reading the saved lists…
        </p>
      ) : rows.length === 0 ? (
        asking.length > 0 ? null : (
          <NoList tried={none.length > 0} onGet={() => onRefresh(repositories.map((r) => r.id))} />
        )
      ) : (
        <>
          <Filters
            repositories={repositories}
            languages={languages}
            value={{ kind, from: source, language: chosen, find }}
            onChange={(next) => {
              setFilters((now) => ({ ...now, ...next }));
              setPage(1);
            }}
          />
          <Offers
            found={found}
            page={at}
            onPage={setPage}
            onClear={clear}
            download={download}
            onDownload={onDownload}
          />
          <p className="module-note">
            One download runs at a time.
            {dates.length > 0 ? ` Lists saved ${dateText(Math.min(...dates))}.` : ""} Commentaries
            and books are not listed yet.
          </p>
        </>
      )}
    </Card>
  );
}

/**
 * The running download, when no row shows it (its repository was turned off, or the filters or the
 * page leave it out), so that it can still be cancelled. An update also shows in the Installed list.
 */
function Unshown({
  download,
  repositories,
  rows,
}: {
  download: ReturnType<typeof useDownload>;
  repositories: Repository[];
  rows: Row[];
}) {
  const { running } = download;
  if (!running) return null;
  const on = repositories.some((r) => r.id === running.repository);
  const row = rows.some((r) => r.repository.id === running.repository && r.entry.id === running.id);
  if (on && (running.update || row)) return null;
  return (
    <div className="flex flex-wrap items-center gap-3 px-[18px] pb-3">
      <span>{`Downloading ${running.name}`}</span>
      <Downloading name={running.name} percent={download.percent} onCancel={download.cancel} />
    </div>
  );
}

/** Nothing has been saved yet. */
function NoList({ tried, onGet }: { tried: boolean; onGet: () => void }) {
  return (
    <EmptyState
      icon="download"
      title="No list yet"
      actions={
        <Button size="sm" onClick={onGet}>
          {tried ? "Try again" : "Get the lists"}
        </Button>
      }
    >
      {tried
        ? "The repositories cannot be reached, and none has been loaded before. You can still import a module from a file."
        : "See what the repositories offer. This needs the internet."}
    </EmptyState>
  );
}

/** A page of the modules that pass the filters. */
function Offers({
  found,
  page,
  onPage,
  onClear,
  download,
  onDownload,
}: {
  found: Row[];
  page: number;
  onPage: (page: number) => void;
  onClear: () => void;
  download: ReturnType<typeof useDownload>;
  onDownload: (row: Row) => void;
}) {
  const phone = useMediaQuery(PHONE);
  if (found.length === 0)
    return (
      <EmptyState
        icon="download"
        title="Nothing matches"
        actions={
          <Button size="sm" onClick={onClear}>
            Clear filters
          </Button>
        }
      >
        No Bible or lexicon matches these filters.
      </EmptyState>
    );
  return (
    <>
      {found.slice((page - 1) * PAGE, page * PAGE).map((row) => (
        <OfferRow
          key={`${row.repository.id}/${row.entry.id}`}
          row={row}
          download={download}
          onDownload={onDownload}
        />
      ))}
      {found.length > PAGE ? (
        <div className="pb-3">
          <Pagination
            label="Pages of modules"
            count={found.length}
            pageSize={PAGE}
            page={page}
            onChange={onPage}
            compact={phone}
          />
        </div>
      ) : null}
    </>
  );
}

const namesOf = (repositories: Repository[], ids: string[]) =>
  repositories
    .filter((r) => ids.includes(r.id))
    .map((r) => r.name)
    .join(" and ");

/** What is being asked, and what went wrong. */
function Messages({
  repositories,
  catalogs,
  asking,
  unreached,
  download,
  onRefresh,
}: {
  repositories: Repository[];
  catalogs: Catalog[];
  asking: string[];
  unreached: Unreached[];
  download: ReturnType<typeof useDownload>;
  onRefresh: (ids: string[]) => void;
}) {
  const stale = catalogs.filter(
    (c) => c.refreshError && repositories.some((r) => r.id === c.repository),
  );
  const { failed } = download;
  // A repository turned off meanwhile is still being asked, but is no longer spoken of.
  const asked = namesOf(repositories, asking);
  return (
    <div className="flex flex-col gap-3 px-[18px]">
      {asked ? <Progress className="mb-3" label={`Getting the list from ${asked}…`} /> : null}
      {stale.map((c) => (
        <Banner
          key={c.repository}
          tone="warn"
          title={`${namesOf(repositories, [c.repository])} cannot be reached`}
          actions={
            <Button size="sm" onClick={() => onRefresh([c.repository])}>
              Try again
            </Button>
          }
        >
          Showing the list saved on {dateText(c.fetchedAt)}. Installed modules still work.
        </Banner>
      ))}
      {unreached.map((u) => (
        <Banner
          key={u.id}
          tone="warn"
          title={`${namesOf(repositories, [u.id])} has no list yet`}
          actions={
            <Button size="sm" onClick={() => onRefresh([u.id])}>
              Try again
            </Button>
          }
        >
          {u.message}
        </Banner>
      ))}
      {failed ? (
        <Banner
          tone="danger"
          title={`${failed.name} was not ${failed.update ? "updated" : "downloaded"}`}
          actions={
            <>
              <Button
                size="sm"
                disabled={!!download.running}
                onClick={() => download.start(failed)}
              >
                Try again
              </Button>
              <Button size="sm" variant="ghost" onClick={download.dismiss}>
                Dismiss
              </Button>
            </>
          }
        >
          {failed.error.message} Your library is unchanged.
        </Banner>
      ) : null}
    </div>
  );
}

function Filters({
  repositories,
  languages,
  value,
  onChange,
}: {
  repositories: Repository[];
  languages: string[];
  value: Chosen;
  onChange: (next: Partial<Chosen>) => void;
}) {
  return (
    <div className="flex flex-wrap items-end gap-3 px-[18px] py-3">
      <SegmentedControl
        label="Kind of module"
        value={value.kind}
        onChange={(kind) => onChange({ kind })}
        options={[
          { value: ALL, label: "All" },
          { value: "bible", label: "Bibles" },
          { value: "lexicon", label: "Lexicons" },
        ]}
      />
      <Select
        label="Repository"
        value={value.from}
        onChange={(from) => onChange({ from })}
        options={[
          { value: ALL, label: "All repositories" },
          ...repositories.map((r) => ({ value: r.id, label: r.name })),
        ]}
      />
      <Select
        label="Language"
        value={value.language}
        onChange={(language) => onChange({ language })}
        options={[
          { value: ALL, label: "All languages" },
          ...languages.map((l) => ({ value: l, label: l })),
        ]}
      />
      <TextField
        label="Find"
        className="min-w-[200px] flex-1"
        placeholder="Name or abbreviation"
        value={value.find}
        onChange={(e) => onChange({ find: e.target.value })}
      />
    </div>
  );
}

const UNUSABLE = {
  needs_key: "Needs a key",
  unreadable_format: "Format not read yet",
} as const;

function OfferRow({
  row,
  download,
  onDownload,
}: {
  row: Row;
  download: ReturnType<typeof useDownload>;
  onDownload: (row: Row) => void;
}) {
  const { entry, repository } = row;
  const { running } = download;
  const meta = [
    entry.kind === "bible" ? "Bible" : "Lexicon",
    languageName(entry.language),
    entry.sizeBytes === null ? null : sizeText(entry.sizeBytes),
    entry.licence ?? "No licence stated",
    repository.name,
  ]
    .filter(Boolean)
    .join(" · ");
  const mine = running?.id === entry.id && running.repository === repository.id;
  return (
    <ListRow
      className="module-row"
      title={entry.description}
      meta={meta}
      trailing={
        <div className="row-actions">
          {mine ? (
            <Downloading
              name={entry.description}
              percent={download.percent}
              onCancel={download.cancel}
            />
          ) : entry.state === "not_installed" ? (
            <Button
              size="sm"
              variant="primary"
              icon="download"
              disabled={!!running}
              aria-label={`Download ${entry.description} from ${repository.name}`}
              onClick={() => onDownload(row)}
            >
              Download
            </Button>
          ) : entry.state === "installed" ? (
            <Chip tone="ok">Installed</Chip>
          ) : entry.state === "update_available" ? (
            <Chip tone="warn">Update available</Chip>
          ) : (
            <Chip tone="muted">{UNUSABLE[entry.state]}</Chip>
          )}
        </div>
      }
    />
  );
}
