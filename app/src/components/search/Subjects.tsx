import { type ReactNode, useRef } from "react";
import { Link } from "react-router-dom";
import { Button } from "@/components/ds/Button";
import { Card } from "@/components/ds/Card";
import { Icon } from "@/components/ds/Icon";
import { Pagination } from "@/components/ds/Pagination";
import { Verse } from "@/components/search/Results";
import { useBooksOf } from "@/hooks/queries";
import { PAGE, useSubjectVerses } from "@/hooks/search";
import { toIpcError } from "@/ipc/api";
import type {
  BibleHeadings,
  ModuleSummary,
  Place,
  Scope,
  SubjectEntry,
  SubjectResults,
  SubjectTopic,
} from "@/ipc/types";
import { readPath } from "@/lib/place";

/** How many subheadings of a topic, and headings of a Bible, are shown before all are asked for. */
const FIRST_ENTRIES = 4;
const FIRST_HEADINGS = 10;

/**
 * Which subheading is open, on which page of its verses, and which lists are shown in full. All
 * of it is kept in the address, so that Back from the Reader finds it.
 */
export interface Opened {
  id: number | null;
  page: number;
  onOpen: (id: number | null) => void;
  onPage: (page: number) => void;
  all: ReadonlySet<string>;
  onAll: (list: string) => void;
}

type Naming = (module: string, place: Place) => string;

/** How a place reads in one of the chosen Bibles. */
function useNaming(bibles: ModuleSummary[]): Naming {
  const books = useBooksOf(bibles.map((b) => b.id));
  return (module, place) => {
    const own = books[bibles.findIndex((b) => b.id === module)];
    const name = own?.find((b) => b.osis === place.book)?.name ?? place.book;
    return `${name} ${place.chapter}:${place.verse}`;
  };
}

/** Nave's topics, each with its subheadings, and then the headings of the Bibles. */
export function Subjects({
  found,
  bibles,
  scope,
  opened,
  page,
  onPage,
  onSee,
  compact,
}: {
  found: SubjectResults;
  /** The Bibles searched. */
  bibles: ModuleSummary[];
  scope: Scope;
  opened: Opened;
  /** The page of topics. */
  page: number;
  onPage: (page: number) => void;
  /** Search for a topic that another says to see also. */
  onSee: (text: string) => void;
  compact: boolean;
}) {
  const name = useNaming(bibles);
  const shown = found.topics.slice((page - 1) * PAGE, page * PAGE);
  return (
    <>
      {found.topics.length > 0 ? (
        <>
          <p className="muted mt-0 text-[13px]">Nave’s Topical Bible is in English.</p>
          <ul className="flex list-none flex-col gap-3 p-0" aria-label="Topics" tabIndex={-1}>
            {shown.map((topic) => (
              <li key={topic.entries[0]?.id}>
                <Topic
                  topic={topic}
                  bibles={bibles}
                  scope={scope}
                  opened={opened}
                  name={name}
                  onSee={onSee}
                  compact={compact}
                />
              </li>
            ))}
          </ul>
        </>
      ) : null}
      {found.topics.length > PAGE ? (
        <Pagination
          label="Pages of topics"
          count={found.topics.length}
          pageSize={PAGE}
          page={page}
          onChange={onPage}
          compact={compact}
        />
      ) : null}
      {found.headings.map((bible) => (
        <Headings key={bible.module} bible={bible} name={name} opened={opened} />
      ))}
    </>
  );
}

function Topic({
  topic,
  bibles,
  scope,
  opened,
  name,
  onSee,
  compact,
}: {
  topic: SubjectTopic;
  bibles: ModuleSummary[];
  scope: Scope;
  opened: Opened;
  name: Naming;
  onSee: (text: string) => void;
  compact: boolean;
}) {
  const list = `t${topic.entries[0]?.id}`;
  const all = opened.all.has(list);
  const entries = all ? topic.entries : topic.entries.slice(0, FIRST_ENTRIES);
  return (
    <Card flush>
      <h2 className="m-0 border-b border-[var(--hairline)] px-4 py-3 font-semibold text-[15px] tracking-[0.04em]">
        {topic.name}
      </h2>
      {entries.map((entry) => (
        <Entry
          key={entry.id}
          entry={entry}
          bibles={bibles}
          scope={scope}
          opened={opened}
          name={name}
          onSee={onSee}
          compact={compact}
        />
      ))}
      {entries.length < topic.entries.length ? (
        <div className="px-2 py-1">
          <Button variant="ghost" onClick={() => opened.onAll(list)}>
            Show all {topic.entries.length} subheadings
          </Button>
        </div>
      ) : null}
    </Card>
  );
}

