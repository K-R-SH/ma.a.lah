import type { Api } from "./api";
import { BOOK_NAMES } from "./generated/BookNames";
import type { CrossReferences, Inline, PassageRef } from "./types";

export interface FakeCrossRefOptions {
  /** The Treasury of Scripture Knowledge has been removed. */
  noTreasury?: boolean;
}

export type FakeCrossRefs = Pick<Api, "crossReferences" | "passageText">;

const ref = (label: string, target: string): PassageRef => ({ label, target });

const text = (value: string): Inline => ({ type: "text", text: value, marks: [] });
const br: Inline = { type: "break" };
const link = ({ label, target }: PassageRef): Inline => ({
  type: "reference",
  target,
  children: [text(label)],
});

const ISAIAH = ref("Isaiah 40:12-14", "Isa.40.12-Isa.40.14");
const PSALMS = ref("Psalms 33:6,9", "Ps.33.6 Ps.33.9");

/** The verses that have references: Genesis 1:2 and John 3:3. Others have none. */
function references(book: string, chapter: number, verse: number): CrossReferences["groups"] {
  if (book === "Gen" && chapter === 1 && verse === 2) {
    return [
      {
        table: "used_in_new",
        passages: [ref("2 Corinthians 4:6", "2Cor.4.6")],
      },
    ];
  }
  if (book === "John" && chapter === 3 && verse === 3) {
    return [
      {
        table: "gospel_harmony",
        title: "Jesus and Nicodemus",
        passages: [ref("Matthew 4:4", "Matt.4.4")],
      },
    ];
  }
  return [];
}

function entry(book: string, chapter: number, verse: number): Inline[] {
  if (chapter !== 1 && chapter !== 3) return [];
  if ((book === "Gen" && verse === 2) || (book === "John" && verse === 3)) {
    return [
      text("without."),
      br,
      link(PSALMS),
      text("; "),
      link(ISAIAH),
      br,
      text("That is, as another renders it, “empty and waste”."),
      br,
      { type: "reference", children: [text("see above")] },
    ];
  }
  return [];
}

export function createFakeCrossRefs(options: FakeCrossRefOptions): FakeCrossRefs {
  return {
    async crossReferences(_module, book, chapter, verse) {
      const installed = !options.noTreasury;
      const groups = references(book, chapter, verse);
      const found = installed ? entry(book, chapter, verse) : [];
      const targets = [
        ...groups.flatMap((g) => g.passages.map((p) => p.target)),
        ...found.flatMap((p) => (p.type === "reference" && p.target ? [p.target] : [])),
      ];
      return {
        groups,
        installed,
        entry: found,
        firstWords: Object.fromEntries(targets.map((t) => [t, `The first words of ${t}`])),
      };
    },
    async passageText(module, target) {
      const [book = "", chapter = "1", verse = "1"] = (target.split(/[ -]/)[0] ?? "").split(".");
      const label = `${BOOK_NAMES[book] ?? book} ${chapter}:${verse}`;
      const many = target.includes("-");
      return {
        label,
        module,
        place: { book, chapter: Number(chapter), verse: Number(verse) },
        verses: Array.from({ length: many ? 3 : 1 }, (_, i) => ({
          chapter: Number(chapter),
          verse: Number(verse) + i,
          text: `The words of ${label}, part ${i + 1}.`,
        })),
        more: false,
      };
    },
  };
}
