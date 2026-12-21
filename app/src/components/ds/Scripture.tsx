import type { CSSProperties, ReactNode } from "react";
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

export function VerseNumber({ n, id }: { n: number; id?: string }) {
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
}: {
  children: ReactNode;
  /** What the word study will use. Not shown. */
  data?: { strongs: string; lemma: string; morph: string };
}) {
  return (
    <span
      className="ml-sw"
      data-strongs={data?.strongs}
      data-lemma={data?.lemma || undefined}
      data-morph={data?.morph || undefined}
    >
      {children}
    </span>
  );
}
