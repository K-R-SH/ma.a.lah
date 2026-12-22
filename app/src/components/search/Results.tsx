import { Link } from "react-router-dom";
import { Button } from "@/components/ds/Button";
import { Card } from "@/components/ds/Card";
import { useBooks } from "@/hooks/queries";
import type { Hit, ModuleSummary } from "@/ipc/types";
import { readPath } from "@/lib/place";

/** The verses found, in Bible order. Choosing one opens the Reader there. */
export function Results({
  hits,
  bible,
  rtl,
  more,
}: {
  hits: Hit[];
  bible: ModuleSummary;
  rtl: boolean;
  /** Set while there are more than are shown. */
  more: { load: () => void; loading: boolean; count: number } | null;
}) {
  const books = useBooks(bible.id);
  const nameOf = (osis: string) => books.data?.find((b) => b.osis === osis)?.name ?? osis;
  return (
    <>
      <ul className="flex list-none flex-col gap-3 p-0" aria-label="Results">
        {hits.map((hit) => {
          const { book, chapter, verse } = hit.place;
          return (
            <li key={`${book}.${chapter}.${verse}`}>
              <Card className="relative hover:bg-[var(--brand-tint)]">
                <div className="mb-2 flex items-center gap-3">
                  {/* The link covers the card, so the whole card opens the verse. */}
                  <Link
                    to={readPath(bible.id, hit.place)}
                    className="font-bold text-[var(--brand-strong)] no-underline after:absolute after:inset-0"
                  >
                    {nameOf(book)} {chapter}:{verse}
                  </Link>
                  <span className="ml-chip ml-chip--muted">{bible.id}</span>
                </div>
                <p
                  lang={bible.language || undefined}
                  dir={rtl ? "rtl" : "ltr"}
                  style={{
                    font: "400 17px/1.6 var(--font-serif)",
                    margin: 0,
                    overflowWrap: "anywhere",
                  }}
                >
                  {hit.text.map((piece, i) =>
                    piece.marked ? (
                      // biome-ignore lint/suspicious/noArrayIndexKey: the pieces never change order
                      <mark key={i} className="rounded-sm bg-[var(--phrase-highlight)] text-ink">
                        {piece.text}
                      </mark>
                    ) : (
                      // biome-ignore lint/suspicious/noArrayIndexKey: the pieces never change order
                      <span key={i}>{piece.text}</span>
                    ),
                  )}
                </p>
              </Card>
            </li>
          );
        })}
      </ul>
      {more ? (
        <div className="mt-4 flex justify-center">
          <Button onClick={more.load} disabled={more.loading}>
            Show {more.count} more
          </Button>
        </div>
      ) : null}
    </>
  );
}
