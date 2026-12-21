import { type ReactNode, useEffect, useMemo, useRef, useState } from "react";
import { Link, Navigate, useNavigate, useParams, useSearchParams } from "react-router-dom";
import { Banner } from "@/components/ds/Banner";
import { Button, IconButton } from "@/components/ds/Button";
import { EmptyState } from "@/components/ds/EmptyState";
import { Icon } from "@/components/ds/Icon";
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
  useUpdateSettings,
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
    <div className="flex min-h-full flex-col">
      <ReaderBar
        title={data?.title ?? `${nameOf(book)} ${chapterNo}`}
        module={module}
        previous={data?.previous ?? null}
        next={data?.next ?? null}
        go={go}
        onGoTo={() => setDialog("go")}
        onVersion={() => setDialog("version")}
      />
      <div ref={top} className="mx-auto w-full max-w-[720px] px-5 pt-9 pb-12 sm:px-8">
        <p className="label" style={{ marginBottom: 6 }}>
          {data?.bookName ?? nameOf(book)}
        </p>
        <h1
          aria-label={data?.title ?? `${nameOf(book)} ${chapterNo}`}
          style={{
            font: "600 36px/44px var(--font-display)",
            letterSpacing: "-.01em",
            marginBottom: 16,
          }}
        >
          Chapter {chapterNo}
        </h1>
        <ChapterBody
          module={module}
          label={`${nameOf(book)} ${chapterNo}`}
          query={chapter}
          range={range}
          faded={faded}
          onAsk={() => setDialog("go")}
        />
        {opened ? (
          <EndPager previous={data.previous} next={data.next} nameOf={nameOf} onGo={go} />
        ) : null}
      </div>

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

/** The bar above the text: turn the page, go to a passage, change version, Study marks, settings. */
function ReaderBar({
  title,
  module,
  previous,
  next,
  go,
  onGoTo,
  onVersion,
}: {
  title: string;
  module: string;
  previous: Place | null;
  next: Place | null;
  go: (to: Place) => void;
  onGoTo: () => void;
  onVersion: () => void;
}) {
  const settings = useSettings().data;
  const { update } = useUpdateSettings();
  return (
    <header className="sticky top-0 z-10 flex min-h-[68px] flex-wrap items-center gap-[10px] border-b border-b-[var(--hairline)] bg-surface px-4 py-3 sm:px-6">
      <span className="hidden sm:contents">
        <IconButton
          icon="left"
          variant="secondary"
          label="Previous chapter"
          disabled={!previous}
          onClick={() => previous && go(previous)}
        />
      </span>
      <button
        type="button"
        aria-label={`${title}. Go to a passage`}
        onClick={onGoTo}
        className="inline-flex min-h-11 cursor-pointer items-center gap-2 rounded-[var(--radius-md)] border border-[var(--control-border)] bg-[var(--surface-raised)] px-3.5 text-[17px] leading-6 font-semibold text-ink shadow-[var(--shadow-1)]"
        style={{ fontFamily: "var(--font-display)" }}
      >
        {title}
        <Icon name="down" size={16} />
      </button>
      <span className="hidden sm:contents">
        <IconButton
          icon="right"
          variant="secondary"
          label="Next chapter"
          disabled={!next}
          onClick={() => next && go(next)}
        />
      </span>
      <button
        type="button"
        className="ml-chip cursor-pointer"
        aria-label={`Version ${module}. Change version`}
        onClick={onVersion}
      >
        {module} <Icon name="down" size={14} />
      </button>
      <div className="ml-auto flex items-center gap-[10px]">
        {settings ? (
          <IconButton
            icon="mark"
            label="Study marks"
            title="Study marks"
            aria-pressed={settings.studyMarks}
            onClick={() => update({ studyMarks: !settings.studyMarks })}
          />
        ) : null}
        <Link
          to="/settings"
          className="ml-btn ml-btn--icon"
          aria-label="Text and display settings"
          title="Text and display settings"
        >
          <Icon name="type" />
        </Link>
      </div>
    </header>
  );
}

/** On a phone the bar has no arrows: the chapter ends with the two ways on instead. */
function EndPager({
  previous,
  next,
  nameOf,
  onGo,
}: {
  previous: Place | null;
  next: Place | null;
  nameOf: (osis: string) => string;
  onGo: (to: Place) => void;
}) {
  if (!previous && !next) return null;
  const nameFor = (p: Place) => `${nameOf(p.book)} ${p.chapter}`;
  return (
    <nav aria-label="Chapters" className="mt-9 flex gap-3 sm:hidden">
      {previous ? (
        <Button
          variant="secondary"
          icon="left"
          className="min-w-0 flex-1 justify-center"
          onClick={() => onGo(previous)}
        >
          {nameFor(previous)}
        </Button>
      ) : (
        <span className="flex-1" />
      )}
      {next ? (
        <Button className="min-w-0 flex-1 justify-center" onClick={() => onGo(next)}>
          <span className="inline-flex items-center gap-1.5">
            {nameFor(next)}
            <Icon name="right" size={18} />
          </span>
        </Button>
      ) : (
        <span className="flex-1" />
      )}
    </nav>
  );
}

function ChapterBody({
  module,
  label,
  query,
  range,
  faded,
  onAsk,
}: {
  module: string;
  label: string;
  query: ReturnType<typeof useChapter>;
  range: { from: number; to: number } | null;
  faded: boolean;
  onAsk: () => void;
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
      <EmptyState icon="read" title={`${module} has no text for ${query.data.title}`}>
        Another chapter or another version may have it.
      </EmptyState>
    );
  return (
    <ChapterView chapter={query.data} opts={{ settings: settings.data, marked: range, faded }} />
  );
}
