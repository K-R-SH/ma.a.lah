import type { ReactNode } from "react";
import { ColorPicker, type Swatch } from "@/components/ds/ColorPicker";
import { SWATCHES } from "@/components/ds/colour";
import { Select } from "@/components/ds/Select";
import { Switch } from "@/components/ds/Switch";
import {
  colourOf,
  DEFAULT_GENDER,
  DEFAULT_WEIGHT,
  FORMS,
  MOODS,
  type Part,
  STEMS,
  shapeOf,
  TENSES,
} from "@/components/reader/grammar";
import { type Group, type PartId, withMark } from "@/components/reader/grammarSets";
import { ShapePicker } from "@/components/reader/ShapePicker";
import type { Gender, GrammarStyle, LineShape, Tint, Weight } from "@/ipc/types";

type Change = (next: GrammarStyle) => void;

/** One of the editor's lists: a title and its rows. */
export function Panel({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section
      aria-label={title}
      className="rounded-[var(--radius-md)] border border-[var(--hairline)] bg-[var(--surface)]"
    >
      <h3 className="label m-0 px-3 pt-3 pb-1">{title}</h3>
      {children}
    </section>
  );
}

function Line({ name, children }: { name: string; children: ReactNode }) {
  return (
    <div className="flex min-h-14 items-center gap-3 border-t border-t-[var(--hairline)] px-3 first-of-type:border-t-0">
      <span className="min-w-0 flex-1">{name}</span>
      {children}
    </div>
  );
}

const capital = (word: string) => word.charAt(0).toUpperCase() + word.slice(1);

/**
 * A row for each part of one kind, with the shape of its line or its colour, and its switch.
 * The Greek lists use the grammar's own terms; the key says them in plain words.
 */
function Parts({
  title,
  group,
  parts,
  by,
  style,
  onChange,
}: {
  title: string;
  group: Group;
  parts: Part<PartId, unknown, unknown>[];
  by: "shape" | "colour";
  style: GrammarStyle;
  onChange: Change;
}) {
  const marks = style[group] as Partial<
    Record<PartId, { shape?: LineShape; colour?: string; off?: boolean }>
  >;
  // Tense and mood trade places when swapped, and then each has its other default.
  const traded = style.swap && (group === "tenses" || group === "moods");
  return (
    <Panel title={title}>
      {parts.map((part) => {
        const name = group === "forms" || group === "stems" ? part.name : capital(part.id);
        const fallback = traded ? part.swapped : part.value;
        const off = !!marks[part.id]?.off;
        return (
          <Line key={part.id} name={name}>
            {by === "shape" ? (
              <ShapePicker
                label={`${name} line`}
                title={`Line for ${name}`}
                value={shapeOf(marks, part.id, fallback as LineShape)}
                disabled={off}
                onChange={(shape) => onChange(withMark(style, group, part.id, { shape }))}
              />
            ) : (
              <ColorPicker
                label={`${name} colour`}
                title={`Colour for ${name}`}
                value={colourOf(marks, part.id, fallback as string)}
                onChange={(colour) => onChange(withMark(style, group, part.id, { colour }))}
              />
            )}
            <Switch
              label={`Mark ${name}`}
              checked={!off}
              onChange={(on) => onChange(withMark(style, group, part.id, { off: !on }))}
            />
          </Line>
        );
      })}
    </Panel>
  );
}

export function GreekLines({ style, onChange }: { style: GrammarStyle; onChange: Change }) {
  return style.swap ? (
    <Parts
      title="Line shape by mood"
      group="moods"
      parts={MOODS}
      by="shape"
      {...{ style, onChange }}
    />
  ) : (
    <Parts
      title="Line shape by tense"
      group="tenses"
      parts={TENSES}
      by="shape"
      {...{ style, onChange }}
    />
  );
}

