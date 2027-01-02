import { type CSSProperties, memo, type ReactNode } from "react";
import { Scripture } from "@/components/ds/Scripture";
import { Blocks, isHidden, type ViewOptions } from "@/components/reader/ChapterView";
import { type Marks, versesOfCell } from "@/components/reader/verses";
import type { WordStudy } from "@/components/reader/words";
import type { Cell, ParallelPane, ParallelRow, Settings } from "@/ipc/types";

interface CellBodyProps {
  /** The reader's marks, for the chapters on show. */
  marks: Marks;
  cell: Cell | undefined;
  pane: ParallelPane;
  settings: ViewOptions["settings"];
  /** Keeps the ids of verse numbers apart from those of other cells. */
  prefix: string;
  /** Which word of the word study is chosen, and where this cell's words belong. */
  study?: WordStudy;
}

/** `study` is made anew on each draw, so it is compared by what it says. */
const sameCell = (a: CellBodyProps, b: CellBodyProps) =>
  a.cell === b.cell &&
  a.pane === b.pane &&
  a.settings === b.settings &&
  a.prefix === b.prefix &&
  a.marks === b.marks &&
  a.study?.selected === b.study?.selected &&
  a.study?.highlight === b.study?.highlight &&
  a.study?.group === b.study?.group &&
  a.study?.scope === b.study?.scope;

/**
 * The text of one cell, in the direction and language of its version. Memoised: dragging a pane
 * handle redraws the grid many times a second, and the text of the cells does not change.
 */
export const CellBody = memo(function CellBody({
  cell,
  pane,
  settings,
  prefix,
  study,
  marks,
}: CellBodyProps) {
  if (cell?.kind !== "text") return null;
  return (
    // The row has its own padding, so the last block does not add a gap of its own.
    <div
      dir={pane.direction}
      lang={pane.language}
      data-group={pane.module}
      className="[&>:last-child]:mb-0!"
    >
      <Blocks
        blocks={cell.blocks}
        opts={{
          settings,
          marked: null,
          direction: pane.direction,
          idPrefix: prefix,
          verses: versesOfCell(marks, pane.module, cell),
          ...(study ? { study } : {}),
        }}
      />
    </div>
  );
}, sameCell);

/** Whether the row is one of the verses being pointed at (`?v=16-18`, in the first version). */
export function isMarked(
  row: ParallelRow,
  marked: { from: number; to: number } | null,
  faded: boolean,
): boolean {
  if (!marked || faded) return false;
  const n = Number(row.label);
  return n >= marked.from && n <= marked.to;
}

/** Whether these cells hold headings that are switched off and nothing else. */
export function onlyHidden(cells: Cell[], settings: Pick<Settings, "headings">): boolean {
  const blocks = cells.flatMap((cell) => (cell.kind === "text" ? cell.blocks : []));
  return blocks.length > 0 && blocks.every((b) => isHidden(b, settings));
}

/** What a pane says in place of text: why it cannot show the chapter, or that it has none. */
export function paneNote(pane: ParallelPane, title: string): string | null {
  if (pane.problem) return pane.problem;
  return pane.empty ? `${pane.module} has no text for ${title}.` : null;
}

/** The text style of the Reader (size, Study marks) around a run of cells. */
export function ScriptureBox({
  settings,
  className,
  style,
  plain = false,
  children,
}: {
  /** Leave out the lines of Study marks; the words still open the word study. */
  plain?: boolean;
  settings: ViewOptions["settings"];
  className?: string;
  style?: CSSProperties;
  children: ReactNode;
}) {
  return (
    <Scripture
      study={settings.studyMarks && !plain}
      grammar={settings.grammarMarks}
      className={`[&_span.ml-sw:not([role=button])]:pointer-events-none [&_span.ml-sw:not([role=button])]:cursor-default ${className ?? ""}`}
      style={{
        fontSize: settings.textSize,
        lineHeight: `${Math.round(settings.textSize * 1.68)}px`,
        maxWidth: "none",
        ...style,
      }}
    >
      {children}
    </Scripture>
  );
}

/** Beside the name of a version whose differences are not marked. */
export function NotCompared() {
  return (
    <span className="shrink-0 text-muted" style={{ fontSize: 13 }}>
      Not compared: other language
    </span>
  );
}
