import { type ReactNode, useMemo, useState } from "react";
import { useNavigate, useSearchParams } from "react-router-dom";
import { Banner } from "@/components/ds/Banner";
import { Button } from "@/components/ds/Button";
import {
  availableLines,
  InterlinearView,
  interlinearQuote,
} from "@/components/reader/InterlinearView";
import { NoText } from "@/components/reader/NoText";
import { PROBLEM_TITLE } from "@/components/reader/problems";
import { ReaderBar } from "@/components/reader/ReaderBar";
import { useVerseStudy } from "@/components/reader/verseStudy";
import { type Carried, useWordStudy, WordStudyPanel } from "@/components/reader/wordStudy";
import {
  useBooks,
  useInterlinear,
  useModules,
  useReadingState,
  useSettings,
  useUpdateSettings,
} from "@/hooks/queries";
import { useRememberPlace, useShowVerse, useTurnPages } from "@/hooks/reading";
import { type IpcError, toIpcError } from "@/ipc/api";
import { useApi } from "@/ipc/context";
import { BOOK_NAMES } from "@/ipc/generated/BookNames";
import type { InterlinearChapter, InterlinearLine, Place, Settings } from "@/ipc/types";
import { type Look, parseLook, parseVerseParam, readPath } from "@/lib/place";
import { type Dialog, Dialogs, paneLimits } from "@/screens/Parallel";

/** The most versions under one another. */
const MAX_PANES = 6;

/** Why a line under the words cannot be shown in this chapter. */
function whyNoLine(data: InterlinearChapter | undefined, line: InterlinearLine): string | null {
  if (!data || availableLines(data).includes(line)) return null;
  if (line === "grammar") return `${data.panes[0]?.pane.module} has no grammar codes here`;
  return "The lexicon chosen in the word panel has none for these words";
}

/** The Septuagint and other Greek texts number the Old Testament apart from the Hebrew. */
function blankNote(data: InterlinearChapter | undefined, oldTestament: boolean): string | null {
  if (!data || !oldTestament) return null;
  const tagged = data.panes.filter((p) => p.wordData);
  const greek = tagged.filter((p) => p.pane.language === "grc");
  if (greek.length === 0 || greek.length === tagged.length) return null;
  return `${greek.map((p) => p.pane.module).join(", ")} uses Greek numbers and the others Hebrew ones, so their words cannot be matched.`;
}

/**
 * The Reader word by word (`/read/KJV/John/3?with=ASV&view=interlinear`). One version is enough;
 * the others add their words under the first one's.
 */
