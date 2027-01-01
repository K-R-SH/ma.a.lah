import { type CSSProperties, type KeyboardEvent, type PointerEvent, useRef, useState } from "react";
import { Button } from "@/components/ds/Button";
import { Icon } from "@/components/ds/Icon";
import { InfoPopover } from "@/components/ds/InfoPopover";
import type { ViewOptions } from "@/components/reader/ChapterView";
import type { Highlight } from "@/components/reader/highlight";
import {
  CellBody,
  isMarked,
  NotCompared,
  onlyHidden,
  paneNote,
  ScriptureBox,
} from "@/components/reader/ParallelCell";
import type { Marks } from "@/components/reader/verses";
import { type PickedWord, useWordKeys, type VerseRef } from "@/components/reader/words";
import { useNextFrame } from "@/hooks/frame";
import { useCentredGrips } from "@/hooks/grip";
import { useElementWidth } from "@/hooks/media";
import type { ParallelChapter, Settings } from "@/ipc/types";
import { canCompare, sameLanguage } from "@/lib/place";
import { cn } from "@/lib/utils";

const NO_MARKS: Marks = new Map();

/** The narrowest a pane may be, in pixels. */
export const MIN_PANE_PX = 280;
/** Space between the text and the line between two panes, on each side. */
const GUTTER = 28;
/** How far an arrow key moves a handle, as a share of the width. */
const KEY_STEP = 0.03;

const equal = (n: number) => Array.from({ length: n }, () => 1 / n);

/** Where a key moves the left pane's share (`at`), or null for a key that does nothing. */
export function keyedShare(key: string, at: number): number | null {
  switch (key) {
    case "ArrowLeft":
      return at - KEY_STEP;
    case "ArrowRight":
      return at + KEY_STEP;
    case "Home":
      return 0;
    case "End":
      return 1;
    default:
      return null;
  }
}

/** A key for each row that stays the same for the same verse: the label, then a count for repeats. */
export function rowKeys(rows: ParallelChapter["rows"]): string[] {
  const seen = new Map<string, number>();
  return rows.map((row) => {
    const n = (seen.get(row.label) ?? 0) + 1;
    seen.set(row.label, n);
    return `${row.label}#${n}`;
  });
}

/** Padding that keeps text off the lines between panes. */
const padding = (index: number, count: number): CSSProperties => ({
  paddingLeft: index > 0 ? GUTTER : 0,
  paddingRight: index < count - 1 ? GUTTER : 0,
});

/**
 * Versions side by side, verses level. One grid holds every cell, so a verse that another version
 * merges with its neighbour spans two rows, and rows are as tall as their tallest cell. The
 * panes scroll together because they are one page. The handles between panes move the lines with
 * the mouse or the arrow keys, and no pane goes below `MIN_PANE_PX`.
 *
 * `count` panes are drawn (the window decides it); changing it starts the widths again.
 */
