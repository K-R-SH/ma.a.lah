/**
 * Which words light up with the chosen one, as STEP does it (`step.passage.js`, `highlightStrong`
 * and `blacklistedStrongs`, and `step.util.js`, `suppressHighlight`, BSD-3-Clause, see
 * THIRD-PARTY-NOTICES.md): every word that carries one of its numbers, except that the Greek
 * article lights nothing, and the numbers of other very common words (`and`, the object marker) do
 * not light every place they stand. The words whose numbers STEP's lexicon gives as related are
 * marked too, more lightly.
 */
import { shortNumber } from "@/components/reader/words";

/** A number without the letter some texts add to tell its meanings apart (`H1254a`). */
const base = (strongs: string) => shortNumber(strongs).replace(/[^\d]+$/, "");

const COMMON = new Set(
  [
    "H0 H408 H413 H428 H518 H505 H834 H853 H996 H1571 H1768 H1961 H1992 H2088 H3588 H3651 H3967",
    "H4480 H5704 H5705 H5921 H5922 H5973 H6240 H8033",
    "G0 G1063 G1161 G1473 G1565 G1699 G2532 G3588 G3739 G3748 G3754 G3778 G4674 G5100 G5101 G846",
    "G1438 G1683 G1691 G1698 G1700 G2228 G2248 G2249 G2254 G2257 G2504 G3165 G3427 G3450 G4571",
    "G4671 G4675 G4771 G5023 G5026 G5037 G5124 G5126 G5127 G5129 G5209 G5210 G5213 G5216",
  ]
    .join(" ")
    .split(" "),
);

/** STEP's `blacklistedStrongs`: the Greek article, and no number. These light nothing. */
const NEVER = new Set(["G0", "G3588", "H0"]);

/** Whether the number is of a word too common to mark wherever it stands. H9000 and up are too. */
export const isCommon = (strongs: string) => {
  const number = base(strongs);
  return COMMON.has(number) || /^H9\d{3}$/.test(number);
};

export interface Highlight {
  /** The numbers whose words are marked. */
  numbers: readonly string[];
  /** Numbers related to them, whose words are marked more lightly. */
  similar: ReadonlySet<string>;
}

/**
 * The numbers that light up when a word with `strongs` is chosen: its first, and the others that
 * are not common. When the person has gone to a number that an entry mentions, that one instead.
 */
export function litNumbers(strongs: readonly string[], viewing: string | null): string[] {
  const lit =
    viewing && !strongs.includes(viewing)
      ? [viewing]
      : strongs.filter((n, i) => i === 0 || !isCommon(n));
  return lit.map(base).filter((n) => !NEVER.has(n));
}

/** How a word with `strongs` is marked. A common number counts only where it stands first. */
export function markOf(
  strongs: readonly string[],
  highlight: Highlight,
): "related" | "similar" | undefined {
  const own = strongs.map(base);
  if (highlight.numbers.some((n) => (isCommon(n) ? own[0] === n : own.includes(n))))
    return "related";
  return own.some((n) => highlight.similar.has(n) && !isCommon(n)) ? "similar" : undefined;
}
