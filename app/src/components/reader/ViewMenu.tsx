import { Menu } from "@ark-ui/react/menu";
import { Icon } from "@/components/ds/Icon";
import { toaster } from "@/components/ds/Toaster";
import type { ReadingView } from "@/ipc/types";
import type { Look } from "@/lib/place";

export interface ViewChoice {
  value: Look;
  /** Why the interleaved view cannot be chosen, or `null` when it can. */
  noInterleaved: string | null;
  /** Why differences cannot be shown, or `null` when they can. */
  noDifferences: string | null;
  onChange: (look: Look) => void;
  /** Shown under Show differences while it is on and Study marks are. */
  studyLines?: { hidden: boolean; onChange: (hidden: boolean) => void } | undefined;
}

const NAMES: Record<ReadingView, string> = { normal: "Normal", interleaved: "Interleaved" };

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

/** How versions are laid out: side by side or line by line, and their differences. */
export function ViewMenu({
  value,
  noInterleaved,
  noDifferences,
  onChange,
  studyLines,
}: ViewChoice) {
  return (
    <Menu.Root positioning={{ placement: "bottom-end" }}>
      <Menu.Trigger className="ml-btn" aria-label={`View: ${NAMES[value.view]}`}>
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
              const view = next === "interleaved" ? "interleaved" : "normal";
              if (view === "interleaved" && noInterleaved) tell(noInterleaved);
              else onChange({ ...value, view });
            }}
          >
            {(["normal", "interleaved"] as const).map((view) => {
              const why = view === "interleaved" ? noInterleaved : null;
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
        </Menu.Content>
      </Menu.Positioner>
    </Menu.Root>
  );
}