export function ParallelGrid({
  data,
  count,
  settings,
  differences = false,
  marked,
  faded,
  onPane,
  add,
  words,
  marks = NO_MARKS,
}: {
  /** The reader's marks on the chapters on show. */
  marks?: Marks;
  data: ParallelChapter;
  count: number;
  settings: ViewOptions["settings"] & Pick<Settings, "differencesHideStudy">;
  /** The marks of the differences view are on. */
  differences?: boolean;
  marked: { from: number; to: number } | null;
  faded: boolean;
  onPane: (index: number) => void;
  /** Add a version; `reason` is why it cannot be done now. */
  add: { reason: string | null; onClick: () => void };
  /** The word study: the chosen word, and what to do when one is picked or the panel is closed. */
  words: {
    selected: string | null;
    highlight?: Highlight | undefined;
    onPick: (word: PickedWord, byKeyboard: boolean) => void;
    onClose: () => void;
    onVerse?: (verse: VerseRef, number: HTMLElement) => void;
  };
}) {
  const panes = data.panes.slice(0, count);
  const wrap = useRef<HTMLDivElement>(null);
  const width = useElementWidth(wrap);
  useCentredGrips(wrap);
  const [fr, setFr] = useState(() => equal(count));
  const [dragging, setDragging] = useState<number | null>(null);
  const template = fr.map((f) => `minmax(0, ${f}fr)`).join(" ");
  const keys = rowKeys(data.rows);
  const wordKeys = useWordKeys({ groups: panes.map((p) => p.module), ...words });

  const resize = (i: number, left: number) =>
    setFr((prev) => {
      const total = (prev[i] ?? 0) + (prev[i + 1] ?? 0);
      const min = Math.min(MIN_PANE_PX / width, total / 2);
      const l = Math.min(Math.max(left, min), total - min);
      const next = [...prev];
      next[i] = l;
      next[i + 1] = total - l;
      return next;
    });
  const before = (i: number) => fr.slice(0, i).reduce((a, b) => a + b, 0);
  const nextFrame = useNextFrame();

  const onMove = (i: number) => (e: PointerEvent) => {
    if (dragging !== i || !wrap.current) return;
    const rect = wrap.current.getBoundingClientRect();
    const left = (e.clientX - rect.left) / rect.width - before(i);
    // The pointer can report faster than the screen draws; only the last place counts.
    nextFrame.run(() => resize(i, left));
  };
  const drop = () => {
    nextFrame.flush();
    setDragging(null);
  };
  const onKey = (i: number) => (e: KeyboardEvent) => {
    const to = keyedShare(e.key, fr[i] ?? 0);
    if (to === null) return;
    e.preventDefault();
    resize(i, to);
  };

  return (
    <div ref={wrap} className="relative">
      {fr.slice(0, -1).map((_, i) => {
        const a = panes[i]?.module;
        const b = panes[i + 1]?.module;
        return (
          // biome-ignore lint/a11y/useSemanticElements: a window splitter is a focusable separator (WAI-ARIA); an hr cannot take focus or keys
          <div
            key={`${a}/${b}`}
            role="separator"
            tabIndex={0}
            aria-orientation="vertical"
            aria-label={`Resize ${a} and ${b}`}
            aria-valuenow={Math.round((fr[i] ?? 0) * 100)}
            aria-valuemin={0}
            aria-valuemax={100}
            data-drag={dragging === i}
            className="ml-split__handle"
            style={{
              position: "absolute",
              left: `calc(${before(i + 1) * 100}% - 7px)`,
              top: 0,
              bottom: 0,
              zIndex: 2,
            }}
            onPointerDown={(e) => {
              e.preventDefault();
              e.currentTarget.setPointerCapture?.(e.pointerId);
              setDragging(i);
            }}
            onPointerMove={onMove(i)}
            onPointerUp={drop}
            onPointerCancel={drop}
            onKeyDown={onKey(i)}
          >
            <span className="ml-grip">
              <Icon name="grip" size={14} />
            </span>
          </div>
        );
      })}

      <div className="mb-2.5 grid" style={{ gridTemplateColumns: template }}>
        {panes.map((pane, p) => (
          <div
            key={pane.module}
            className="flex min-w-0 items-center gap-2.5"
            style={padding(p, count)}
          >
            <button
              type="button"
              className="ml-chip cursor-pointer"
              aria-label={`Pane ${p + 1}: ${pane.module}. Change version`}
              onClick={() => onPane(p)}
            >
              {pane.module} <Icon name="down" size={14} />
            </button>
            <span className="truncate text-muted" style={{ fontSize: 13 }}>
              {pane.description}
            </span>
            {differences && !sameLanguage(panes[0]?.language ?? "", pane.language) ? (
              <NotCompared />
            ) : null}
            {p === count - 1 ? (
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
            ) : null}
          </div>
        ))}
      </div>
      {/* biome-ignore lint/a11y/noStaticElementInteractions: the words inside are buttons; this only hears their clicks and arrow keys */}
      <div
        ref={wordKeys.ref}
        onClick={wordKeys.onClick}
        onKeyDown={wordKeys.onKeyDown}
        onFocus={wordKeys.onFocus}
      >
        <ScriptureBox
          settings={settings}
          plain={differences && settings.differencesHideStudy && canCompare(data.panes)}
          className="grid"
          style={{ gridTemplateColumns: template }}
        >
          {panes.map((pane, p) => {
            const note = paneNote(pane, data.title);
            if (!note) return null;
            return (
              <div
                key={`note-${pane.module}`}
                className={cn(
                  "border-t border-t-[var(--hairline)] py-3 text-muted",
                  p < count - 1 && "border-r border-r-[var(--hairline)]",
                )}
                style={{
                  gridColumn: p + 1,
                  gridRow: `1 / span ${Math.max(data.rows.length, 1)}`,
                  ...padding(p, count),
                }}
              >
                <p style={{ fontSize: 15, lineHeight: "22px" }}>{note}</p>
              </div>
            );
          })}
          {data.rows.map((row, i) =>
            // A row of nothing but hidden headings is left out; the grid gives it no height.
            onlyHidden(row.cells.slice(0, count), settings)
              ? null
              : panes.map((pane, p) => {
                  const cell = row.cells[p];
                  if (paneNote(pane, data.title) || !cell || cell.kind === "covered") return null;
                  const span = cell.kind === "text" ? cell.span : 1;
                  return (
                    <div
                      key={`${keys[i]}/${pane.module}`}
                      id={p === 0 && row.label ? `v${row.label}` : undefined}
                      data-row={i + 1}
                      data-span={span}
                      className={cn(
                        "border-t border-t-[var(--hairline)] py-3 transition-colors",
                        p < count - 1 && "border-r border-r-[var(--hairline)]",
                        isMarked(row, marked, faded) && "bg-[var(--surface-sunken)]",
                      )}
                      style={{
                        gridColumn: p + 1,
                        gridRow: `${i + 1} / span ${span}`,
                        ...padding(p, count),
                      }}
                    >
                      <CellBody
                        cell={cell}
                        pane={pane}
                        marks={marks}
                        settings={settings}
                        prefix={`p${p}v`}
                        study={{
                          selected: words.selected,
                          highlight: words.highlight,
                          group: pane.module,
                          scope: `${pane.module}/${keys[i]}`,
                        }}
                      />
                    </div>
                  );
                }),
          )}
        </ScriptureBox>
      </div>
    </div>
  );
}
