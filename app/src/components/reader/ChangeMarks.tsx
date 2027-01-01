import { Portal } from "@ark-ui/react/portal";
import { useState } from "react";
import { Button } from "@/components/ds/Button";
import { ColorPicker } from "@/components/ds/ColorPicker";
import { Dialog } from "@/components/ds/Dialog";
import { TextField } from "@/components/ds/Field";
import { Select } from "@/components/ds/Select";
import { Switch } from "@/components/ds/Switch";
import {
  colourOf,
  FORMS,
  MOODS,
  type Part,
  SHAPES,
  STEMS,
  shapeOf,
  TENSES,
} from "@/components/reader/grammar";
import {
  DEFAULT_STYLE,
  type Group,
  type NamedSet,
  type PartId,
  READY_MADE,
  sameStyle,
  withMark,
} from "@/components/reader/grammarSets";
import { MarksPreview } from "@/components/reader/MarksPreview";
import { PHONE, useMediaQuery } from "@/hooks/media";
import { useSettings, useUpdateSettings } from "@/hooks/queries";
import type { GrammarStyle, LineShape, Settings } from "@/ipc/types";

/** One part to mark, and whether the shape of the line or its colour shows it. */
interface Row {
  group: Group;
  id: PartId;
  name: string;
  shape?: LineShape;
  colour?: string;
}

function rowsBy(
  group: Group,
  parts: Part<PartId, unknown, unknown>[],
  style: GrammarStyle,
  by: "shape" | "colour",
  fallback: (part: Part<PartId, unknown, unknown>) => unknown,
): Row[] {
  const marks = style[group] as Partial<Record<PartId, { shape?: LineShape; colour?: string }>>;
  return parts.map((part) => ({
    group,
    id: part.id,
    name: part.name,
    ...(by === "shape"
      ? { shape: shapeOf(marks, part.id, fallback(part) as LineShape) }
      : { colour: colourOf(marks, part.id, fallback(part) as string) }),
  }));
}

/** The four lists of the editor, as the style has them now. */
function listsOf(style: GrammarStyle) {
  const { swap } = style;
  const value = (p: Part<PartId, unknown, unknown>) => p.value;
  const swapped = (p: Part<PartId, unknown, unknown>) => p.swapped;
  return [
    {
      title: "Greek tense",
      rows: rowsBy("tenses", TENSES, style, swap ? "colour" : "shape", swap ? swapped : value),
    },
    {
      title: "Greek mood",
      rows: rowsBy("moods", MOODS, style, swap ? "shape" : "colour", swap ? swapped : value),
    },
    { title: "Hebrew form", rows: rowsBy("forms", FORMS, style, "shape", value) },
    { title: "Hebrew stem", rows: rowsBy("stems", STEMS, style, "colour", value) },
  ];
}

function PartRow({
  list,
  row,
  style,
  onChange,
}: {
  list: string;
  row: Row;
  style: GrammarStyle;
  onChange: (next: GrammarStyle) => void;
}) {
  const off = !!(style[row.group] as Partial<Record<PartId, { off?: boolean }>>)[row.id]?.off;
  const label = `${list} ${row.name}`;
  return (
    <div className="flex min-h-11 items-center gap-3 py-[2px]">
      <span className="min-w-0 flex-1">{row.name}</span>
      {row.shape ? (
        <Select
          label={`${label}, line`}
          value={row.shape}
          disabled={off}
          className="w-[200px]"
          options={SHAPES}
          onChange={(shape) =>
            onChange(withMark(style, row.group, row.id, { shape: shape as LineShape }))
          }
        />
      ) : null}
      {row.colour ? (
        <ColorPicker
          label={`${label}, colour`}
          value={row.colour}
          onChange={(colour) => onChange(withMark(style, row.group, row.id, { colour }))}
        />
      ) : null}
      <Switch
        label={`Mark ${label}`}
        checked={!off}
        onChange={(on) => onChange(withMark(style, row.group, row.id, { off: !on }))}
      />
    </div>
  );
}

const OPTIONS = [
  ["swap", "Swap tense and mood", "Greek only: the line shows the mood, its colour the tense"],
  ["voiceTint", "Tint passive and middle verbs", "A colour behind the word"],
  ["nouns", "Colour nouns", "By gender, and plural ones heavier"],
] as const;

