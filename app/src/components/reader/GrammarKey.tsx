import {
  FORMS,
  inked,
  MOODS,
  pointing,
  type Shown,
  STEMS,
  TENSES,
} from "@/components/reader/grammar";
import type { GrammarMark, GrammarStyle, LineShape } from "@/ipc/types";

interface Entry {
  name: string;
  shape: LineShape;
  colour: string;
}

/**
 * The entries of one row of the key. A part that is switched off is left out, and so is one that
 * is drawn like the one before it (pluperfect like perfect, optative like subjunctive).
 */
function entries<K extends string, V extends string>(
  parts: { id: K; name: string; value: V }[],
  marks: Partial<Record<K, GrammarMark>>,
  draw: (id: K, value: V) => Omit<Entry, "name">,
): Entry[] {
  const out: Entry[] = [];
  for (const { id, name, value } of parts) {
    if (marks[id]?.off) continue;
    const entry = { name, ...draw(id, value) };
    const last = out.at(-1);
    const twin = (id === "pluperfect" || id === "optative") && last;
    if (twin && last.shape === entry.shape && last.colour === entry.colour) continue;
    out.push(entry);
  }
  return out;
}

function Row({ title, items }: { title: string; items: Entry[] }) {
  if (items.length === 0) return null;
  return (
    <div className="flex items-baseline gap-x-3 sm:gap-x-4">
      <span className="w-11 shrink-0 sm:w-14 font-semibold text-muted">{title}</span>
      <ul
        aria-label={title}
        className="m-0 flex min-w-0 list-none flex-wrap gap-x-3 gap-y-1 sm:gap-x-4 p-0"
      >
        {items.map((item) => (
          <li key={item.name}>
            <span className="ml-gram" data-line={item.shape} {...inked(item.colour)}>
              {item.name}
            </span>
          </li>
        ))}
      </ul>
    </div>
  );
}

const INK = "ink";

/** What the lines say, for the languages on show: shape in one row and colour in the other. */
export function GrammarKey({ shown, style }: { shown: Shown; style: GrammarStyle }) {
  const both = shown.greek && shown.hebrew;
  const languages = [
    shown.greek && {
      name: "Greek",
      line: entries(TENSES, style.tenses, (id, value) => ({
        shape: style.tenses[id]?.shape ?? value,
        colour: INK,
      })),
      colour: entries(MOODS, style.moods, (id, value) => ({
        shape: "solid",
        colour: style.moods[id]?.colour ?? value,
      })),
    },
    shown.hebrew && {
      name: "Hebrew",
      line: entries(FORMS, style.forms, (id, value) => ({
        shape: pointing(style.forms[id]?.shape ?? value, shown.rtl),
        colour: INK,
      })),
      colour: entries(STEMS, style.stems, (id, value) => ({
        shape: "solid",
        colour: style.stems[id]?.colour ?? value,
      })),
    },
  ];
  return (
    // The interface is English and left to right, whatever the Bible is.
    <section
      aria-label="Grammar key"
      lang="en"
      dir="ltr"
      // Scrolls when two languages do not fit a small screen, so the keyboard must reach it.
      // biome-ignore lint/a11y/noNoninteractiveTabindex: a scrollable region needs it
      tabIndex={0}
      className="flex max-h-[30dvh] flex-col gap-2 overflow-y-auto border-b border-b-[var(--hairline)] bg-[var(--surface-sunken)] px-4 py-3 text-[13px] leading-5 sm:px-6"
    >
      {languages.map(
        (language) =>
          language && (
            <div key={language.name} className="flex flex-col gap-2">
              {both ? <h2 className="label">{language.name}</h2> : null}
              <Row title="Line" items={language.line} />
              <Row title="Colour" items={language.colour} />
            </div>
          ),
      )}
      {shown.matched ? (
        <p className="text-muted">Some grammar is matched from the Hebrew and Greek texts.</p>
      ) : null}
    </section>
  );
}
