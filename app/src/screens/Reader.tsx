import { type ReactNode, useEffect, useMemo, useRef, useState } from "react";
import { Link, Navigate, useNavigate, useParams, useSearchParams } from "react-router-dom";
import { Banner } from "@/components/ds/Banner";
import { Button, IconButton } from "@/components/ds/Button";
import { EmptyState } from "@/components/ds/EmptyState";
import { ChapterView } from "@/components/reader/ChapterView";
import { NavigateDialog } from "@/components/reader/NavigateDialog";
import { VersionDialog } from "@/components/reader/VersionDialog";
import {
  samePlace,
  useBooks,
  useChapter,
  useReadingState,
  useRememberReading,
  useSettings,
} from "@/hooks/queries";
import { toIpcError } from "@/ipc/api";
import type { Chapter, Place } from "@/ipc/types";
import { parseVerseParam, readPath } from "@/lib/place";

/** How long the marked verses stay marked, unless the person prefers no motion. */
const MARK_MS = 2500;

const prefersReducedMotion = () => window.matchMedia("(prefers-reduced-motion: reduce)").matches;

const PROBLEM_TITLE: Record<string, string> = {
  needs_key: "This version is locked",
  unreadable_module: "This version cannot be read",
  no_such_book: "This version has no text for this book",
  invalid_reference: "There is no such chapter",
  module_not_found: "This version is not installed",
};

function Page({ children }: { children: ReactNode }) {
  return <div className="page">{children}</div>;
}

/** `/read` with no place: go to where the person left off. */
function RestorePlace() {
  const state = useReadingState();
  if (state.isPending)
    return (
      <Page>
        <p className="text-muted">Opening…</p>
      </Page>
    );
  if (state.isError)
    return (
      <Page>
        <Banner tone="danger" title="Could not open the Reader">
          {toIpcError(state.error).message}
        </Banner>
      </Page>
    );
  const [module] = state.data.modules;
  if (!module || !state.data.place)
    return (
      <Page>
        <EmptyState icon="library" title="No Bible installed">
          Add a Bible in the{" "}
          <Link to="/library" className="underline">
            Library
          </Link>{" "}
          to start reading.
        </EmptyState>
      </Page>
    );
  return <Navigate replace to={readPath(module, state.data.place)} />;
}

export function Reader() {
  const { module, book, chapter } = useParams();
  const number = Number(chapter);
  if (!module || !book || !Number.isInteger(number)) return <RestorePlace />;
  // A new chapter starts a new screen: scroll, marks and dialogs begin again.
  return (
    <ChapterScreen
      key={`${module}/${book}/${number}`}
      module={module}
      book={book}
      chapter={number}
    />
  );
}

/** Remember where the person is, once the chapter has opened. */
function useRememberPlace(module: string, place: Place, opened: boolean) {
  const reading = useReadingState().data;
  const remember = useRememberReading();
  useEffect(() => {
    if (!opened || !reading) return;
    if (reading.modules[0] === module && samePlace(reading.place, place)) return;
    const others = reading.modules.filter((m) => m !== module);
    remember({ modules: [module, ...others], parallel: reading.parallel, place });
  }, [opened, reading, module, place, remember]);
}

/**
 * Bring the verse into view and mark it for a short time; a chapter opens at its top. Returns
 * whether the mark has faded (with reduced motion it never does).
 */
function useShowVerse(opened: boolean, range: { from: number; to: number } | null) {
  const top = useRef<HTMLDivElement>(null);
  const [faded, setFaded] = useState(false);
  const from = range?.from;
  useEffect(() => {
    if (!opened) return;
    setFaded(false);
    const reduced = prefersReducedMotion();
    const target = from ? document.getElementById(`v${from}`) : top.current;
    target?.scrollIntoView?.({
      block: from ? "center" : "start",
      behavior: reduced ? "auto" : "smooth",
    });
    if (!from || reduced) return;
    const timer = setTimeout(() => setFaded(true), MARK_MS);
    return () => clearTimeout(timer);
  }, [opened, from]);
  return { top, faded };
}

