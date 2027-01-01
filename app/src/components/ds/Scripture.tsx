import type { CSSProperties, ReactNode } from "react";
import type { WordMarks } from "@/components/reader/grammar";
import { cn } from "@/lib/utils";

export function Scripture({
  study,
  grammar,
  className,
  style,
  children,
}: {
  study?: boolean;
  grammar?: boolean;
  className?: string;
  style?: CSSProperties;
  children: ReactNode;
}) {
  return (
    <article
      className={cn(
        "ml-scripture",
        study && "ml-scripture--study",
        grammar && "ml-scripture--grammar",
        className,
      )}
      style={style}
    >
      {children}
    </article>
  );
}

export function VerseNumber({
  n,
  id,
  menu,
}: {
  n: number;
  id?: string;
  /** Where the verse is, when its number opens the verse menu. */
  menu?: { book: string; chapter: number } | undefined;
}) {
  if (menu)
    return (
      <button
        type="button"
        className="ml-vn ml-vn--menu"
        aria-haspopup="menu"
        aria-expanded={false}
        aria-label={`Verse ${n}`}
        // Which number holds the tab stop is kept on the page (see useWordKeys).
        tabIndex={-1}
        id={id}
        data-verse={n}
        data-book={menu.book}
        data-chapter={menu.chapter}
      >
        {n}
      </button>
    );
  return (
    <span className="ml-vn" role="img" aria-label={`Verse ${n}`} id={id} data-verse={n}>
      {n}
    </span>
  );
}

export function RedLetter({ children }: { children: ReactNode }) {
  return <span className="ml-rl">{children}</span>;
}

/** A word that has Strong's data. In the Settings preview it is not interactive. */
export function StrongsWord({
  children,
  data,
  line,
}: {
  children: ReactNode;
  /** The grammar the line below shows. */
  line?: WordMarks;
  /** What the word study will use. Not shown. */
  data?: { strongs: string; lemma: string; morph: string };
}) {
  return (
    <span
      className="ml-sw"
      data-strongs={data?.strongs}
      data-lemma={data?.lemma || undefined}
      data-morph={data?.morph || undefined}
      {...line}
    >
      {children}
    </span>
  );
}
