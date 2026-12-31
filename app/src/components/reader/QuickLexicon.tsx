import { Popover } from "@ark-ui/react/popover";
import { QUICK } from "@/components/reader/useQuickLexicon";
import { COUNTED_IN, parsingLine } from "@/components/reader/WordPanel";
import { findWord, type PickedWord, shortNumber } from "@/components/reader/words";
import { useLexiconEntry, useMorphology } from "@/hooks/queries";
import { useCountStrongs } from "@/hooks/search";
import { toIpcError } from "@/ipc/api";
import type { LexiconEntry, Piece, Sense } from "@/ipc/types";

/** `G0025G` as the text writes it, `G25G`. */
const unpadded = (number: string) => number.replace(/^([GH])0+/, "$1");

/** The sense the verse tells, or else the first. */
function senseOf(entry: LexiconEntry | undefined, told: string | undefined): Sense | undefined {
  return entry?.senses?.find((s) => unpadded(s.number) === told) ?? entry?.senses?.[0];
}

const plain = (pieces: Piece[]) =>
  pieces.map((p) => (p.kind === "link" ? shortNumber(p.number) : p.text)).join("");

/** The short meaning: the sense's own, or the installed lexicon's. */
function meaningOf(entry: LexiconEntry, sense: Sense | undefined): string {
  const own = sense?.meaning.map((r) => ("text" in r ? r.text : "")).join("") ?? "";
  return own.trim() || plain(entry.meaning).trim();
}

/** One number: its gloss, the original word and how it sounds. */
function QuickNumber({
  number,
  told,
  alone,
}: {
  number: string;
  told: string | undefined;
  /** The word's only number, which has room for its meaning. */
  alone: boolean;
}) {
  const entry = useLexiconEntry(number);
  const e = entry.data;
  const sense = senseOf(e, told);
  const meaning = e && alone ? meaningOf(e, sense) : "";
  return (
    <div className="ml-quick__number">
      <div className="flex items-start justify-between gap-3">
        <p className="ml-quick__gloss">{sense?.gloss ?? e?.transliteration ?? ""}</p>
        <span className="ml-chip ml-chip--warn">{shortNumber(number)}</span>
      </div>
      {entry.isError ? <p className="muted m-0">{toIpcError(entry.error).message}</p> : null}
      {e?.headword ? (
        <p className="m-0">
          <span className="ml-quick__original" lang={number.startsWith("H") ? "he" : "grc"}>
            {e.headword}
          </span>{" "}
          <span className="muted">{e.transliteration}</span>
        </p>
      ) : null}
      {meaning ? <p className="ml-quick__meaning">{meaning}</p> : null}
    </div>
  );
}

/** In how many verses, and what the word's grammar code says. */
function Facts({ word, number }: { word: PickedWord; number: string }) {
  const count = useCountStrongs(word.group, number).data;
  // As in the word panel: a code matched from the Hebrew or Greek belongs to one number.
  const matched = word.matched?.find((m) => m.strongs === number);
  const own = word.matched?.length ? (matched?.code ? [matched.code] : []) : word.morph;
  const morph = useMorphology(
    word.strongs.length > 1 ? own.filter((c) => !c.startsWith("strongMorph:")) : own,
  );
  const found =
    count?.state === "ready"
      ? `${count.count.toLocaleString("en")} ${count.count === 1 ? "verse" : "verses"} ${COUNTED_IN[
          count.scope
        ].replace(/^In/, "in")}`
      : null;
  const line = [found, parsingLine(morph.data)].filter(Boolean).join(" · ");
  return line ? (
    <p className="muted m-0" style={{ fontSize: 12.5, marginTop: 6 }}>
      {line}
    </p>
  ) : null;
}

/**
 * A word's meaning at a glance, beside the word and never over it. The pointer can move into it,
 * Escape closes it, and "More" opens the word panel.
 */
export function QuickLexicon({
  word,
  onMore,
  onStay,
  onLeave,
}: {
  word: PickedWord;
  onMore: (byKeyboard: boolean) => void;
  onStay: () => void;
  onLeave: () => void;
}) {
  const [first] = word.strongs;
  if (!first) return null;
  return (
    <Popover.Root
      key={word.key}
      open
      autoFocus={false}
      closeOnEscape={false}
      closeOnInteractOutside={false}
      positioning={{
        placement: "bottom",
        gutter: 8,
        getAnchorRect: () => findWord(document, word.key)?.getBoundingClientRect() ?? null,
      }}
    >
      <Popover.Positioner>
        <Popover.Content
          {...{ [QUICK]: true }}
          className="ml-card ml-card--raised ml-quick"
          aria-label="Quick lexicon"
          onPointerEnter={onStay}
          onPointerLeave={onLeave}
        >
          {word.strongs.map((n) => (
            <QuickNumber
              key={n}
              number={n}
              told={word.matched?.find((m) => m.strongs === n)?.sense}
              alone={word.strongs.length === 1}
            />
          ))}
          <Facts word={word} number={first} />
          <div className="ml-quick__foot">
            <button
              type="button"
              className="ml-btn ml-btn--sm ml-btn--ghost"
              onClick={(e) => onMore(e.detail === 0)}
            >
              More
            </button>
          </div>
        </Popover.Content>
      </Popover.Positioner>
    </Popover.Root>
  );
}
