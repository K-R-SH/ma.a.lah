import { type ReactNode, useMemo, useRef, useState } from "react";
import { useNavigate, useSearchParams } from "react-router-dom";
import { Banner } from "@/components/ds/Banner";
import { Button } from "@/components/ds/Button";
import { GrammarKey } from "@/components/reader/GrammarKey";
import { hasGrammar, noGrammarMessage, shownIn } from "@/components/reader/grammar";
import { Interleaved } from "@/components/reader/Interleaved";
import { NavigateDialog } from "@/components/reader/NavigateDialog";
import { NoText } from "@/components/reader/NoText";
import { MIN_PANE_PX, ParallelGrid } from "@/components/reader/ParallelGrid";
import { PROBLEM_TITLE } from "@/components/reader/problems";
import { ReaderBar } from "@/components/reader/ReaderBar";
import { VersionDialog } from "@/components/reader/VersionDialog";
import { VersionsDialog } from "@/components/reader/VersionsDialog";
import { useVerseStudy } from "@/components/reader/verseStudy";
import { type ChapterRef, chapterKey, verseText } from "@/components/reader/verses";
import { hasWordData, noWordDataMessage } from "@/components/reader/wordData";
import { type Carried, useWordStudy, WordStudyPanel } from "@/components/reader/wordStudy";
import type { VerseRef } from "@/components/reader/words";
import { useElementWidth } from "@/hooks/media";
import { useBooks, useModules, useParallel, useSettings, useUpdateSettings } from "@/hooks/queries";
import { useRememberPlace, useShowVerse, useTurnPages } from "@/hooks/reading";
import { toIpcError } from "@/ipc/api";
import { useApi } from "@/ipc/context";
import { BOOK_NAMES } from "@/ipc/generated/BookNames";
import type { ParallelChapter, Place, Settings } from "@/ipc/types";
import { canCompare, type Look, parseLook, parseVerseParam, readPath } from "@/lib/place";
import { cn } from "@/lib/utils";

/** The most versions side by side. */
const MAX_PANES = 6;

export type Dialog = "go" | "manage" | { pane: number } | null;

/** Every chapter that a version on show has verses from, in its own numbering. */
function chaptersOf(data: ParallelChapter | undefined): ChapterRef[] {
  const found = new Map<string, ChapterRef>();
  for (const [p, pane] of (data?.panes ?? []).entries()) {
    for (const row of data?.rows ?? []) {
      const cell = row.cells[p];
      if (cell?.kind !== "text") continue;
      for (const chapter of cell.chapters) {
        const at = { module: pane.module, book: cell.book, chapter };
        found.set(chapterKey(at), at);
      }
    }
  }
  return [...found.values()];
}

/** The words of a verse of one of the versions on show. */
function quoteOf(data: ParallelChapter | undefined, at: VerseRef): string {
  const p = data?.panes.findIndex((pane) => pane.module === at.module) ?? -1;
  for (const row of data?.rows ?? []) {
    const cell = row.cells[p];
    if (cell?.kind !== "text" || cell.book !== at.book) continue;
    if (cell.verses.some((v, i) => v === at.verse && cell.chapters[i] === at.chapter))
      return verseText(cell.blocks, at.verse);
  }
  return "";
}

/** Where the versions go: the first one is in the path and the others after it. */
const pathOf = (versions: readonly string[], place: Place, look: Look) =>
  readPath(versions[0] ?? "", place, versions.slice(1), look);

/** The versions on show that have text here, when none of them has word data in it. */
function untagged(data: ParallelChapter, count: number): string[] {
  const panes = data.panes.slice(0, count).flatMap((pane, p) => {
    const blocks = data.rows.flatMap((r) => {
      const cell = r.cells[p];
      return cell?.kind === "text" ? cell.blocks : [];
    });
    return blocks.length > 0 ? [{ module: pane.module, tagged: hasWordData(blocks) }] : [];
  });
  return panes.some((p) => p.tagged) ? [] : panes.map((p) => p.module);
}

const LINES_HIDDEN = "Study lines are hidden while differences are shown";