export function GreekColours({ style, onChange }: { style: GrammarStyle; onChange: Change }) {
  return style.swap ? (
    <Parts
      title="Colour by tense"
      group="tenses"
      parts={TENSES}
      by="colour"
      {...{ style, onChange }}
    />
  ) : (
    <Parts
      title="Colour by mood"
      group="moods"
      parts={MOODS}
      by="colour"
      {...{ style, onChange }}
    />
  );
}

export function HebrewLines({ style, onChange }: { style: GrammarStyle; onChange: Change }) {
  return (
    <Parts
      title="Line shape by form"
      group="forms"
      parts={FORMS}
      by="shape"
      {...{ style, onChange }}
    />
  );
}

export function HebrewColours({ style, onChange }: { style: GrammarStyle; onChange: Change }) {
  return (
    <Parts
      title="Colour by stem"
      group="stems"
      parts={STEMS}
      by="colour"
      {...{ style, onChange }}
    />
  );
}

const TINTS: Swatch[] = [
  { id: "passive", name: "Peach" },
  { id: "middle", name: "Aqua" },
  ...SWATCHES,
];

const VOICES = [
  ["passiveTint", "passive", "Passive tint"],
  ["middleTint", "middle", "Middle tint"],
] as const;

/** The tints behind passive and middle verbs, and the swap of tense and mood. */
export function VoiceAndSwap({ style, onChange }: { style: GrammarStyle; onChange: Change }) {
  return (
    <>
      <Panel title="Voice (off by default)">
        {VOICES.map(([key, voice, name]) => {
          const tint: Tint = style[key];
          return (
            <Line key={key} name={name}>
              <ColorPicker
                label={`${name} colour`}
                title={`Colour for ${name}`}
                value={tint.colour ?? voice}
                swatches={TINTS}
                use="tint"
                onChange={(colour) => onChange({ ...style, [key]: { ...tint, colour } })}
              />
              <Switch
                label={name}
                checked={tint.on}
                onChange={(on) => onChange({ ...style, [key]: { ...tint, on } })}
              />
            </Line>
          );
        })}
      </Panel>
      <Panel title="Swap">
        <Line name="Colour shows tense, line shows mood">
          <Switch
            label="Colour shows tense, line shows mood"
            checked={style.swap}
            onChange={(swap) => onChange({ ...style, swap })}
          />
        </Line>
      </Panel>
    </>
  );
}

const GENDERS: Gender[] = ["masculine", "feminine", "neuter"];

const OWN: Partial<Record<Gender, Swatch>> = {
  masculine: { id: "masculine", name: "Navy" },
  feminine: { id: "feminine", name: "Crimson" },
};

const WEIGHTS = [
  { value: "bold", label: "Bold" },
  { value: "normal", label: "Normal" },
];

export function Nouns({ style, onChange }: { style: GrammarStyle; onChange: Change }) {
  return (
    <>
      <Panel title="Nouns (off by default)">
        <Line name="Colour nouns by gender">
          <Switch
            label="Colour nouns by gender"
            checked={style.nouns}
            onChange={(nouns) => onChange({ ...style, nouns })}
          />
        </Line>
      </Panel>
      <Panel title="Gender and number">
        {GENDERS.map((gender) => {
          const name = capital(gender);
          const own = OWN[gender];
          return (
            <Line key={gender} name={name}>
              <ColorPicker
                label={`${name} colour`}
                title={`Colour for ${name}`}
                value={style.genders[gender]?.colour ?? DEFAULT_GENDER[gender]}
                swatches={own ? [own, ...SWATCHES] : SWATCHES}
                onChange={(colour) =>
                  onChange({
                    ...style,
                    genders: { ...style.genders, [gender]: { colour, off: false } },
                  })
                }
              />
            </Line>
          );
        })}
        {(["plural", "singular"] as const).map((number) => (
          <Line key={number} name={capital(number)}>
            <Select
              label={`${capital(number)} nouns`}
              value={style[number] ?? DEFAULT_WEIGHT[number]}
              options={WEIGHTS}
              className="min-w-0"
              onChange={(weight) => onChange({ ...style, [number]: weight as Weight })}
            />
          </Line>
        ))}
      </Panel>
    </>
  );
}