function Entry({
  entry,
  bibles,
  scope,
  opened,
  name,
  onSee,
  compact,
}: {
  entry: SubjectEntry;
  bibles: ModuleSummary[];
  scope: Scope;
  opened: Opened;
  name: Naming;
  onSee: (text: string) => void;
  compact: boolean;
}) {
  const open = opened.id === entry.id;
  // Some subheadings have no title of their own: the topic's verses come straight under it.
  const title = entry.title || "General";
  // One that only points elsewhere has nothing to open, and no row without a title of its own.
  const row =
    entry.verses === 0 ? (
      entry.title ? (
        <div className="ml-row">
          <span className="ml-row__body">{entry.title}</span>
        </div>
      ) : null
    ) : (
      <button
        type="button"
        className="ml-row ml-row--link w-full border-0 border-[var(--hairline)] border-b text-left text-[15px]"
        // The row's own background would win over a utility class.
        style={open ? { background: "var(--brand-tint)" } : undefined}
        aria-expanded={open}
        onClick={() => opened.onOpen(open ? null : entry.id)}
      >
        <span className={open ? "ml-row__body font-bold" : "ml-row__body"}>{title}</span>{" "}
        <span className="muted text-[13px]">
          {entry.verses === 1 ? "1 verse" : `${entry.verses} verses`}
        </span>
        <Icon name={open ? "up" : "down"} size={16} />
      </button>
    );
  return (
    <>
      {row}
      {open ? (
        <Verses
          id={entry.id}
          bibles={bibles}
          scope={scope}
          opened={opened}
          name={name}
          compact={compact}
        />
      ) : null}
      {entry.see.length > 0 && (open || entry.verses === 0) ? (
        <p className="m-0 flex flex-wrap items-center gap-2 border-b border-[var(--hairline)] px-4 py-2">
          <span className="muted text-[13px]">See also</span>
          {entry.see.map((see) => (
            // Nave writes `PRIEST:- High` for the subheading High of PRIEST.
            <Button
              key={see}
              variant="ghost"
              size="sm"
              onClick={() => onSee(see.replace(/:-/g, " "))}
            >
              {see.replace(/:-/g, ":")}
            </Button>
          ))}
        </p>
      ) : null}
    </>
  );
}

/** The verses of the open subheading, each with the text of every Bible that has it. */
function Verses({
  id,
  bibles,
  scope,
  opened,
  name,
  compact,
}: {
  id: number;
  bibles: ModuleSummary[];
  scope: Scope;
  opened: Opened;
  name: Naming;
  compact: boolean;
}) {
  const list = useRef<HTMLUListElement>(null);
  /** The new page starts at its top, and the focus does not stay on a button that may be off. */
  const turn = (to: number) => {
    opened.onPage(to);
    list.current?.focus({ preventScroll: true });
    list.current?.scrollIntoView?.({ block: "start" });
  };
  const verses = useSubjectVerses(
    bibles.map((b) => b.id),
    id,
    scope,
    opened.page,
  );
  if (verses.isError) return <Note alert>{toIpcError(verses.error).message}</Note>;
  if (!verses.data) return <Note>Opening…</Note>;
  return (
    <div className="border-b border-[var(--hairline)]">
      <ul className="m-0 list-none p-0" aria-label="Verses" tabIndex={-1} ref={list}>
        {verses.data.hits.map((hit) => {
          const [first] = hit.texts;
          if (!first) return null;
          const title = name(first.module, first.place);
          return (
            <li
              key={`${first.module}.${first.place.book}.${first.place.chapter}.${first.place.verse}`}
              className="relative py-2 pr-4 pl-8 hover:bg-[var(--brand-tint)]"
            >
              {hit.texts.map((t, i) => (
                <div key={t.module} className={i > 0 ? "mt-2" : undefined}>
                  <p className="m-0 flex items-center gap-2">
                    {i === 0 ? (
                      // The link covers the verse, so that all of it opens the Reader.
                      <Link
                        to={readPath(first.module, first.place)}
                        className="font-bold text-[var(--brand-strong)] no-underline after:absolute after:inset-0"
                      >
                        {title}
                      </Link>
                    ) : null}
                    <span className="ml-chip ml-chip--muted">{t.module}</span>
                    {i > 0 && name(t.module, t.place) !== title ? (
                      <span className="muted text-[13px]">{name(t.module, t.place)}</span>
                    ) : null}
                  </p>
                  <Verse
                    text={t}
                    language={bibles.find((b) => b.id === t.module)?.language ?? ""}
                  />
                </div>
              ))}
            </li>
          );
        })}
      </ul>
      {verses.data.total > PAGE ? (
        <div className="pb-3">
          <Pagination
            label="Pages of verses"
            count={verses.data.total}
            pageSize={PAGE}
            page={opened.page}
            onChange={turn}
            compact={compact}
          />
        </div>
      ) : null}
    </div>
  );
}

function Note({ children, alert }: { children: ReactNode; alert?: boolean }) {
  return (
    <p className="muted m-0 px-4 py-2" role={alert ? "alert" : "status"}>
      {children}
    </p>
  );
}

/** The headings of one Bible that hold the words, each at its verse. */
function Headings({ bible, name, opened }: { bible: BibleHeadings; name: Naming; opened: Opened }) {
  const all = opened.all.has(`h${bible.module}`);
  const shown = all ? bible.headings : bible.headings.slice(0, FIRST_HEADINGS);
  return (
    <section className="mt-5">
      <h2 className="label">Headings in {bible.module}</h2>
      <ul className="flex list-none flex-col gap-2 p-0" aria-label={`Headings in ${bible.module}`}>
        {shown.map((heading) => (
          <li
            key={`${heading.place.book}.${heading.place.chapter}.${heading.place.verse} ${heading.text}`}
          >
            <Card className="relative hover:bg-[var(--brand-tint)]">
              <Link
                to={readPath(bible.module, heading.place)}
                className="font-bold text-[var(--brand-strong)] no-underline after:absolute after:inset-0"
              >
                {name(bible.module, heading.place)}
              </Link>
              <p className="m-0 font-[family-name:var(--font-serif)] font-semibold text-[15px]">
                {heading.text}
              </p>
            </Card>
          </li>
        ))}
      </ul>
      {shown.length < bible.headings.length ? (
        <Button variant="ghost" onClick={() => opened.onAll(`h${bible.module}`)}>
          Show all {bible.headings.length} headings
        </Button>
      ) : null}
    </section>
  );
}
