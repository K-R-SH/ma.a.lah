import { Link } from "react-router-dom";
import { Card } from "@/components/ds/Card";
import { Pagination } from "@/components/ds/Pagination";
import { useBooksOf } from "@/hooks/queries";
import { PAGE } from "@/hooks/search";
import type { Hit, HitText, ModuleSummary } from "@/ipc/types";
import { readPath } from "@/lib/place";

/** The verses found, one row each. Choosing a row opens the Reader at its first Bible's verse. */
export function Results({
  hits,
  bibles,
  pages,
}: {
  hits: Hit[];
  /** The Bibles searched. */
  bibles: ModuleSummary[];
  /** Set when there is more than one page. */
  pages: { total: number; page: number; onChange: (page: number) => void; compact: boolean } | null;
}) {
  const books = useBooksOf(bibles.map((b) => b.id));
  const reference = ({ module, place }: HitText) => {
    const own = books[bibles.findIndex((b) => b.id === module)];
    const name = own?.find((b) => b.osis === place.book)?.name ?? place.book;
    return `${name} ${place.chapter}:${place.verse}`;
  };
  const several = bibles.length > 1;
  return (
    <>
      <ul className="flex list-none flex-col gap-3 p-0" aria-label="Results" tabIndex={-1}>
        {hits.map((hit) => {
          const [first] = hit.texts;
          if (!first) return null;
          const title = reference(first);
          return (
            <li
              key={`${first.module}.${first.place.book}.${first.place.chapter}.${first.place.verse}`}
            >
              <Card className="relative hover:bg-[var(--brand-tint)]">
                <div className="mb-2 flex items-center gap-3">
                  {/* The link covers the card, so the whole card opens the verse. */}
                  <Link
                    to={readPath(first.module, first.place)}
                    className="font-bold text-[var(--brand-strong)] no-underline after:absolute after:inset-0"
                  >
                    {title}
                  </Link>
                  {several ? null : <span className="ml-chip ml-chip--muted">{first.module}</span>}
                </div>
                {hit.texts.map((t) => {
                  const own = reference(t);
                  const language = bibles.find((b) => b.id === t.module)?.language ?? "";
                  return (
                    <div key={`${t.module}.${own}`} className={several ? "mt-2" : undefined}>
                      {several ? (
                        <p className="m-0 flex items-center gap-2">
                          <span className="ml-chip ml-chip--muted">{t.module}</span>
                          {/* Said only where this Bible numbers the verse its own way. */}
                          {own === title ? null : <span className="muted text-[13px]">{own}</span>}
                        </p>
                      ) : null}
                      <Verse text={t} language={language} />
                    </div>
                  );
                })}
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

/** Languages whose verses read from the right. */
const RIGHT_TO_LEFT = ["ar", "arc", "fa", "he", "hbo", "heb", "syr", "ur"];

export function Verse({ text, language }: { text: HitText; language: string }) {
  return (
    <p
      lang={language || undefined}
      dir={RIGHT_TO_LEFT.includes(language) ? "rtl" : "ltr"}
      style={{ font: "400 17px/1.6 var(--font-serif)", margin: 0, overflowWrap: "anywhere" }}
    >
      {text.text.map((piece, i) =>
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
  );
}
