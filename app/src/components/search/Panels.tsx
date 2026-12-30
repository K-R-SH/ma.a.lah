import { Button } from "@/components/ds/Button";
import { Card } from "@/components/ds/Card";
import { shortNumber } from "@/components/reader/words";
import { useLexiconEntry } from "@/hooks/queries";
import type { StrongsMatch } from "@/ipc/types";
import { cn } from "@/lib/utils";

const HEADWORD = { font: "400 28px/38px var(--font-original)", overflowWrap: "anywhere" } as const;

/** What a compact button is called: what it shows, then what it does. */
const buttonName = (m: StrongsMatch) =>
  `${[m.headword, m.number].filter(Boolean).join(" ")} · ${m.count}: search every verse`;

/** The numbers the matched words carry, each with a search of its own. */
export function Matches({
  matches,
  basis,
  compact,
  onSearch,
}: {
  /** A narrow window: one button a number, so that the verses stay in sight. */
  compact: boolean;
  matches: StrongsMatch[];
  /** How many of the verses found were looked at, when that is not all of them. */
  basis: number | null;
  onSearch: (number: string) => void;
}) {
  return (
    <Card aria-label="Matches by Strong's number">
      <h2 className="label" style={{ marginBottom: 10 }}>
        Matches by Strong's number
      </h2>
      <ul className={cn("m-0 flex list-none p-0", compact ? "flex-wrap gap-2" : "flex-col gap-4")}>
        {matches.map((m) => (
          <li key={m.number}>
            {compact ? (
              <Button
                size="sm"
                // The visible words come first, so that asking for them by voice finds the button.
                aria-label={buttonName(m)}
                onClick={() => onSearch(m.number)}
                style={{ minHeight: 44 }}
              >
                {m.headword ? (
                  <span lang={m.number.startsWith("G") ? "grc" : "he"}>{m.headword} </span>
                ) : null}
                {m.number} · {m.count}
              </Button>
            ) : (
              <>
                {m.headword ? (
                  <p lang={m.number.startsWith("G") ? "grc" : "he"} style={HEADWORD}>
                    {m.headword}
                  </p>
                ) : null}
                <p className="muted" style={{ fontSize: 14, marginBottom: 8 }}>
                  {[m.number, m.transliteration, m.count === 1 ? "1 verse" : `${m.count} verses`]
                    .filter(Boolean)
                    .join(" · ")}
                </p>
                <Button className="w-full justify-center" onClick={() => onSearch(m.number)}>
                  Search every verse with {m.number}
                </Button>
              </>
            )}
          </li>
        ))}
      </ul>
      {basis ? (
        <p className="muted" style={{ fontSize: 13, marginTop: 10 }}>
          Counted in the first {basis} verses found.
        </p>
      ) : null}
    </Card>
  );
}

/** What the lexicon calls a number that was searched. Nothing, when it has no entry. */
export function Headword({ number }: { number: string }) {
  const entry = useLexiconEntry(number).data;
  if (!entry?.headword && !entry?.transliteration) return null;
  return (
    <p className="muted" style={{ fontSize: 14 }}>
      {shortNumber(number)}
      {entry.headword ? (
        <>
          {" · "}
          <span lang={number.startsWith("G") ? "grc" : "he"} style={{ ...HEADWORD, fontSize: 22 }}>
            {entry.headword}
          </span>
        </>
      ) : null}
      {entry.transliteration ? ` · ${entry.transliteration}` : ""}
    </p>
  );
}
