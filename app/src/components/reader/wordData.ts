import type { Block, Inline } from "@/ipc/types";

const inlineHasData = (node: Inline): boolean =>
  node.type === "word" && (node.strongs.length > 0 || node.morph.length > 0)
    ? true
    : "children" in node && node.children.some(inlineHasData);

/** Whether any word of these blocks has something the word study can show. */
export function hasWordData(blocks: Block[]): boolean {
  return blocks.some((b) =>
    b.type === "lines"
      ? b.lines.some((l) => l.children.some(inlineHasData))
      : b.children.some(inlineHasData),
  );
}

/** What to say when Study marks are asked for where these versions have no word data. */
export function noWordDataMessage(versions: readonly string[]): string | undefined {
  if (versions.length === 0) return undefined;
  const names = new Intl.ListFormat("en").format(versions);
  return `${names} ${versions.length > 1 ? "have" : "has"} no word data here`;
}
