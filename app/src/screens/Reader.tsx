import { type ReactNode, useMemo, useState } from "react";
import { Link, Navigate, useNavigate, useParams, useSearchParams } from "react-router-dom";
import { Banner } from "@/components/ds/Banner";
import { Button } from "@/components/ds/Button";
import { EmptyState } from "@/components/ds/EmptyState";
import { ChapterView } from "@/components/reader/ChapterView";
import { GrammarKey } from "@/components/reader/GrammarKey";
import { hasGrammar, noGrammarMessage, shownIn } from "@/components/reader/grammar";
import { NavigateDialog } from "@/components/reader/NavigateDialog";
import { NoText } from "@/components/reader/NoText";
import { PROBLEM_TITLE } from "@/components/reader/problems";
import { EndPager, ReaderBar } from "@/components/reader/ReaderBar";
import { VersionDialog } from "@/components/reader/VersionDialog";
import { useVerseStudy } from "@/components/reader/verseStudy";
import { versesOf, verseText } from "@/components/reader/verses";
import { hasWordData, noWordDataMessage } from "@/components/reader/wordData";
import { type Carried, useWordStudy, WordStudyPanel } from "@/components/reader/wordStudy";
import { PHONE, useMediaQuery } from "@/hooks/media";
import { useBooks, useChapter, useModules, useReadingState, useSettings } from "@/hooks/queries";
import { useRememberPlace, useShowVerse, useTurnPages } from "@/hooks/reading";
import { toIpcError } from "@/ipc/api";
import { BOOK_NAMES } from "@/ipc/generated/BookNames";
import type { Chapter, Place, Settings } from "@/ipc/types";
import { PLAIN_LOOK, parseLook, parseVerseParam, parseWithParam, readPath } from "@/lib/place";
import { Interlinear } from "@/screens/Interlinear";
import { Parallel } from "@/screens/Parallel";

/** No other versions beside the one being read. */
const NO_ALSO: readonly string[] = [];

function Page({ children }: { children: ReactNode }) {
  return <div className="page">{children}</div>;
}

/** `/read` with no place: go to where the person left off. */
function RestorePlace() {
  const state = useReadingState();
  const phone = useMediaQuery(PHONE);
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
  const [module, ...others] = state.data.modules;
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
  // Parallel comes back as it was left, when there are still two versions to show.
  const also = state.data.parallel && !phone ? others : [];
  const look = { view: state.data.view, differences: state.data.differences };
  return (
    <Navigate
      replace
      state={{ resume: true }}
      to={readPath(module, state.data.place, also, look)}
    />
  );
}

