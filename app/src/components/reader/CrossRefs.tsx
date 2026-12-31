import { useQuery } from "@tanstack/react-query";
import { Fragment } from "react";
import { Link } from "react-router-dom";
import { Banner } from "@/components/ds/Banner";
import { IconButton } from "@/components/ds/Button";
import { Dock } from "@/components/reader/Dock";
import { usePreviews } from "@/components/reader/Previews";
import type { VerseRef } from "@/components/reader/words";
import { toIpcError } from "@/ipc/api";
import { useApi } from "@/ipc/context";
import { BOOK_NAMES } from "@/ipc/generated/BookNames";
import type { CrossReferences, Inline, PassageGroup, PassageTable } from "@/ipc/types";

const HEADINGS: Record<PassageTable, string> = {
  used_here: "Old Testament used here",
  used_in_new: "Used in the New Testament",
  old_testament_parallel: "Old Testament parallels",
  gospel_harmony: "Gospel harmony",
};

/** The cross-references of a verse, docked under the text. */
export function CrossRefsDock({
  at,
  chosen,
  focus,
  onClose,
}: {
  at: VerseRef;
  /** Changes each time the menu asks for cross-references. */
  chosen: object;
  focus: boolean;
  onClose: () => void;
}) {
  const api = useApi();
  const { module, book, chapter, verse } = at;
  const title = `${BOOK_NAMES[book] ?? book} ${chapter}:${verse}`;
  const found = useQuery({
    queryKey: ["cross-references", module, book, chapter, verse],
    queryFn: () => api.crossReferences(module, book, chapter, verse),
  });
  return (
    <Dock
      label="Cross-references"
      resizeLabel="Resize cross-references"
      // No word to keep in view.
      focusKey={`xref ${module} ${book} ${chapter} ${verse}`}
      focus={focus}
      chosen={chosen}
      onClose={onClose}
    >
      <div className="flex flex-none items-center gap-3 pt-3 pr-3 pl-5 @min-[600px]:pl-6">
        <h2 className="label">Cross-references</h2>
        <p className="min-w-0 flex-1 truncate" style={{ fontSize: 14, fontWeight: 700 }}>
          {title}
        </p>
        <IconButton icon="x" label="Close cross-references" onClick={() => onClose()} />
      </div>
      {/* biome-ignore lint/a11y/noNoninteractiveTabindex: a region that scrolls takes the focus, so that keys scroll it */}
      <div className="min-h-0 flex-1 overflow-y-auto px-4 pb-6" tabIndex={0}>
        <div className="mx-auto" style={{ maxWidth: 720 }}>
          {found.data ? (
            <Found module={module} title={title} found={found.data} />
          ) : found.error ? (
            <Banner tone="danger" title="Could not read the cross-references">
              {toIpcError(found.error).message}
            </Banner>
          ) : null}
        </div>
      </div>
    </Dock>
  );
}

function Found({
  module,
  title,
  found,
}: {
  module: string;
  title: string;
  found: CrossReferences;
}) {
  const { groups, installed, entry, firstWords } = found;
  const tables = [...new Set(groups.map((g) => g.table))];
  return (
    <>
      {tables.map((table) => (
        <section key={table} className="pt-3">
          <h3 className="label">{HEADINGS[table]}</h3>
          {groups
            .filter((g) => g.table === table)
            .map((group, i) => (
              // biome-ignore lint/suspicious/noArrayIndexKey: the rows never change order
              <Row key={i} module={module} title={title} group={group} firstWords={firstWords} />
            ))}
        </section>
      ))}
      {entry.length > 0 ? (
        <section className="pt-4">
          <h3 className="label pb-2">Treasury of Scripture Knowledge</h3>
          <Entry module={module} entry={entry} firstWords={firstWords} />
        </section>
      ) : null}
      {/* No picture when TSK is missing: the dock is short, and the button must be in sight. */}
      {!installed ? (
        <div className="ml-empty">
          <h3 className="ml-empty__title">The Treasury is not installed</h3>
          <p className="ml-empty__text">Install it from the Library to see its references.</p>
          <Link to="/library" className="ml-btn ml-btn--primary">
            Open Library
          </Link>
        </div>
      ) : groups.length === 0 && entry.length === 0 ? (
        <p className="muted pt-4">There are no cross-references for this verse.</p>
      ) : null}
    </>
  );
}

type FirstWords = CrossReferences["firstWords"];

function Row({
  module,
  title,
  group,
  firstWords,
}: {
  module: string;
  title: string;
  group: PassageGroup;
  firstWords: FirstWords;
}) {
  const lead =
    group.title ?? (group.table === "used_in_new" ? `${title} is quoted in` : `${title} quotes`);
  return (
    <div className="pt-2">
      <p className="pb-1" style={{ fontSize: 14 }}>
        {lead}
      </p>
      {group.passages.map((p) => (
        <Reference
          key={p.target}
          module={module}
          target={p.target}
          label={p.label}
          words={firstWords[p.target]}
        />
      ))}
    </div>
  );
}

/** A row that opens a preview: the reference above the first words of its passage. */
function Reference({
  module,
  target,
  label,
  words,
}: {
  module: string;
  target: string;
  label: string;
  words: string | undefined;
}) {
  const { open, isOpen } = usePreviews();
  return (
    <button
      type="button"
      className="ml-ref"
      aria-haspopup="dialog"
      aria-expanded={isOpen(module, target)}
      onClick={() => open(module, target)}
    >
      <span className="ml-ref__label">{label}</span>
      {words ? <span className="ml-ref__words">{words}</span> : null}
    </button>
  );
}

const textOf = (inline: Inline): string =>
  inline.type === "text"
    ? inline.text
    : "children" in inline
      ? inline.children.map(textOf).join("")
      : "";

/** The lines of an entry, as it is written. */
function linesOf(entry: Inline[]): Inline[][] {
  const lines: Inline[][] = [[]];
  for (const piece of entry) {
    if (piece.type === "break") lines.push([]);
    else lines.at(-1)?.push(piece);
  }
  return lines.filter((line) => line.some((p) => textOf(p).trim() !== ""));
}

const hasReference = (line: Inline[] | undefined) =>
  !!line?.some((p) => p.type === "reference" && p.target);

/** TSK's entry: its phrases and remarks, each followed by their references. */
function Entry({
  module,
  entry,
  firstWords,
}: {
  module: string;
  entry: Inline[];
  firstWords: FirstWords;
}) {
  const lines = linesOf(entry);
  return (
    <>
      {lines.map((line, i) => {
        const references = hasReference(line);
        // A line of words above a line of references is the phrase they belong to.
        const phrase = !references && hasReference(lines[i + 1]);
        return (
          <div
            // biome-ignore lint/suspicious/noArrayIndexKey: the lines never change order
            key={i}
            className={references ? "pb-2" : "pb-1"}
            style={{
              fontFamily: "var(--font-serif)",
              fontSize: 16,
              lineHeight: "26px",
              fontWeight: phrase ? 700 : 400,
            }}
          >
            {line.map((piece, j) => {
              const key = j;
              if (piece.type === "reference" && piece.target)
                return (
                  <Reference
                    key={key}
                    module={module}
                    target={piece.target}
                    label={textOf(piece)}
                    words={firstWords[piece.target]}
                  />
                );
              const words = textOf(piece);
              if (!references) return <Fragment key={key}>{words}</Fragment>;
              // Between two rows, a `;` says nothing; words there get a line of their own.
              return /[\p{L}\p{N}]/u.test(words) ? <p key={key}>{words}</p> : null;
            })}
          </div>
        );
      })}
    </>
  );
}
