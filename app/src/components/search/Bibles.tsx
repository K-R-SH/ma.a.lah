import { Select as ArkSelect, createListCollection } from "@ark-ui/react/select";
import { useState } from "react";
import { Card } from "@/components/ds/Card";
import { Dialog } from "@/components/ds/Dialog";
import { Icon } from "@/components/ds/Icon";
import type { IndexStatus, ModuleSummary } from "@/ipc/types";
import { cn } from "@/lib/utils";

/** What is said of a Bible beside its name. */
export function indexNote(status: IndexStatus | undefined): string | null {
  if (status?.state === "building") return "Building index";
  if (status?.hasStrongsData === false) return "No Strong's data";
  return null;
}

interface Choice {
  bibles: ModuleSummary[];
  /** The Bibles searched, never none. */
  chosen: string[];
  statuses: Map<string, IndexStatus | undefined>;
  onChoose: (ids: string[]) => void;
}

/** The choice with `id` ticked or unticked; the last one stays. */
function ticked(chosen: string[], id: string): string[] {
  if (!chosen.includes(id)) return [...chosen, id];
  return chosen.length > 1 ? chosen.filter((other) => other !== id) : chosen;
}

/** What the toolbar says is searched: `In: KJV, WEB`, with what is wrong with a single Bible. */
function summary(chosen: string[], statuses: Choice["statuses"]): string {
  const [first = "", ...more] = chosen;
  if (more.length > 0) return `In: ${chosen.join(", ")}`;
  const note = indexNote(statuses.get(first));
  return `In: ${first}${note ? ` · ${note.toLowerCase()}` : ""}`;
}

/** The toolbar's menu of Bibles, where each is ticked or not. */
export function BibleMenu({ bibles, chosen, statuses, onChoose }: Choice) {
  const items = bibles.map((b) => {
    const note = indexNote(statuses.get(b.id));
    return { value: b.id, label: note ? `${b.description} · ${note}` : b.description };
  });
  return (
    <ArkSelect.Root
      className="min-w-[170px] max-w-[320px]"
      collection={createListCollection({ items })}
      multiple
      closeOnSelect={false}
      value={chosen}
      onValueChange={(d) => {
        if (d.value.length > 0) onChoose(d.value);
      }}
      positioning={{ sameWidth: false }}
      lazyMount
      unmountOnExit
    >
      <ArkSelect.Label className="sr-only">Bibles to search</ArkSelect.Label>
      <ArkSelect.Control>
        <ArkSelect.Trigger className="ml-select__trigger">
          <span className="truncate">{summary(chosen, statuses)}</span>
          <Icon name="down" size={18} />
        </ArkSelect.Trigger>
      </ArkSelect.Control>
      <ArkSelect.Positioner>
        <ArkSelect.Content className="ml-menu ml-menu--list">
          {items.map((item) => (
            <ArkSelect.Item key={item.value} item={item} className="ml-menu__item">
              <ArkSelect.ItemText>{item.label}</ArkSelect.ItemText>
              <ArkSelect.ItemIndicator className="ml-menu__check">
                <Icon name="check" size={16} />
              </ArkSelect.ItemIndicator>
            </ArkSelect.Item>
          ))}
        </ArkSelect.Content>
      </ArkSelect.Positioner>
    </ArkSelect.Root>
  );
}

/** Every Bible that can be searched, each with a tick box. */
function BibleList({ bibles, chosen, statuses, onChoose }: Choice) {
  return (
    <ul className="m-0 flex list-none flex-col gap-1.5 p-0">
      {bibles.map((b) => {
        const note = indexNote(statuses.get(b.id));
        const on = chosen.includes(b.id);
        return (
          <li key={b.id}>
            <label
              className={cn(
                "flex min-h-11 w-full cursor-pointer items-center justify-between gap-2 rounded-[var(--radius-md)] border border-[var(--hairline)] px-3 text-left text-[13.5px] font-semibold text-ink has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-[var(--brand)]",
                on ? "bg-[var(--surface-sunken)]" : "bg-[var(--surface-raised)]",
              )}
            >
              {/* The whole row is the box; the tick is what is seen of it. */}
              <input
                type="checkbox"
                className="sr-only"
                checked={on}
                onChange={() => onChoose(ticked(chosen, b.id))}
              />
              <span>
                {b.description}
                {note ? <span className="muted block font-normal">{note}</span> : null}
              </span>
              {on ? <Icon name="check" size={16} /> : null}
            </label>
          </li>
        );
      })}
    </ul>
  );
}

/** A phone's way to choose: a button that opens the list in a sheet. */
export function BiblePicker(choice: Choice) {
  const [open, setOpen] = useState(false);
  const { chosen, statuses } = choice;
  return (
    <>
      <button
        type="button"
        // As wide as what it says, so that the scope and the order share its row.
        style={{ width: "auto" }}
        className="ml-select__trigger ml-select__trigger--chip"
        aria-haspopup="dialog"
        onClick={() => setOpen(true)}
      >
        <span className="truncate">
          {chosen.length > 1 ? `In: ${chosen.length} Bibles` : summary(chosen, statuses)}
        </span>
        <Icon name="down" size={18} />
      </button>
      {open ? (
        <Dialog title="Bibles to search" onClose={() => setOpen(false)} bottom>
          <BibleList {...choice} />
          <p className="muted" style={{ fontSize: 13, marginTop: 10 }}>
            At least one stays ticked.
          </p>
        </Dialog>
      ) : null}
    </>
  );
}

/** The side column's list. */
export function SearchIn(choice: Choice) {
  return (
    <Card aria-label="Search in">
      <h2 className="label" style={{ marginBottom: 10 }}>
        Search in
      </h2>
      <BibleList {...choice} />
      <p className="muted" style={{ fontSize: 13, marginTop: 10 }}>
        Starts with the versions open in Parallel. Missing indexes are built in the background.
      </p>
    </Card>
  );
}
