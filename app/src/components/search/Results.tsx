import { Link } from "react-router-dom";
import { Card } from "@/components/ds/Card";
import { Pagination } from "@/components/ds/Pagination";
import { useBooks } from "@/hooks/queries";
import { PAGE } from "@/hooks/search";
import type { Hit, ModuleSummary } from "@/ipc/types";
import { readPath } from "@/lib/place";

/** The verses found, in Bible order. Choosing one opens the Reader there. */
export function Results({
  hits,
  bible,
  rtl,
  pages,
}: {
  hits: Hit[];
  bible: ModuleSummary;
  rtl: boolean;
  /** Set when there is more than one page. */
  pages: { total: number; page: number; onChange: (page: number) => void; compact: boolean } | null;
}) {
  const books = useBooks(bible.id);
  const nameOf = (osis: string) => books.data?.find((b) => b.osis === osis)?.name ?? osis;
  return (
    <>
      <ul className="flex list-none flex-col gap-3 p-0" aria-label="Results" tabIndex={-1}>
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
      {pages ? (
        <Pagination
          label="Pages of results"
          count={pages.total}
          pageSize={PAGE}
          page={pages.page}
          onChange={pages.onChange}
          compact={pages.compact}
        />
      ) : null}
    </>
  );
}
