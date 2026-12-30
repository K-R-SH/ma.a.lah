import { useQueries } from "@tanstack/react-query";
import type { ViewOptions } from "@/components/reader/ChapterView";
import { useApi } from "@/ipc/context";
import type { Block, Cell, Inline, VerseMarks } from "@/ipc/types";

/** A chapter as its version numbers it. */
export interface ChapterRef {
  module: string;
  book: string;
  chapter: number;
}

/** The marks of the chapters on show, by `chapterKey` and then verse. */
export type Marks = ReadonlyMap<string, ReadonlyMap<number, VerseMarks>>;

export const chapterKey = ({ module, book, chapter }: ChapterRef) => `${module} ${book} ${chapter}`;

/** Everything read about the user's own marks; saving or deleting reads it again. */
export const MARKS_KEY = ["marks"] as const;
/** The lists of the Notes screen, and one item being read. */
export const ITEMS_KEY = ["items"] as const;
export const ITEM_KEY = ["item"] as const;

/** Made outside the hook, so that the map stays the same one until the marks change. */
const byChapter = (results: { data?: [string, VerseMarks[]] | undefined }[]): Marks =>
  new Map(
    results.flatMap(({ data }) =>
      data ? [[data[0], new Map(data[1].map((m) => [m.verse, m]))] as const] : [],
    ),
  );

export function useMarks(chapters: readonly ChapterRef[]): Marks {
  const api = useApi();
  return useQueries({
    queries: chapters.map((at) => ({
      queryKey: [...MARKS_KEY, at.module, at.book, at.chapter],
      queryFn: async (): Promise<[string, VerseMarks[]]> => [
        chapterKey(at),
        await api.chapterMarks(at.module, at.book, at.chapter),
      ],
    })),
    combine: byChapter,
  });
}

/** What `ChapterView` needs of the marks, for one run of text. */
export function versesOf(
  marks: Marks,
  module: string,
  book: string,
  chapterOf: (verse: number) => number,
): NonNullable<ViewOptions["verses"]> {
  return {
    book,
    chapterOf,
    marksOf: (verse) =>
      marks.get(chapterKey({ module, book, chapter: chapterOf(verse) }))?.get(verse),
  };
}

const startsWithVerse = (block: Block): boolean =>
  (block.type === "paragraph"
    ? block.children[0]
    : block.type === "lines"
      ? block.lines[0]?.children[0]
      : undefined
  )?.type === "verse";

/**
 * Whether a heading is part of the verse before it: a title that is Bible text ("For the Chief
 * Musician", at the end of Habakkuk 3:19). One right before a verse number leads that verse in,
 * and is left alone.
 */
export function titleInVerse(blocks: readonly Block[], i: number): boolean {
  const block = blocks[i];
  if (block?.type !== "heading" || !block.canonical) return false;
  const next = blocks.slice(i + 1).find((b) => b.type !== "heading");
  return !next || !startsWithVerse(next);
}

export type TextCell = Extract<Cell, { kind: "text" }>;

/** The marks for the text of one Parallel cell, whose verses can reach into a second chapter. */
export function versesOfCell(marks: Marks, module: string, cell: TextCell) {
  const chapters = new Map(cell.verses.map((v, i) => [v, cell.chapters[i] ?? 0]));
  return versesOf(marks, module, cell.book, (v) => chapters.get(v) ?? 0);
}

/** The text of one verse as plain words, to quote it: without notes and section headings. */
export function verseText(blocks: readonly Block[], verse: number): string {
  let at = 0;
  let text = "";
  const walk = (nodes: readonly Inline[]) => {
    for (const node of nodes) {
      if (node.type === "verse") {
        at = node.number;
        text += " ";
      } else if (at !== verse) continue;
      else if (node.type === "text") text += node.text;
      else if (node.type === "break") text += " ";
      else if (node.type === "word" || node.type === "reference") walk(node.children);
    }
  };
  for (const [i, block] of blocks.entries()) {
    if (titleInVerse(blocks, i) && block.type === "heading") walk(block.children);
    else if (block.type === "paragraph") walk(block.children);
    else if (block.type === "lines") for (const line of block.lines) walk(line.children);
    text += " ";
  }
  return text.replace(/\s+/g, " ").trim();
}