/** Why the Study marks button is dimmed, if it is. */
function whyNoWordData(hidden: boolean, data: ParallelChapter | undefined, count: number) {
  if (hidden) return LINES_HIDDEN;
  return data ? noWordDataMessage(untagged(data, count)) : undefined;
}

/**
 * The grammar of the panes on show: the verbs for the key, why the Grammar button is dimmed,
 * and whether the key is drawn.
 */
function useGrammar(
  data: ParallelChapter | undefined,
  count: number,
  settings: Settings | undefined,
  hidden: boolean,
) {
  const { shown, versions } = useMemo(
    () =>
      shownIn(
        (data?.panes.slice(0, count) ?? []).map((pane, p) => ({
          module: pane.module,
          rtl: pane.direction === "rtl",
          blocks: (data?.rows ?? []).flatMap((r) => {
            const cell = r.cells[p];
            return cell?.kind === "text" ? cell.blocks : [];
          }),
        })),
      ),
    [data, count],
  );
  const none =
    data && !hasGrammar(shown, settings?.grammarStyle) ? noGrammarMessage(versions) : undefined;
  const on = !hidden && !!settings?.studyMarks && settings.grammarMarks;
  return {
    noGrammar: hidden ? LINES_HIDDEN : none,
    key:
      on && hasGrammar(shown, settings.grammarStyle) ? (
        <GrammarKey shown={shown} style={settings.grammarStyle} />
      ) : null,
  };
}

/** Why the text cannot be shown word by word: the first version has no numbers to go by. */
function noWordByWord(data: ParallelChapter | undefined): string | null {
  const first = data && untagged(data, 1)[0];
  return first ? `${first} has no Strong's numbers` : null;
}

/** Why differences cannot be shown, or `null` when some version can be compared. */
function noComparison(data: ParallelChapter | undefined): string | null {
  const first = data?.panes[0];
  if (!data || !first || canCompare(data.panes)) return null;
  return `No other version is in the language of ${first.module}`;
}

/** The marks of the differences view are lines too: Study marks' own can give way to them. */
function linesHidden(
  look: Look,
  settings: Settings | undefined,
  data: ParallelChapter | undefined,
) {
  return (
    look.differences &&
    !!settings?.studyMarks &&
    settings.differencesHideStudy &&
    !!data &&
    canCompare(data.panes)
  );
}

/** The View menu's "Hide Study lines", offered while Study marks are on. */
function studyLinesChoice(
  settings: Settings | undefined,
  update: (change: Partial<Settings>) => void,
) {
  if (!settings?.studyMarks) return undefined;
  return {
    hidden: settings.differencesHideStudy,
    onChange: (differencesHideStudy: boolean) => update({ differencesHideStudy }),
  };
}

/** How many panes fit, and what stops another from being added (`null` when nothing does). */
export function paneLimits(fit: number, versions: readonly string[], installed: readonly string[]) {
  const room = Math.min(MAX_PANES, fit);
  const why =
    fit < MAX_PANES
      ? `No room for another pane: each needs ${MIN_PANE_PX} px.`
      : "Six versions is the most.";
  const everyone = installed.length > 0 && installed.every((id) => versions.includes(id));
  const addReason = everyone
    ? "Every installed Bible is already shown."
    : versions.length >= room
      ? why
      : null;
  return { room, why, addReason };
}

/**
 * The Reader with several versions side by side (`/read/BSB/John/3?with=KJV,WEB`). The first
 * version is the one the place belongs to; the others follow it verse for verse. How many panes
 * are drawn depends on the width of the window, and the rest stay in the address.
 */
