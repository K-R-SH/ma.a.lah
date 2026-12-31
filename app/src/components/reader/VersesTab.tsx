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

/** The verses of the Bible the word was tapped in that have the number on show. */
export function VersesTab({
  module,
  number,
  onPlace,
}: {
  module: string;
  number: string;
  /** Show a verse, given in the Bible's own numbering. */
  onPlace: (place: Place) => void;
}) {
  const verses = useNumberVerses(module, number);
  const [books] = useBooksOf([module]);
  const language = useModules().data?.find((m) => m.id === module)?.language ?? "";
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
  return (
    <>
      <p className="muted" style={{ fontSize: 13.5, marginBottom: 12 }}>
        {first.total === 1 ? "1 verse" : `${first.total.toLocaleString("en")} verses`} in the{" "}
        {module} {first.total === 1 ? "has" : "have"} {shortNumber(number)}
      </p>
      <ul className="flex list-none flex-col gap-3 p-0" aria-label={`Verses with ${number}`}>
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
                  onClick={() => onPlace(text.place)}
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
          disabled={verses.isFetchingNextPage}
          onClick={() => void verses.fetchNextPage()}
        >
          Show {left} more
        </Button>
      ) : null}
    </>
  );
}
