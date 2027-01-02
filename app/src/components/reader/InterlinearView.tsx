import { useMemo } from "react";
import { Button } from "@/components/ds/Button";
import { Icon } from "@/components/ds/Icon";
import { InfoPopover } from "@/components/ds/InfoPopover";
import { Blocks, isHidden, type ViewOptions } from "@/components/reader/ChapterView";
import type { Highlight } from "@/components/reader/highlight";
import { paneNote, ScriptureBox } from "@/components/reader/ParallelCell";
import { chapterKey, type Marks } from "@/components/reader/verses";
import { type PickedWord, useWordKeys, type VerseRef } from "@/components/reader/words";
import type {
  Inline,
  InterlinearChapter,
  InterlinearColumn,
  InterlinearLine,
  InterlinearPane,
  InterlinearVerse,
  Settings,
} from "@/ipc/types";
import { cn } from "@/lib/utils";

/** The lines that can stand under a word, in the order they are drawn. */
export const LINES: readonly InterlinearLine[] = ["original", "transliteration", "grammar"];

const has = (column: InterlinearColumn, line: InterlinearLine) =>
  line === "grammar" ? column.grammar.length > 0 : !!column[line];

/** The lines that some word of the chapter has something for. */
export function availableLines(data: InterlinearChapter): InterlinearLine[] {
  return LINES.filter((line) => data.verses.some((v) => v.columns.some((c) => has(c, line))));
}

/** `robinson:V-AAI-3S` as `V-AAI-3S`. */
const codes = (grammar: readonly string[]) =>
  grammar.map((g) => g.slice(g.indexOf(":") + 1)).join(" ");

const plain = (nodes: readonly Inline[]): string =>
  nodes
    .map((n) => (n.type === "text" ? n.text : "children" in n ? plain(n.children) : " "))
    .join("");

/** The name of a line, and the shorter one for a narrow window. */
const NAMES: Record<InterlinearLine, [name: string, short: string]> = {
  original: ["Dictionary form", "Dict."],
  transliteration: ["Transliteration", "Translit."],
  grammar: ["Grammar", "Grammar"],
};

/** A row's name, as tall as the row it names: the box has the row's text size, the name a small one. */
function RowName({ name, short }: { name: string; short?: string }) {
  return (
    // Left to right also where the words run the other way, so "Dict." keeps its stop.
    <span dir="ltr" className="ml-inter__name">
      {short && short !== name ? (
        <>
          <span className="@max-[700px]:sr-only">{name}</span>
          <span aria-hidden="true" className="hidden @max-[700px]:inline">
            {short}
          </span>
        </>
      ) : (
        name
      )}
    </span>
  );
}

