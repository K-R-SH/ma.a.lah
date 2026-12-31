import { useQuery } from "@tanstack/react-query";
import { MARKS_KEY, verseText } from "@/components/reader/verses";
import { useChapter, useModules, useReadingState } from "@/hooks/queries";
import { useApi } from "@/ipc/context";
import { BOOK_NAMES } from "@/ipc/generated/BookNames";
import type { Item, Place } from "@/ipc/types";
import { readPath } from "@/lib/place";

/** `John 3:3`, or `John 3:3-5`. */
export function titleOf({ book, chapter, verse, verseEnd }: Place): string {
  let text = `${BOOK_NAMES[book] ?? book} ${chapter}`;
  if (verse) text += `:${verse}`;
  if (verse && verseEnd && verseEnd > verse) text += `-${verseEnd}`;
  return text;
}

export const placeOf = ({ book, chapter, verse, endVerse }: Item): Place => ({
  book,
  chapter,
  verse,
  verseEnd: endVerse,
});

/** A stored reference (`John.3.16-John.3.18`) as a place; `null` when it cannot be read. */
export function parseOsis(osis: string): Place | null {
  const [from, to] = osis.split("-");
  const [book, chapter, verse] = (from ?? "").split(".");
  if (!book || !Number(chapter)) return null;
  const end = Number(to?.split(".")[2]);
  return {
    book,
    chapter: Number(chapter),
    ...(Number(verse) ? { verse: Number(verse) } : {}),
    ...(end ? { verseEnd: end } : {}),
  };
}

export function osisOf({ book, chapter, verse, verseEnd }: Place): string {
  const from = `${book}.${chapter}.${verse}`;
  return verseEnd && verse && verseEnd > verse ? `${from}-${book}.${chapter}.${verseEnd}` : from;
}

/**
 * The words of an item's verses and where they are read: in the Bible it was made on, or, once
 * that is removed, in the one being read.
 */
export function useQuote(item: Item) {
  const api = useApi();
  const modules = useModules().data;
  const reading = useReadingState().data;
  const installed = modules?.some((m) => m.id === item.module);
  const module = installed ? item.module : modules ? reading?.modules[0] : undefined;
  // Another Bible numbers in its own way: its marks say which verses the item stands on there.
  const marks = useQuery({
    queryKey: [...MARKS_KEY, module, item.book, item.chapter],
    queryFn: async (): Promise<[string, Awaited<ReturnType<typeof api.chapterMarks>>]> => [
      `${module} ${item.book} ${item.chapter}`,
      await api.chapterMarks(module ?? "", item.book, item.chapter),
    ],
    enabled: !!module && installed === false,
  });
  const chapter = useChapter(module, item.book, item.chapter);
  const verses = installed
    ? Array.from({ length: item.endVerse - item.verse + 1 }, (_, i) => item.verse + i)
    : (marks.data?.[1] ?? [])
        .filter(
          (m) => m.notes.includes(item.id) || m.bookmark === item.id || m.highlight?.id === item.id,
        )
        .map((m) => m.verse);
  const blocks = chapter.data?.blocks;
  const quote = blocks ? verses.map((v) => verseText(blocks, v)).join(" ") : "";
  const first = verses[0] ?? item.verse;
  const last = verses.at(-1) ?? item.endVerse;
  return {
    quote,
    installed,
    /** The Bible its passages are read in. */
    module,
    path: module
      ? readPath(module, { book: item.book, chapter: item.chapter, verse: first, verseEnd: last })
      : null,
  };
}