export function Interlinear({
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
  // Differences are not drawn here, but the choice is carried back to the other views. With one
  // version the address does not hold it, so the remembered choice stands.
  const kept = useReadingState().data?.differences ?? false;
  const differences = also.length > 0 ? parseLook(search).differences : kept;
  const look = useMemo<Look>(() => ({ view: "interlinear", differences }), [differences]);
  const place = useMemo<Place>(
    () => ({
      book,
      chapter: chapterNo,
      ...(range ? { verse: range.from, verseEnd: range.to } : {}),
    }),
    [book, chapterNo, range],
  );
  const versions = useMemo(() => [module, ...also], [module, also]);
  const query = useInterlinear(versions, book, chapterNo);
  const data = query.data;
  const books = useBooks(module);
  const settings = useSettings();
  const { update } = useUpdateSettings();
  const modules = useModules();
  const study = useWordStudy(settings.data?.studyMarks ?? false);
  const [dialog, setDialog] = useState<Dialog>(null);

  const opened = !!data && data.panes[0]?.pane.empty === false;
  useRememberPlace(module, place, opened, also, false, look);
  const { top, faded } = useShowVerse(
    !!data && !!settings.data,
    range,
    `${versions.join(",")}/${book}/${chapterNo}`,
  );
  const go = useMemo(
    () => (to: Place, state?: Carried) => {
      setDialog(null);
      navigate(readPath(module, to, also, look), { state });
    },
    [navigate, module, also, look],
  );
  const chapters = useMemo(() => [{ module, book, chapter: chapterNo }], [module, book, chapterNo]);
  const verses = useVerseStudy(chapters, (at) => interlinearQuote(data, at.verse));
  const words = useMemo(
    () => ({ ...study.words, onVerse: verses.onVerse }),
    [study.words, verses.onVerse],
  );
  useTurnPages(data, dialog === null && !verses.busy, go);
  const found = books.data?.find((b) => b.osis === book);
  const name = found?.name ?? BOOK_NAMES[book] ?? book;
  const title = data?.title ?? `${name} ${chapterNo}`;

  const show = (next: readonly string[], to: Place = place) => {
    setDialog(null);
    navigate(readPath(next[0] ?? module, to, next.slice(1), look));
  };
  const remove = async (id: string) => {
    const left = versions.filter((v) => v !== id);
    const first = left[0];
    if (first && id === versions[0]) show(left, await api.convertPlace(id, first, place));
    else show(left);
  };
  const installed = (modules.data ?? []).filter((m) => m.kind === "bible").map((m) => m.id);
  const { room, why, addReason } = paneLimits(MAX_PANES, versions, installed);
  const untagged = data && !data.panes[0]?.wordData;
  const noText = (
    <NoText
      module={module}
      title={title}
      book={book}
      books={books.data}
      onGo={go}
      onVersion={() => setDialog({ pane: 0 })}
    />
  );

  return (
    <div className="flex min-h-full">
      <div className="@container flex min-w-0 flex-1 flex-col">
        <ReaderBar
          title={title}
          module={module}
          previous={data?.previous ?? null}
          next={data?.next ?? null}
          go={go}
          onGoTo={() => setDialog("go")}
          noWordData={untagged ? `${module} has no Strong's numbers` : undefined}
          noGrammar="The interlinear view shows grammar in a row of its own"
          view={{
            value: look,
            noInterleaved: also.length === 0 ? "Needs another version" : null,
            noInterlinear: null,
            noDifferences: "Not in the interlinear view",
            lines: settings.data && {
              value: settings.data.interlinearLines,
              why: (line) => whyNoLine(data, line),
              onChange: (interlinearLines) => update({ interlinearLines }),
            },
            onChange: (next) => navigate(readPath(module, place, also, next), { replace: true }),
          }}
          layout={{
            parallel: also.length > 0,
            unavailable:
              also.length === 0 && installed.length < 2 ? "Install another Bible to compare" : null,
            onChange: (parallel) => {
              if (!parallel) show([module]);
              else if (also.length === 0) setDialog("manage");
            },
          }}
        />
        <div
          ref={top}
          className="mx-auto w-full max-w-[832px] scroll-mt-[68px] px-5 pt-7 pb-12 sm:px-9"
        >
          <h1 className="sr-only">{title}</h1>
          <Body
            error={query.isError ? toIpcError(query.error) : null}
            data={data}
            settings={settings.data}
            label={`${name} ${chapterNo}`}
            noText={noText}
            onAsk={() => setDialog("go")}
            onVersion={() => setDialog({ pane: 0 })}
            onNormal={() => navigate(readPath(module, place, also), { replace: true })}
            view={(shown, chosen) => (
              <InterlinearView
                data={shown}
                settings={chosen}
                marked={range}
                faded={faded}
                note={blankNote(shown, found?.testament === "ot")}
                onPane={(pane) => setDialog({ pane })}
                add={{ reason: addReason, onClick: () => setDialog("manage") }}
                words={words}
                marks={verses.marks}
              />
            )}
          />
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
        onReplace={(index, id, to) =>
          show(
            versions.map((v, i) => (i === index ? id : v)),
            index === 0 ? to : place,
          )
        }
        onAdd={(id) => show([...versions, id])}
        onRemove={remove}
        onClose={() => setDialog(null)}
      />
    </div>
  );
}

/** The text word by word, or what stands in its place while it loads or when it cannot be had. */
function Body({
  error,
  data,
  settings,
  label,
  noText,
  onAsk,
  onVersion,
  onNormal,
  view,
}: {
  error: IpcError | null;
  data: InterlinearChapter | undefined;
  settings: Settings | undefined;
  label: string;
  noText: ReactNode;
  onAsk: () => void;
  onVersion: () => void;
  onNormal: () => void;
  view: (data: InterlinearChapter, settings: Settings) => ReactNode;
}) {
  if (error?.code === "no_such_book" || data?.panes[0]?.pane.empty) return noText;
  if (error)
    return (
      <Banner
        tone="danger"
        title={PROBLEM_TITLE[error.code] ?? "Could not open this chapter"}
        actions={
          <Button size="sm" onClick={onAsk}>
            Go to a passage
          </Button>
        }
      >
        {error.message}
      </Banner>
    );
  if (!data || !settings)
    return (
      <p className="text-muted" role="status">
        Loading {label}…
      </p>
    );
  const first = data.panes[0];
  if (first && !first.wordData)
    return (
      <Banner
        tone="info"
        title={`${first.pane.module} has no Strong's numbers here`}
        actions={
          <>
            <Button size="sm" onClick={onVersion}>
              Change version
            </Button>
            <Button size="sm" variant="ghost" onClick={onNormal}>
              Show the normal view
            </Button>
          </>
        }
      >
        The interlinear view needs them to know which word is which.
      </Banner>
    );
  return view(data, settings);
}
