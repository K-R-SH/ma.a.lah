import { Fragment, useMemo } from "react";
import { Button } from "@/components/ds/Button";
import { Icon } from "@/components/ds/Icon";
import { InfoPopover } from "@/components/ds/InfoPopover";
import { Blocks, type ViewOptions } from "@/components/reader/ChapterView";
import type { Highlight } from "@/components/reader/highlight";
import {
  isMarked,
  NotCompared,
  onlyHidden,
  paneNote,
  ScriptureBox,
} from "@/components/reader/ParallelCell";
import { rowKeys } from "@/components/reader/ParallelGrid";
import { type Marks, type TextCell, versesOfCell } from "@/components/reader/verses";
import { type PickedWord, useWordKeys, type VerseRef } from "@/components/reader/words";
import type { Block, ParallelChapter, ParallelPane, ParallelRow, Settings } from "@/ipc/types";
import { canCompare, sameLanguage } from "@/lib/place";
import { cn } from "@/lib/utils";

/** Rows that belong together: a verse, or the verses that one cell of some version covers. */
export function groupRows(rows: ParallelRow[]): { start: number; end: number }[] {
  const groups: { start: number; end: number }[] = [];
  let start = 0;
  while (start < rows.length) {
    let end = start + 1;
    for (let i = start; i < end; i++)
      for (const cell of rows[i]?.cells ?? [])
        if (cell.kind === "text") end = Math.max(end, i + cell.span);
    groups.push({ start, end: Math.min(end, rows.length) });
    start = end;
  }
  return groups;
}

/** `16`, or `3–4` for rows that are read together. */
function groupLabel(rows: ParallelRow[]): string {
  const labels = rows.map((r) => r.label).filter(Boolean);
  const first = labels[0];
  const last = labels.at(-1);
  if (!first) return "";
  return last && last !== first ? `${first}–${last}` : first;
}

/** One reference for the verses of one line: `John 3:16`, or `John 3:16-17`. */
export function joinReferences(references: string[]): string {
  // A title has no verse of its own and names the chapter: the verses beside it say more.
  const verses = references.filter((r) => r.includes(":"));
  const [first, ...rest] = verses.length > 0 ? verses : references.filter(Boolean);
  const last = rest.at(-1);
  if (!first || !last) return first ?? "";
  const colon = first.lastIndexOf(":");
  return colon > 0 && last.startsWith(first.slice(0, colon + 1))
    ? `${first.split("-")[0]}-${last
        .slice(colon + 1)
        .split("-")
        .at(-1)}`
    : `${first}; ${last}`;
}

const isHeading = (b: Block) => b.type === "heading" && !b.canonical;

/**
 * The numbers over a group. Each of the first version's verses opens its own verse menu, so that a
 * mark on any verse of a merged group can be changed here.
 */
function GroupNumbers({ label, cells }: { label: string; cells: TextCell[] }) {
  const verses = cells.flatMap((cell) =>
    cell.verses.flatMap((verse, i) =>
      // Verse 0 is a title: it has no menu.
      verse > 0 ? [{ book: cell.book, chapter: cell.chapters[i], verse }] : [],
    ),
  );
  if (verses.length === 0) return label;
  return verses.map(({ book, chapter, verse }, i) => (
    <Fragment key={`${chapter}:${verse}`}>
      {i > 0 ? (verses.length === 2 ? "–" : ", ") : null}
      <button
        type="button"
        className="ml-group-number"
        aria-haspopup="menu"
        aria-expanded={false}
        aria-label={`Verse ${verse}`}
        // Which number holds the tab stop is kept on the page (see useWordKeys).
        tabIndex={-1}
        data-verse={verse}
        data-book={book}
        data-chapter={chapter}
      >
        {verse}
      </button>
    </Fragment>
  ));
}

/** What one version says in one group. */
function lineOf(rows: ParallelRow[], pane: number) {
  // Each cell keeps the row it starts at: its words are named as they are side by side.
  const cells = rows.flatMap((r, row) => {
    const cell = r.cells[pane];
    return cell?.kind === "text" ? [{ ...cell, row }] : [];
  });
  return {
    reference: joinReferences(cells.map((c) => c.reference)),
    blocks: cells.flatMap((c) => c.blocks),
    cells,
  };
}

/**
 * Versions line by line: each verse in the first version, then the same verse in the others. It is
 * drawn from the rows of the parallel chapter, so the verses are matched once, by the core. All
 * the versions are shown however narrow the window is.
 */
