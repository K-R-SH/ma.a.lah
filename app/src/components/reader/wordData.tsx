import { Banner } from "@/components/ds/Banner";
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

/** Says why Study marks change nothing in the versions that carry no word data. */
export function NoWordData({ versions, title }: { versions: string[]; title: string }) {
  if (versions.length === 0) return null;
  const names = new Intl.ListFormat("en").format(versions);
  return (
    <Banner tone="info" title="No word data here" className="mb-3">
      {`${names} ${versions.length > 1 ? "have" : "has"} no Strong's numbers or grammar codes in ${title}, so Study marks have nothing to show there.`}
    </Banner>
  );
}