/** The ready-made sets and the reader's own: choose one, save the marks, go back. */
function Sets({
  settings,
  onChange,
}: {
  settings: Settings;
  onChange: (patch: Partial<Settings>) => void;
}) {
  const [name, setName] = useState("");
  const own: NamedSet[] = Object.entries(settings.grammarSets).flatMap(([n, style]) =>
    style ? [{ name: n, style }] : [],
  );
  const sets = [...READY_MADE, ...own];
  const chosen = sets.find((s) => sameStyle(s.style, settings.grammarStyle));
  const trimmed = name.trim();
  const taken = READY_MADE.some((s) => s.name.toLowerCase() === trimmed.toLowerCase());
  const removable = own.find((s) => s.name === chosen?.name);
  return (
    <div className="flex flex-col gap-3">
      <div className="flex flex-wrap items-center gap-3">
        <span>Set</span>
        <Select
          label="Set of marks"
          value={chosen?.name ?? ""}
          options={[
            ...(chosen ? [] : [{ value: "", label: "Your changes, not saved", disabled: true }]),
            ...sets.map((s, i) => ({
              value: s.name,
              label: s.name,
              separated: i === READY_MADE.length,
            })),
          ]}
          onChange={(value) => {
            const set = sets.find((s) => s.name === value);
            if (set) onChange({ grammarStyle: set.style });
          }}
        />
        <Button size="sm" onClick={() => onChange({ grammarStyle: DEFAULT_STYLE })}>
          Reset to default
        </Button>
        {removable ? (
          <Button
            size="sm"
            onClick={() => {
              const left = { ...settings.grammarSets };
              delete left[removable.name];
              onChange({ grammarSets: left });
            }}
          >
            Remove this set
          </Button>
        ) : null}
      </div>
      <form
        className="flex flex-wrap items-end gap-3"
        onSubmit={(e) => {
          e.preventDefault();
          if (!trimmed || taken) return;
          onChange({
            grammarSets: { ...settings.grammarSets, [trimmed]: settings.grammarStyle },
          });
          setName("");
        }}
      >
        <TextField
          label="Save these marks as"
          value={name}
          maxLength={40}
          error={taken ? "A ready-made set has this name" : null}
          onChange={(e) => setName(e.target.value)}
        />
        <Button size="sm" type="submit" disabled={!trimmed || taken}>
          Save
        </Button>
      </form>
    </div>
  );
}

function Editor({ onClose }: { onClose: () => void }) {
  const phone = useMediaQuery(PHONE);
  const settings = useSettings().data;
  const { update, error } = useUpdateSettings();
  if (!settings) return null;
  const style = settings.grammarStyle;
  const set = (grammarStyle: GrammarStyle) => update({ grammarStyle });
  return (
    <Dialog title="Grammar marks" wide={!phone} sheet={phone} onClose={onClose}>
      <div className="flex min-h-0 flex-1 flex-col gap-5 max-sm:overflow-y-auto max-sm:p-4">
        <div className="sticky top-[-8px] z-10 border-b border-b-[var(--hairline)] bg-[var(--surface-raised)] py-2 max-sm:top-[-16px]">
          <MarksPreview style={style} />
        </div>
        {error ? (
          <p role="alert" className="m-0 text-[var(--danger)]">
            That change was not saved: {error.message}
          </p>
        ) : null}
        <Sets settings={settings} onChange={update} />
        <div className="grid gap-x-8 gap-y-5 sm:grid-cols-2">
          {listsOf(style).map((list) => (
            <section key={list.title} aria-label={list.title}>
              <h3 className="label m-0 mb-1">{list.title}</h3>
              {list.rows.map((row) => (
                <PartRow key={row.id} list={list.title} row={row} style={style} onChange={set} />
              ))}
            </section>
          ))}
        </div>
        <div>
          {OPTIONS.map(([key, title, meta]) => (
            <div key={key} className="flex min-h-11 items-center gap-3 py-1">
              <span className="min-w-0 flex-1">
                {title}
                <span className="block text-[13px] text-muted">{meta}</span>
              </span>
              <Switch
                label={title}
                checked={style[key]}
                onChange={(on) => set({ ...style, [key]: on })}
              />
            </div>
          ))}
        </div>
      </div>
    </Dialog>
  );
}

/** The button that opens the Grammar marks screen. */
export function ChangeMarks({ className }: { className?: string }) {
  const [open, setOpen] = useState(false);
  return (
    <>
      <Button size="sm" {...(className ? { className } : {})} onClick={() => setOpen(true)}>
        Change marks
      </Button>
      {open ? (
        // Out of the sticky bar, which would keep the dialog under the tab bar.
        <Portal>
          <Editor onClose={() => setOpen(false)} />
        </Portal>
      ) : null}
    </>
  );
}