export function Parallel({
  module,
  also,
  book,
  chapter: chapterNo,
}: {
  module: string;
  also: readonly string[];
  book: string;
  chapter: number;
}) {
  const api = useApi();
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
  const versions = useMemo(() => [module, ...also], [module, also]);
  const box = useRef<HTMLDivElement>(null);
  const width = useElementWidth(box);
  const viewParam = search.get("view");
  const diffParam = search.get("diff");
  const look = useMemo(
    () => parseLook(new URLSearchParams({ view: viewParam ?? "", diff: diffParam ?? "" })),
    [viewParam, diffParam],
  );
  const stacked = look.view === "interleaved";
  // Stacked line by line, every version fits; side by side, the window's width decides.
  const fit = stacked
    ? MAX_PANES
    : Math.min(MAX_PANES, Math.max(1, Math.floor(width / MIN_PANE_PX)));
  const count = Math.min(fit, versions.length);

  const query = useParallel(versions, book, chapterNo, look.differences);
  const data = query.data;
  const books = useBooks(module);
  const settings = useSettings();
  const { update } = useUpdateSettings();
  const modules = useModules();
  const study = useWordStudy(settings.data?.studyMarks ?? false);
  const [dialog, setDialog] = useState<Dialog>(null);

  const opened = !!data && data.panes[0]?.empty === false;
  useRememberPlace(module, place, opened, also, false, look);
  const { top, faded } = useShowVerse(!!data, range, `${versions.join(",")}/${book}/${chapterNo}`);
  const go = useMemo(
    () => (to: Place, state?: Carried) => {
      setDialog(null);
      navigate(pathOf(versions, to, look), { state });
    },
    [navigate, versions, look],
  );
  const chapters = useMemo(() => chaptersOf(data), [data]);
  const verses = useVerseStudy(chapters, (at) => quoteOf(data, at));
  const words = useMemo(
    () => ({ ...study.words, onVerse: verses.onVerse }),
    [study.words, verses.onVerse],
  );
  useTurnPages(data, dialog === null && !verses.busy, go);
  const nameOf = (osis: string) =>
    books.data?.find((b) => b.osis === osis)?.name ?? BOOK_NAMES[osis] ?? osis;
  const title = data?.title ?? `${nameOf(book)} ${chapterNo}`;

  const show = (next: readonly string[], to: Place = place) => {
    setDialog(null);
    navigate(pathOf(next, to, look));
  };
  const replace = (index: number, id: string, to: Place) =>
    show(
      versions.map((v, i) => (i === index ? id : v)),
      index === 0 ? to : place,
    );
  const remove = async (id: string) => {
    const left = versions.filter((v) => v !== id);
    const first = left[0];
    if (first && id === versions[0]) {
      // The place belongs to the first version: carry it over to the one that takes its place.
      show(left, await api.convertPlace(id, first, place));
    } else {
      show(left);
    }
  };

  const hidden = linesHidden(look, settings.data, data);
  // The lines under each other show every version, however narrow the window is.
  const grammar = useGrammar(data, stacked ? versions.length : count, settings.data, hidden);

  const installed = (modules.data ?? []).filter((m) => m.kind === "bible").map((m) => m.id);
  const { room, why, addReason } = paneLimits(fit, versions, installed);

  return (
    <div className="flex min-h-full">
      <div className="@container flex min-w-0 flex-1 flex-col">
        {/* A chapter opens here, at its very top. */}
        <div ref={top} />
        <ReaderBar
          title={title}
          module={module}
          previous={data?.previous ?? null}
          next={data?.next ?? null}
          go={go}
          onGoTo={() => setDialog("go")}
          noWordData={whyNoWordData(hidden, data, count)}
          noGrammar={grammar.noGrammar}
          below={grammar.key}
          view={{
            value: look,
            noInterleaved: null,
            noInterlinear: noWordByWord(data),
            noDifferences: noComparison(data),
            studyLines: studyLinesChoice(settings.data, update),
            // The place stays, and Back does not step through the layouts.
            onChange: (next) => navigate(pathOf(versions, place, next), { replace: true }),
          }}
          layout={{
            parallel: true,
            unavailable: null,
            onChange: (parallel) => {
              if (!parallel) navigate(readPath(module, place));
            },
          }}
        />
        <div
          // Five and six panes need more than the usual page; fewer keep their lines short.
          className={cn(
            "mx-auto w-full px-5 pt-7 pb-12 sm:px-9",
            stacked ? "max-w-[832px]" : versions.length >= 5 ? "max-w-[1920px]" : "max-w-[1680px]",
          )}
        >
          <div ref={box}>
            <h1 className="sr-only">{title}</h1>
            {count < versions.length ? (
              <Banner
                tone="info"
                title={`Only ${count} of ${versions.length} versions fit`}
                className="mb-3"
              >
                Widen the window to see the rest, or take a version away.
              </Banner>
            ) : null}
            <Body
              query={query}
              data={data}
              ready={!!settings.data}
              label={`${nameOf(book)} ${chapterNo}`}
              onAsk={() => setDialog("go")}
              noText={
                <NoText
                  module={module}
                  title={title}
                  book={book}
                  books={books.data}
                  onGo={go}
                  onVersion={() => setDialog({ pane: 0 })}
                />
              }
            >
              {data && settings.data && stacked ? (
                <Interleaved
                  data={data}
                  settings={settings.data}
                  differences={look.differences}
                  marked={range}
                  faded={faded}
                  onPane={(index) => setDialog({ pane: index })}
                  add={{ reason: addReason, onClick: () => setDialog("manage") }}
                  words={words}
                  marks={verses.marks}
                />
              ) : data && settings.data ? (
                <ParallelGrid
                  key={count}
                  data={data}
                  count={count}
                  settings={settings.data}
                  differences={look.differences}
                  marked={range}
                  faded={faded}
                  onPane={(index) => setDialog({ pane: index })}
                  add={{ reason: addReason, onClick: () => setDialog("manage") }}
                  words={words}
                  marks={verses.marks}
                />
              ) : null}
            </Body>
          </div>
        </div>
        <WordStudyPanel
          study={study}
          title={title}
          module={module}
          onVerse={go}
          onAddNote={verses.addNoteAt}
        />
      </div>
      {verses.layer}

      <Dialogs
        dialog={dialog}
        module={module}
        versions={versions}
        place={place}
        room={room}
        why={why}
        onGo={go}
        onReplace={replace}
        onAdd={(id) => show([...versions, id])}
        onRemove={remove}
        onClose={() => setDialog(null)}
      />
    </div>
  );
}

