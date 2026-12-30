import { Fragment, useState } from "react";
import { Icon } from "@/components/ds/Icon";
import { Select } from "@/components/ds/Select";
import { lexiconSetting, useLexicons, useSettings, useUpdateSettings } from "@/hooks/queries";
import type { Run, Sense } from "@/ipc/types";

/** The name in the menu is without the licence, which the line under the entry states. */
const short = (name: string) => name.replace(/ \(.*\)$/, "");

/** Which lexicon the entries of this language come from. The choice is remembered. */
export function LexiconPicker({ number }: { number: string }) {
  const hebrew = number.startsWith("H");
  const lexicons = useLexicons(hebrew ? "hebrew" : "greek").data;
  const settings = useSettings().data;
  const { update } = useUpdateSettings();
  if (!lexicons || !settings) return null;
  const key = lexiconSetting(number);
  // A chosen lexicon that was removed leaves STEP's, which is what the app reads then.
  const value = lexicons.some((l) => l.id === settings[key]) ? settings[key] : "step";
  return (
    <div className="mb-3 flex min-w-0 items-center gap-2">
      <span className="muted" aria-hidden="true" style={{ fontSize: 13.5 }}>
        Lexicon
      </span>
      <Select
        label="Lexicon"
        chip
        value={value}
        onChange={(id) => update({ [key]: id })}
        options={lexicons.map((l) => ({ value: l.id, label: short(l.name) }))}
      />
    </div>
  );
}

function DefinitionRun({ run, onVerse }: { run: Run; onVerse: (target: string) => void }) {
  if (run.kind === "break") return <br />;
  if (run.kind === "ref")
    return (
      <button
        type="button"
        className="cursor-pointer bg-transparent p-0 text-(--brand-strong) underline [font:inherit]"
        onClick={() => onVerse(run.target)}
      >
        {run.text}
      </button>
    );
  return (
    <span
      style={{
        fontWeight: run.bold ? 700 : undefined,
        fontStyle: run.italic ? "italic" : undefined,
      }}
    >
      {run.text}
    </span>
  );
}

/** A definition: its runs of text, with each verse it names as a link to it. */
function Definition({ runs, onVerse }: { runs: Run[]; onVerse: (target: string) => void }) {
  return (
    <p
      style={{
        font: "400 16px/1.6 var(--font-serif)",
        marginBlock: "10px 12px",
        overflowWrap: "anywhere",
      }}
    >
      {runs.map((run, i) => (
        // biome-ignore lint/suspicious/noArrayIndexKey: the runs never change order
        <Fragment key={i}>
          <DefinitionRun run={run} onVerse={onVerse} />
        </Fragment>
      ))}
    </p>
  );
}

/** `G0001G` as the text writes it, `G1G`. */
const unpadded = (number: string) => number.replace(/^([GH])0+/, "$1");

/**
 * STEP's senses of a number. One sense is its gloss and definition; several (a word with more than
 * one meaning, or a name more than one person has) are a list, the first open.
 */
export function Senses({
  senses,
  first,
  onVerse,
}: {
  senses: Sense[];
  /** The extended number of the sense to open, when the verse tells which it is. */
  first?: string | undefined;
  onVerse: (target: string) => void;
}) {
  const [open, setOpen] = useState(() => {
    const told = first && senses.find((s) => unpadded(s.number) === first);
    return new Set([(told || senses[0])?.number]);
  });
  if (senses.length === 1) {
    const only = senses[0] as Sense;
    return (
      <>
        <p style={{ fontWeight: 600, fontSize: 17 }}>{only.gloss}</p>
        {only.meaning.length > 0 ? <Definition runs={only.meaning} onVerse={onVerse} /> : null}
      </>
    );
  }
  const toggle = (number: string) =>
    setOpen((now) => {
      const next = new Set(now);
      if (!next.delete(number)) next.add(number);
      return next;
    });
  return (
    <ul className="mb-3 list-none p-0">
      {senses.map((s) => {
        // A sense without a definition has nothing to open.
        const opens = s.meaning.length > 0;
        const shown = opens && open.has(s.number);
        const name = (
          <>
            <span style={{ fontWeight: 600 }}>{s.gloss}</span>
            <span className="muted" style={{ fontSize: 13 }}>
              {s.number}
            </span>
          </>
        );
        const row = "flex min-h-11 w-full items-center gap-2 px-1.5 text-left";
        return (
          <li key={s.number} className="border-t" style={{ borderColor: "var(--hairline)" }}>
            {opens ? (
              <button
                type="button"
                className={`${row} cursor-pointer bg-transparent [font:inherit]`}
                aria-expanded={shown}
                onClick={() => toggle(s.number)}
              >
                {name}
                <span className="ml-auto">
                  <Icon name="down" size={16} />
                </span>
              </button>
            ) : (
              <div className={row}>{name}</div>
            )}
            {shown ? (
              <div className="px-1.5">
                <Definition runs={s.meaning} onVerse={onVerse} />
              </div>
            ) : null}
          </li>
        );
      })}
    </ul>
  );
}
