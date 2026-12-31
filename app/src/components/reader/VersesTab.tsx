import { useCallback, useEffect, useRef } from "react";
import { Banner } from "@/components/ds/Banner";
import { Button } from "@/components/ds/Button";
import { Card } from "@/components/ds/Card";
import { Progress } from "@/components/ds/Progress";
import { shortNumber } from "@/components/reader/words";
import { Verse } from "@/components/search/Results";
import { useBooksOf, useModules } from "@/hooks/queries";
import { useNumberVerses, VERSES_PAGE } from "@/hooks/search";
import { toIpcError } from "@/ipc/api";
import type { Place } from "@/ipc/types";

/** What scrolls the list: the panel's column, or the whole panel where it is one column. */
const scroller = (list: HTMLElement | null) => list?.closest<HTMLElement>(".overflow-y-auto");

/** The verses of the Bible the word was tapped in that have the number on show. */
export function VersesTab({
  module,
  number,
  onPlace,
  scroll,
  onScrolled,
}: {
  module: string;
  number: string;
  /** Show a verse, given in the Bible's own numbering, from a list scrolled this far. */
  onPlace: (place: Place, scroll: number) => void;
  /** Where to scroll the list to, when it comes back after the text moved. */
  scroll: number;
  /** The list is where it was: a later one, such as another number's, starts at its top. */
  onScrolled: () => void;
}) {
  const verses = useNumberVerses(module, number);
  const [books] = useBooksOf([module]);
  const language = useModules().data?.find((m) => m.id === module)?.language ?? "";
  const list = useRef<HTMLUListElement | null>(null);
  /** Where the page asked for last begins, until it has arrived. */
  const added = useRef<number | null>(null);
  const count = verses.data?.pages.reduce((n, p) => n + p.hits.length, 0) ?? 0;
  // The button goes with the last page, and would take the focus with it: to the added verses.
  useEffect(() => {
    const at = added.current;
    if (at === null || count <= at) return;
    added.current = null;
    if (!verses.hasNextPage) list.current?.children[at]?.querySelector("button")?.focus();
  }, [count, verses.hasNextPage]);
  const attach = useCallback(
    (ul: HTMLUListElement | null) => {
      list.current = ul;
      const box = scroller(ul);
      if (!box || !scroll) return;
      box.scrollTop = scroll;
      onScrolled();
    },
    [scroll, onScrolled],
  );
  if (verses.isError && !verses.data)
    return (
      <Banner tone="danger" title="Could not list the verses">
        {toIpcError(verses.error).message}
      </Banner>
    );
  const first = verses.data?.pages[0];
  if (!first)
    return (
      <p className="muted" role="status">
        Loading…
      </p>
    );
  const [building] = first.building;
  if (building) {
    const { done, total } = building.progress;
    return (
      <Progress
        label={`Building the search index for the ${module}…`}
        {...(total > 0 ? { value: (done / total) * 100 } : {})}
      />
    );
  }
  const hits = (verses.data?.pages ?? []).flatMap((p) => p.hits);
  const left = Math.min(VERSES_PAGE, first.total - hits.length);
  const more = () => {
    if (verses.isFetchingNextPage) return;
    added.current = hits.length;
    void verses.fetchNextPage();
  };
  return (
    <>
      <p className="muted" style={{ fontSize: 13.5, marginBottom: 12 }}>
        {first.total === 1 ? "1 verse" : `${first.total.toLocaleString("en")} verses`} in the{" "}
        {module} {first.total === 1 ? "has" : "have"} {shortNumber(number)}
      </p>
      <ul
        ref={attach}
        className="flex list-none flex-col gap-3 p-0"
        aria-label={`Verses with ${number}`}
      >
        {hits.map(({ texts }) => {
          const text = texts[0];
          if (!text) return null;
          const { book, chapter, verse } = text.place;
          const name = books?.find((b) => b.osis === book)?.name ?? book;
          return (
            <li key={`${book}.${chapter}.${verse}`}>
              <Card className="relative hover:bg-[var(--brand-tint)]">
                {/* The button covers the card, so the whole card shows the verse. */}
                <button
                  type="button"
                  className="mb-2 block cursor-pointer bg-transparent p-0 font-bold text-[var(--brand-strong)] [font-family:inherit] after:absolute after:inset-0"
                  onClick={() => onPlace(text.place, scroller(list.current)?.scrollTop ?? 0)}
                >
                  {name} {chapter}:{verse}
                </button>
                <Verse text={text} language={language} />
              </Card>
            </li>
          );
        })}
      </ul>
      {verses.hasNextPage ? (
        <Button
          className="mt-3"
          // Not `disabled`, which would drop the focus while the page is read.
          aria-disabled={verses.isFetchingNextPage}
          onClick={more}
        >
          Show {left} more
        </Button>
      ) : null}
    </>
  );
}
