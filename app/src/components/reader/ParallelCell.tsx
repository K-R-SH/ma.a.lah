import type { CSSProperties, ReactNode } from "react";
import { Scripture } from "@/components/ds/Scripture";
import { Blocks, type ViewOptions } from "@/components/reader/ChapterView";
import type { WordStudy } from "@/components/reader/words";
import type { Cell, ParallelPane, ParallelRow } from "@/ipc/types";

/** The text of one cell, in the direction and language of its version. */
export function CellBody({
  cell,
  pane,
  settings,
  prefix,
  study,
}: {
  cell: Cell | undefined;
  pane: ParallelPane;
  settings: ViewOptions["settings"];
  /** Keeps the ids of verse numbers apart from those of other cells. */
  prefix: string;
  /** Which word of the word study is chosen, and where this cell's words belong. */
  study?: WordStudy;
}) {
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
        opts={{ settings, marked: null, idPrefix: prefix, ...(study ? { study } : {}) }}
      />
    </div>
  );
}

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
  children,
}: {
  settings: ViewOptions["settings"];
  className?: string;
  style?: CSSProperties;
  children: ReactNode;
}) {
  return (
    <Scripture
      study={settings.studyMarks}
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
