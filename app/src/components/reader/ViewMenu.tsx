import { Menu } from "@ark-ui/react/menu";
import { useEffect, useRef } from "react";
import { Icon } from "@/components/ds/Icon";
import { toaster } from "@/components/ds/Toaster";
import type { InterlinearLine, ReadingView } from "@/ipc/types";
import type { Look } from "@/lib/place";

export interface ViewChoice {
  value: Look;
  /** Why the interleaved view cannot be chosen, or `null` when it can. */
  noInterleaved: string | null;
  /** Why the interlinear view cannot be chosen, or `null` when it can. */
  noInterlinear: string | null;
  /** The lines under a word, offered in the interlinear view. */
  lines?:
    | {
        value: readonly InterlinearLine[];
        /** Why a line cannot be shown in this chapter. */
        why: (line: InterlinearLine) => string | null;
        onChange: (lines: InterlinearLine[]) => void;
      }
    | undefined;
  /** Why differences cannot be shown, or `null` when they can. */
  noDifferences: string | null;
  onChange: (look: Look) => void;
  /** Shown under Show differences while it is on and Study marks are. */
  studyLines?: { hidden: boolean; onChange: (hidden: boolean) => void } | undefined;
}

const NAMES: Record<ReadingView, string> = {
  normal: "Normal",
  interleaved: "Interleaved",
  interlinear: "Interlinear",
};

const VIEWS = ["normal", "interleaved", "interlinear"] as const;

const LINE_NAMES: Record<InterlinearLine, string> = {
  original: "Dictionary form",
  transliteration: "Transliteration",
  grammar: "Grammar code",
};

/** An item's name and, when it is dimmed, why. */
function Words({ name, why }: { name: string; why: string | null }) {
  return (
    <span className="flex flex-col py-1">
      <Menu.ItemText>{name}</Menu.ItemText>
      {why ? <span className="text-muted text-[12.5px] leading-4">{why}</span> : null}
    </span>
  );
}

/** A dimmed item is not `disabled`: a press has to reach it, to be told why. */
const dimmed = (why: string | null) => (why ? { "aria-disabled": true, "data-dimmed": true } : {});

const tell = (why: string) => toaster.create({ id: "no-view", type: "info", title: why });

const TICK = "ml-auto inline-flex w-4 justify-center";

/**
 * The view just chosen. Another screen draws some views, with a button of its own, which takes
 * the focus the old one had.
 */
let chosen: ReadingView | null = null;

/** How versions are laid out: side by side or line by line, and their differences. */
export function ViewMenu({
  value,
  noInterleaved,
  noInterlinear,
  noDifferences,
  onChange,
  studyLines,
  lines,
}: ViewChoice) {
  const trigger = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    if (chosen !== value.view) return;
    chosen = null;
    trigger.current?.focus();
  }, [value.view]);
  const whyNot: Record<ReadingView, string | null> = {
    normal: null,
    interleaved: noInterleaved,
    interlinear: noInterlinear,
  };
  return (
    <Menu.Root positioning={{ placement: "bottom-end" }}>
      <Menu.Trigger ref={trigger} className="ml-btn" aria-label={`View: ${NAMES[value.view]}`}>
        <span>
          View<span className="@max-[900px]:sr-only">: {NAMES[value.view]}</span>
        </span>
        <Icon name="down" size={16} />
      </Menu.Trigger>
      <Menu.Positioner>
        <Menu.Content className="ml-menu z-20 outline-hidden">
          <Menu.RadioItemGroup
            value={value.view}
            onValueChange={({ value: next }) => {
              const view = VIEWS.find((v) => v === next) ?? "normal";
              const why = whyNot[view];
              if (why) tell(why);
              else {
                if (view !== value.view) chosen = view;
                onChange({ ...value, view });
              }
            }}
          >
            {VIEWS.map((view) => {
              const why = whyNot[view];
              return (
                <Menu.RadioItem key={view} value={view} className="ml-menu__item" {...dimmed(why)}>
                  <Words name={NAMES[view]} why={why} />
                  <span className={TICK}>
                    <Menu.ItemIndicator>
                      <Icon name="check" size={16} />
                    </Menu.ItemIndicator>
                  </span>
                </Menu.RadioItem>
              );
            })}
          </Menu.RadioItemGroup>
          <Menu.Separator className="ml-menu__sep" />
          {lines && value.view === "interlinear" ? (
            (["original", "transliteration", "grammar"] as const).map((line) => {
              const why = lines.why(line);
              return (
                <Menu.CheckboxItem
                  key={line}
                  value={line}
                  className="ml-menu__item"
                  checked={lines.value.includes(line) && !why}
                  onCheckedChange={(checked) => {
                    if (why) tell(why);
                    else
                      lines.onChange(
                        checked ? [...lines.value, line] : lines.value.filter((l) => l !== line),
                      );
                  }}
                  {...dimmed(why)}
                >
                  <Words name={LINE_NAMES[line]} why={why} />
                  <span className={TICK}>
                    <Menu.ItemIndicator>
                      <Icon name="check" size={16} />
                    </Menu.ItemIndicator>
                  </span>
                </Menu.CheckboxItem>
              );
            })
          ) : (
            <>
              <Menu.CheckboxItem
                value="differences"
                className="ml-menu__item"
                checked={value.differences && !noDifferences}
                onCheckedChange={(checked) => {
                  if (noDifferences) tell(noDifferences);
                  else onChange({ ...value, differences: checked });
                }}
                {...dimmed(noDifferences)}
              >
                <Words name="Show differences" why={noDifferences} />
                <span className={TICK}>
                  <Menu.ItemIndicator>
                    <Icon name="check" size={16} />
                  </Menu.ItemIndicator>
                </span>
              </Menu.CheckboxItem>
              {studyLines && value.differences && !noDifferences ? (
                <Menu.CheckboxItem
                  value="hide-study-lines"
                  className="ml-menu__item"
                  checked={studyLines.hidden}
                  onCheckedChange={studyLines.onChange}
                >
                  <Words name="Hide Study lines" why={null} />
                  <span className={TICK}>
                    <Menu.ItemIndicator>
                      <Icon name="check" size={16} />
                    </Menu.ItemIndicator>
                  </span>
                </Menu.CheckboxItem>
              ) : null}
            </>
          )}
        </Menu.Content>
      </Menu.Positioner>
    </Menu.Root>
  );
}