/** Alt+Left and Alt+Right turn the page. */
function useTurnPages(chapter: Chapter | undefined, active: boolean, go: (to: Place) => void) {
  useEffect(() => {
    if (!chapter || !active) return;
    const onKey = (e: KeyboardEvent) => {
      if (!e.altKey) return;
      const to =
        e.key === "ArrowLeft" ? chapter.previous : e.key === "ArrowRight" ? chapter.next : null;
      if (!to) return;
      e.preventDefault();
      go(to);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [chapter, active, go]);
}

function Pager({
  chapter,
  nameOf,
  go,
  label,
}: {
  chapter: Chapter;
  nameOf: (osis: string) => string;
  go: (to: Place) => void;
  label: string;
}) {
  const { previous, next } = chapter;
  const name = (p: Place) => `${nameOf(p.book)} ${p.chapter}`;
  return (
    <nav aria-label={label} className="flex items-center justify-between gap-3">
      <Button icon="left" disabled={!previous} onClick={() => previous && go(previous)}>
        {previous ? name(previous) : "Start"}
      </Button>
      <Button disabled={!next} onClick={() => next && go(next)}>
        {next ? name(next) : "End"}
      </Button>
    </nav>
  );
}

function ChapterScreen({
  module,
  book,
  chapter: chapterNo,
}: {
  module: string;
  book: string;
  chapter: number;
}) {
  const navigate = useNavigate();
  const [search] = useSearchParams();
  const verseParam = search.get("v");
  const range = useMemo(() => parseVerseParam(verseParam), [verseParam]);
  const place = useMemo<Place>(
    () => ({
      book,
      chapter: chapterNo,
      ...(range ? { verse: range.from, verseEnd: range.to } : {}),
    }),
    [book, chapterNo, range],
  );
  const chapter = useChapter(module, book, chapterNo);
  const data = chapter.data;
  const books = useBooks(module);
  const [dialog, setDialog] = useState<"go" | "version" | null>(null);

  const go = useMemo(
    () =>
      (to: Place, version = module) => {
        setDialog(null);
        navigate(readPath(version, to));
      },
    [module, navigate],
  );
  const opened = !!data && !data.empty;
  useRememberPlace(module, place, opened);
  const { top, faded } = useShowVerse(!!data, range);
  useTurnPages(data, dialog === null, go);
  const nameOf = (osis: string) => books.data?.find((b) => b.osis === osis)?.name ?? osis;

  return (
    <div className="page">
      <div ref={top} className="mb-5 flex flex-wrap items-center gap-3">
        <h1 className="page__title w-full sm:mr-auto sm:w-auto" style={{ marginBottom: 0 }}>
          {data?.title ?? `${nameOf(book)} ${chapterNo}`}
        </h1>
        <Button
          size="sm"
          icon="down"
          aria-label={`Version ${module}. Change version`}
          onClick={() => setDialog("version")}
        >
          {module}
        </Button>
        <Button size="sm" icon="search" onClick={() => setDialog("go")}>
          Go to…
        </Button>
        <IconButton
          icon="left"
          label="Previous chapter"
          disabled={!data?.previous}
          onClick={() => data?.previous && go(data.previous)}
        />
        <IconButton
          icon="right"
          label="Next chapter"
          disabled={!data?.next}
          onClick={() => data?.next && go(data.next)}
        />
      </div>

      <ChapterBody
        module={module}
        label={`${nameOf(book)} ${chapterNo}`}
        query={chapter}
        range={range}
        faded={faded}
        onAsk={() => setDialog("go")}
        footer={data ? <Pager chapter={data} nameOf={nameOf} go={go} label="Chapters" /> : null}
      />

      {dialog === "go" ? (
        <NavigateDialog
          module={module}
          current={place}
          onGo={(p) => go(p)}
          onClose={() => setDialog(null)}
        />
      ) : null}
      {dialog === "version" ? (
        <VersionDialog
          module={module}
          place={place}
          onChoose={(m, p) => go(p, m)}
          onClose={() => setDialog(null)}
        />
      ) : null}
    </div>
  );
}

function ChapterBody({
  module,
  label,
  query,
  range,
  faded,
  onAsk,
  footer,
}: {
  module: string;
  label: string;
  query: ReturnType<typeof useChapter>;
  range: { from: number; to: number } | null;
  faded: boolean;
  onAsk: () => void;
  footer: ReactNode;
}) {
  const settings = useSettings();
  if (query.isError) {
    const e = toIpcError(query.error);
    return (
      <Banner
        tone="danger"
        title={PROBLEM_TITLE[e.code] ?? "Could not open this chapter"}
        actions={
          <Button size="sm" onClick={onAsk}>
            Go to a passage
          </Button>
        }
      >
        {e.message}
      </Banner>
    );
  }
  if (settings.isError)
    return (
      <Banner tone="danger" title="Could not load the settings">
        {toIpcError(settings.error).message}
      </Banner>
    );
  if (!query.data || !settings.data)
    return (
      <p className="text-muted" role="status">
        Loading {label}…
      </p>
    );
  if (query.data.empty)
    return (
      <>
        <EmptyState icon="read" title={`${module} has no text for ${query.data.title}`}>
          Another chapter or another version may have it.
        </EmptyState>
        <div className="mt-8">{footer}</div>
      </>
    );
  return (
    <>
      <ChapterView chapter={query.data} opts={{ settings: settings.data, marked: range, faded }} />
      <div className="mt-8">{footer}</div>
    </>
  );
}