/** What the next word follows with no space between. */
const OPENS = /[“‘([{¿¡«—]$/;

/** The words of a verse of the first version, to quote in a note. */
export function interlinearQuote(data: InterlinearChapter | undefined, verse: number): string {
  const columns = data?.verses.find((v) => Number(v.label) === verse)?.columns ?? [];
  return columns
    .map((c) => plain(c.top).trim())
    .filter(Boolean)
    .reduce((quote, word) => {
      const joined = quote === "" || OPENS.test(quote);
      return `${quote}${joined ? "" : " "}${word}`;
    }, "");
}

/** What a version's chip adds: why its words are missing or may be wrong. */
function chipNote({ pane, wordData, numbersSuspect }: InterlinearPane): string | null {
  if (pane.problem || pane.empty) return null;
  if (!wordData) return "No word data";
  return numbersSuspect ? "Its numbers may be wrong" : null;
}

/**
 * A text word by word: the first version gives the columns, and under each word stand its
 * dictionary form, transliteration and grammar code, and the matching words of the others.
 */
export function InterlinearView({
  data,
  settings,
  marked,
  faded,
  note,
  onPane,
  add,
  words,
  marks,
}: {
  data: InterlinearChapter;
  settings: Settings;
  marked: { from: number; to: number } | null;
  faded: boolean;
  /** Why places are blank, when something about the versions makes them so. */
  note: string | null;
  onPane: (index: number) => void;
  add: { reason: string | null; onClick: () => void };
  marks: Marks;
  words: {
    selected: string | null;
    highlight?: Highlight | undefined;
    onPick: (word: PickedWord, byKeyboard: boolean) => void;
    onClose: () => void;
    onVerse: (verse: VerseRef, number: HTMLElement) => void;
  };
}) {
  const { panes, book, chapter } = data;
  const first = panes[0]?.pane;
  const wordKeys = useWordKeys({ groups: first ? [first.module] : [], ...words });
  const available = useMemo(() => availableLines(data), [data]);
  const lines = available.filter((l) => settings.interlinearLines.includes(l));

  return (
    <div>
      <div className="flex flex-wrap items-center gap-x-3.5 gap-y-2 border-b border-b-[var(--hairline)] pb-2.5">
        {panes.map((p, i) => {
          const why = chipNote(p);
          return (
            <span key={p.pane.module} className="flex items-center gap-2">
              <button
                type="button"
                className="ml-chip cursor-pointer"
                aria-label={`Pane ${i + 1}: ${p.pane.module}. Change version`}
                title={p.pane.description}
                onClick={() => onPane(i)}
              >
                {p.pane.module} <Icon name="down" size={14} />
              </button>
              {why ? (
                <span className="text-muted" style={{ fontSize: 13 }}>
                  {why}
                </span>
              ) : null}
            </span>
          );
        })}
        <span className="ml-auto flex shrink-0 items-center">
          <Button
            size="sm"
            variant="ghost"
            icon="plus"
            disabled={add.reason !== null}
            onClick={add.onClick}
          >
            Add version
          </Button>
          {add.reason ? (
            <InfoPopover label="Why no version can be added">{add.reason}</InfoPopover>
          ) : null}
        </span>
      </div>
      {[
        panes.length > 1 ? "The first version sets the word order." : null,
        note,
        ...panes.map((p) => paneNote(p.pane, data.title)),
      ].map((text) =>
        text ? (
          <p key={text} className="mt-3 text-muted" style={{ fontSize: 15 }}>
            {text}
          </p>
        ) : null,
      )}
      {first ? (
        // biome-ignore lint/a11y/noStaticElementInteractions: the words inside are buttons; this only hears their clicks and arrow keys
        <div
          ref={wordKeys.ref}
          onClick={wordKeys.onClick}
          onKeyDown={wordKeys.onKeyDown}
          onFocus={wordKeys.onFocus}
        >
          {/* The interlinear view says the grammar in a row of its own. */}
          <ScriptureBox settings={{ ...settings, grammarMarks: false }}>
            {data.verses.map((verse) => (
              <Verse
                key={verse.label}
                verse={verse}
                panes={panes}
                lines={lines}
                settings={{ ...settings, grammarMarks: false }}
                marks={marks.get(chapterKey({ module: first.module, book, chapter }))}
                at={{ book, chapter }}
                marked={
                  !!marked &&
                  !faded &&
                  Number(verse.label) >= marked.from &&
                  Number(verse.label) <= marked.to
                }
                words={words}
              />
            ))}
          </ScriptureBox>
        </div>
      ) : null}
    </div>
  );
}

function Verse({
  verse,
  panes,
  lines,
  settings,
  marks,
  at,
  marked,
  words,
}: {
  verse: InterlinearVerse;
  panes: InterlinearPane[];
  lines: InterlinearLine[];
  settings: Settings;
  marks: ReturnType<Marks["get"]>;
  at: { book: string; chapter: number };
  marked: boolean;
  words: { selected: string | null; highlight?: Highlight | undefined };
}) {
  const first = panes[0]?.pane;
  if (!first) return null;
  const number = Number(verse.label);
  const id = verse.label ? `v${verse.label}` : "v0";
  const colour = marks?.get(number)?.highlight?.colour;
  // A block of hidden headings alone would be an empty band.
  const nothing =
    number === 0 &&
    !verse.columns.length &&
    verse.headings.length > 0 &&
    verse.headings.every((b) => isHidden(b, settings));
  if (nothing) return null;
  const opts: ViewOptions = {
    settings,
    marked: null,
    direction: first.direction,
    idPrefix: `${id}-`,
  };
  return (
    <section
      id={verse.label ? id : undefined}
      data-group={first.module}
      className={cn(
        "border-b border-b-[var(--hairline)] py-3 transition-colors",
        marked && "bg-[var(--surface-sunken)]",
      )}
    >
      <Blocks blocks={verse.headings} opts={{ ...opts, idPrefix: `${id}h` }} />
      {number > 0 ? (
        // The number is drawn as the Reader draws it, so that it opens the verse menu and shows
        // what the reader has put on the verse.
        <div className="mb-1 [&_p]:mb-0!">
          <Blocks
            blocks={[{ type: "paragraph", children: [{ type: "verse", number }] }]}
            opts={{
              ...opts,
              settings: { ...settings, verseNumbers: true },
              verses: {
                book: at.book,
                chapterOf: () => at.chapter,
                marksOf: (v) => marks?.get(v),
              },
            }}
          />
        </div>
      ) : null}
      {/* A block of headings alone, before verse 1, has no rows to name. */}
      <div
        dir={first.direction}
        className="flex items-start gap-x-5"
        hidden={!verse.columns.length}
      >
        {/* The names of the rows, once for each verse, as STEP has them. Wrapped lines keep clear of them. */}
        <div className="ml-inter shrink-0" data-rows="">
          <div lang={first.language}>
            <RowName name={first.module} />
          </div>
          {lines.map((line) => (
            <div key={line} className={`ml-inter__${line}`}>
              <RowName name={NAMES[line][0]} short={NAMES[line][1]} />
            </div>
          ))}
          {panes.slice(1).map(({ pane, wordData }) =>
            wordData ? (
              <div key={pane.module} className="ml-inter__under" lang={pane.language}>
                <RowName name={pane.module} />
              </div>
            ) : null,
          )}
        </div>
        <div className="flex min-w-0 flex-1 flex-wrap items-start gap-x-4 gap-y-3">
          {verse.columns.map((column, c) => (
            // biome-ignore lint/suspicious/noArrayIndexKey: the columns of a verse never move
            <div key={c} className="ml-inter">
              <div
                lang={first.language}
                className={cn("[&_p]:mb-0!", colour && `ml-hl ml-hl--${colour}`)}
              >
                <Blocks
                  blocks={[{ type: "paragraph", children: column.top }]}
                  opts={{
                    ...opts,
                    study: {
                      selected: words.selected,
                      highlight: words.highlight,
                      group: first.module,
                      scope: `${first.module}/${verse.label}/${c}`,
                    },
                  }}
                />
              </div>
              {lines.map((line) => {
                const text = line === "grammar" ? codes(column.grammar) : column[line];
                return (
                  <div
                    key={line}
                    data-line={line}
                    className={`ml-inter__${line}`}
                    dir={line === "original" ? "auto" : "ltr"}
                  >
                    {text || "\u00a0"}
                  </div>
                );
              })}
              {panes.slice(1).map(({ pane, wordData }, i) =>
                wordData ? (
                  <div
                    key={pane.module}
                    data-line={pane.module}
                    className="ml-inter__under"
                    dir={pane.direction}
                    lang={pane.language}
                  >
                    {column.under[i] || "\u00a0"}
                  </div>
                ) : null,
              )}
            </div>
          ))}
        </div>
      </div>
    </section>
  );
}