export function Interleaved({
  data,
  settings,
  differences,
  marked,
  faded,
  onPane,
  add,
  words,
  marks,
}: {
  /** The reader's marks on the chapters on show. */
  marks: Marks;
  data: ParallelChapter;
  settings: Settings;
  differences: boolean;
  marked: { from: number; to: number } | null;
  faded: boolean;
  onPane: (index: number) => void;
  /** Add a version; `reason` is why it cannot be done now. */
  add: { reason: string | null; onClick: () => void };
  words: {
    selected: string | null;
    highlight?: Highlight | undefined;
    onPick: (word: PickedWord, byKeyboard: boolean) => void;
    onClose: () => void;
    onVerse: (verse: VerseRef, number: HTMLElement) => void;
  };
}) {
  const { panes } = data;
  const wordKeys = useWordKeys({ groups: panes.map((p) => p.module), ...words });
  // The verse number stands over the group, so the lines do not repeat it.
  const text = useMemo(() => ({ ...settings, verseNumbers: false }), [settings]);
  const keys = rowKeys(data.rows);

  return (
    <div>
      <div className="flex flex-wrap items-center gap-x-3.5 gap-y-2 border-b border-b-[var(--hairline)] pb-2.5">
        {panes.map((pane, p) => (
          <span key={pane.module} className="flex items-center gap-2">
            <button
              type="button"
              className="ml-chip cursor-pointer"
              aria-label={`Pane ${p + 1}: ${pane.module}. Change version`}
              title={pane.description}
              onClick={() => onPane(p)}
            >
              {pane.module} <Icon name="down" size={14} />
            </button>
            {differences && !sameLanguage(panes[0]?.language ?? "", pane.language) ? (
              <NotCompared />
            ) : null}
          </span>
        ))}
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
      {panes.map((pane) => {
        const note = paneNote(pane, data.title);
        return note ? (
          <p key={pane.module} className="mt-3 text-muted" style={{ fontSize: 15 }}>
            {note}
          </p>
        ) : null;
      })}
      {/* biome-ignore lint/a11y/noStaticElementInteractions: the words inside are buttons; this only hears their clicks and arrow keys */}
      <div
        ref={wordKeys.ref}
        onClick={wordKeys.onClick}
        onKeyDown={wordKeys.onKeyDown}
        onFocus={wordKeys.onFocus}
      >
        <ScriptureBox
          settings={settings}
          plain={differences && settings.differencesHideStudy && canCompare(panes)}
        >
          {groupRows(data.rows).map(({ start, end }) => {
            const rows = data.rows.slice(start, end);
            // A group of nothing but hidden headings would be an empty band.
            if (
              onlyHidden(
                rows.flatMap((r) => r.cells),
                settings,
              )
            )
              return null;
            const label = groupLabel(rows);
            const first = lineOf(rows, 0);
            const key = keys[start] ?? String(start);
            const [anchor, ...others] = rows.map((r) => r.label).filter(Boolean);
            return (
              <section
                key={key}
                id={anchor ? `v${anchor}` : undefined}
                className={cn(
                  "border-b border-b-[var(--hairline)] py-4 transition-colors",
                  rows.some((r) => isMarked(r, marked, faded)) && "bg-[var(--surface-sunken)]",
                )}
              >
                {/* An address can name any verse of the group. */}
                {others.map((verse) => (
                  <span key={verse} id={`v${verse}`} />
                ))}
                {label && settings.verseNumbers ? (
                  // Named by the label: its buttons would make it "Verse 3–Verse 4".
                  <h2 className="label mb-2" data-group={panes[0]?.module} aria-label={label}>
                    <GroupNumbers label={label} cells={first.cells} />
                  </h2>
                ) : null}
                {/* Headings are those of the first version. */}
                <Blocks
                  blocks={first.blocks.filter(isHeading)}
                  opts={options(text, panes[0], `h${start}v`)}
                />
                {panes.map((pane, p) => {
                  const line = p === 0 ? first : lineOf(rows, p);
                  const blocks = line.blocks.filter((b) => !isHeading(b));
                  if (paneNote(pane, data.title) || blocks.length === 0) return null;
                  return (
                    <div
                      key={pane.module}
                      dir={pane.direction}
                      lang={pane.language}
                      data-group={pane.module}
                      className={cn(
                        "mt-1.5 flow-root first:mt-0 [&_p]:mb-1! [&>:last-child]:mb-0!",
                        p > 0 && "text-muted",
                      )}
                    >
                      {/* The space after the chip is on the side of the line's own direction. */}
                      <span
                        className={cn(
                          "me-2.5",
                          // Poetry indents its first line, which must not run into the chip.
                          blocks[0]?.type === "paragraph"
                            ? "float-start mt-0.5 leading-[26px]"
                            : "mb-1 inline-block",
                        )}
                      >
                        <span dir="ltr" lang="en" className="ml-chip before:hidden!">
                          {settings.versionReference && line.reference
                            ? `${pane.module}: ${line.reference}`
                            : pane.module}
                        </span>
                      </span>
                      {line.cells.map((cell) => (
                        <Blocks
                          key={cell.row}
                          blocks={cell.blocks}
                          skip={isHeading}
                          opts={{
                            ...options(text, pane, `p${p}r${start + cell.row}v`, {
                              selected: words.selected,
                              highlight: words.highlight,
                              group: pane.module,
                              scope: `${pane.module}/${keys[start + cell.row]}`,
                            }),
                            verses: versesOfCell(marks, pane.module, cell),
                          }}
                        />
                      ))}
                    </div>
                  );
                })}
              </section>
            );
          })}
        </ScriptureBox>
      </div>
    </div>
  );
}

const options = (
  settings: ViewOptions["settings"],
  pane: ParallelPane | undefined,
  idPrefix: string,
  study?: ViewOptions["study"],
): ViewOptions => ({
  settings,
  marked: null,
  direction: pane?.direction ?? "ltr",
  idPrefix,
  ...(study ? { study } : {}),
});