/** Whichever dialog is open: go to a passage, change one version, or add and remove versions. */
export function Dialogs({
  dialog,
  module,
  versions,
  place,
  room,
  why,
  onGo,
  onReplace,
  onAdd,
  onRemove,
  onClose,
}: {
  dialog: Dialog;
  module: string;
  versions: readonly string[];
  place: Place;
  room: number;
  why: string;
  onGo: (to: Place) => void;
  onReplace: (pane: number, id: string, to: Place) => void;
  onAdd: (id: string) => void;
  onRemove: (id: string) => Promise<void>;
  onClose: () => void;
}) {
  if (dialog === "go")
    return <NavigateDialog module={module} current={place} onGo={onGo} onClose={onClose} />;
  if (dialog === "manage")
    return (
      <VersionsDialog
        shown={versions}
        room={room}
        why={why}
        onAdd={onAdd}
        onRemove={onRemove}
        onClose={onClose}
      />
    );
  if (dialog)
    return (
      <VersionDialog
        module={versions[dialog.pane] ?? module}
        place={place}
        taken={versions}
        convert={dialog.pane === 0}
        onChoose={(id, to) => onReplace(dialog.pane, id, to)}
        // The last version on show cannot be taken away.
        {...(versions.length > 1
          ? { onStop: () => onRemove(versions[dialog.pane] ?? module) }
          : {})}
        onClose={onClose}
      />
    );
  return null;
}

/** What stands in place of the panes while they load, or when they cannot be had. */
function Body({
  query,
  data,
  ready,
  label,
  onAsk,
  noText,
  children,
}: {
  noText: ReactNode;
  query: { isError: boolean; error: unknown };
  data: ParallelChapter | undefined;
  ready: boolean;
  label: string;
  onAsk: () => void;
  children: ReactNode;
}) {
  if (query.isError) {
    const e = toIpcError(query.error);
    if (e.code === "no_such_book") return noText;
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
  if (!data || !ready)
    return (
      <p className="text-muted" role="status">
        Loading {label}…
      </p>
    );
  if (data.panes[0]?.empty) return noText;
  return children;
}