export function Reader() {
  const { module, book, chapter } = useParams();
  const [search] = useSearchParams();
  const withParam = search.get("with");
  const phone = useMediaQuery(PHONE);
  // A phone reads one version (side by side comes with the phone layout in M4), so `?with=` and the
  // remembered Parallel are left alone there, not lost.
  const wanted = useMemo(() => parseWithParam(withParam, module ?? ""), [withParam, module]);
  const also = phone ? NO_ALSO : wanted;
  const number = Number(chapter);
  if (!module || !book || !Number.isInteger(number)) return <RestorePlace />;
  // A phone reads the text as it is (word by word comes with the phone layout in M4).
  if (!phone && parseLook(search).view === "interlinear")
    return (
      <Interlinear
        key={`${module}/${book}/${number}`}
        module={module}
        also={also}
        book={book}
        chapter={number}
      />
    );
  if (also.length > 0)
    return (
      <Parallel
        key={`${module}/${book}/${number}`}
        module={module}
        also={also}
        book={book}
        chapter={number}
      />
    );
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

/** The reader's own marks on the chapter on show. */
function useChapterVerses(
  module: string,
  book: string,
  chapter: number,
  data: Chapter | undefined,
) {
  const chapters = useMemo(() => [{ module, book, chapter }], [module, book, chapter]);
  return useVerseStudy(chapters, (at) =>
    // A word kept in the panel from another passage has no text here to quote.
    at.book === data?.book && at.chapter === data.chapter ? verseText(data.blocks, at.verse) : "",
  );
}

/** The other versions Parallel opens with: those last shown beside this one, or else another Bible, and how. */
function useParallelStart(module: string) {
  const reading = useReadingState().data;
  const bibles = useModules().data?.filter((m) => m.kind === "bible") ?? [];
  // Parallel starts with the versions last shown beside this one, or else the first other Bible.
  const partners = (reading?.modules ?? []).filter((m) => m !== module).slice(0, 5);
  const firstOther = bibles.find((m) => m.id !== module && !m.needsKey)?.id;
  const start = partners.length > 0 ? partners : firstOther ? [firstOther] : [];
  const look = reading ? { view: reading.view, differences: reading.differences } : PLAIN_LOOK;
  return { start, look };
}

/** The verbs of the chapter, why the Grammar button is dimmed, and the key when it is drawn. */
function useGrammar(data: Chapter | undefined, settings: Settings | undefined) {
  const { shown, versions } = useMemo(
    () =>
      shownIn(
        data ? [{ module: data.module, blocks: data.blocks, rtl: data.direction === "rtl" }] : [],
      ),
    [data],
  );
  const on = !!settings?.studyMarks && settings.grammarMarks;
  return {
    noGrammar:
      data && !data.empty && !hasGrammar(shown, settings?.grammarStyle)
        ? noGrammarMessage(versions)
        : undefined,
    key:
      on && hasGrammar(shown, settings.grammarStyle) ? (
        <GrammarKey shown={shown} style={settings.grammarStyle} />
      ) : null,
  };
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
  const phone = useMediaQuery(PHONE);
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
  const { start, look } = useParallelStart(module);

  const go = useMemo(
    () =>
      (to: Place, version = module, state?: Carried) => {
        setDialog(null);
        navigate(readPath(version, to), { state });
      },
    [module, navigate],
  );
  const opened = !!data && !data.empty;
  useRememberPlace(module, place, opened, NO_ALSO, phone);
  const { top, faded } = useShowVerse(!!data, range, `${module}/${book}/${chapterNo}`);
  const verses = useChapterVerses(module, book, chapterNo, data);
  useTurnPages(data, dialog === null && !verses.busy, go);
  const nameOf = (osis: string) =>
    books.data?.find((b) => b.osis === osis)?.name ?? BOOK_NAMES[osis] ?? osis;
  const settings = useSettings();
  const study = useWordStudy(settings.data?.studyMarks ?? false);
  const title = data?.title ?? `${nameOf(book)} ${chapterNo}`;
  const grammar = useGrammar(data, settings.data);

  return (
    <div className="flex min-h-full">
      <div className="@container flex min-w-0 flex-1 flex-col">
        {/* A chapter opens here, at its very top. */}
        <div ref={top} />
        <ReaderBar
          title={data?.title ?? `${nameOf(book)} ${chapterNo}`}
          module={module}
          previous={data?.previous ?? null}
          next={data?.next ?? null}
          go={go}
          onGoTo={() => setDialog("go")}
          onVersion={() => setDialog("version")}
          view={
            phone
              ? undefined
              : {
                  value: PLAIN_LOOK,
                  noInterleaved: "Needs another version",
                  noInterlinear:
                    data && !data.empty && !hasWordData(data.blocks)
                      ? `${module} has no Strong's numbers`
                      : null,
                  noDifferences: "Needs another version",
                  onChange: (next) =>
                    next.view === "interlinear" &&
                    navigate(readPath(module, place, NO_ALSO, next), { replace: true }),
                }
          }
          noWordData={
            data && !data.empty && !hasWordData(data.blocks)
              ? noWordDataMessage([module])
              : undefined
          }
          noGrammar={grammar.noGrammar}
          below={grammar.key}
          layout={{
            parallel: false,
            unavailable: start.length === 0 ? "Install another Bible to compare" : null,
            onChange: (parallel) => parallel && navigate(readPath(module, place, start, look)),
          }}
        />
        <div className="mx-auto w-full max-w-[720px] px-5 pt-9 pb-12 sm:px-8">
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
            study={study}
            verses={verses}
            onAsk={() => setDialog("go")}
            noText={
              <NoText
                module={module}
                title={title}
                book={book}
                books={books.data}
                onGo={go}
                onVersion={() => setDialog("version")}
              />
            }
          />
          {opened ? (
            <EndPager previous={data.previous} next={data.next} nameOf={nameOf} onGo={go} />
          ) : null}
        </div>
        <WordStudyPanel
          study={study}
          title={title}
          module={module}
          onVerse={(to, carried) => go(to, module, carried)}
          onAddNote={verses.addNoteAt}
        />
      </div>
      {verses.layer}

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
  study,
  verses,
  onAsk,
  noText,
}: {
  verses: ReturnType<typeof useVerseStudy>;
  noText: ReactNode;
  module: string;
  label: string;
  query: ReturnType<typeof useChapter>;
  range: { from: number; to: number } | null;
  faded: boolean;
  study: ReturnType<typeof useWordStudy>;
  onAsk: () => void;
}) {
  const settings = useSettings();
  if (query.isError) {
    const e = toIpcError(query.error);
    // A version without this book is not a fault: it gets the same page as a missing chapter.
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
  if (query.data.empty) return noText;
  return (
    <ChapterView
      chapter={query.data}
      opts={{
        settings: settings.data,
        marked: range,
        faded,
        verses: versesOf(verses.marks, module, query.data.book, () => query.data.chapter),
        study: {
          selected: study.words.selected,
          highlight: study.words.highlight,
          group: module,
          scope: module,
        },
      }}
      words={{ ...study.words, onVerse: verses.onVerse }}
    />
  );
}
