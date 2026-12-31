import { Menu } from "@ark-ui/react/menu";
import { ToggleGroup } from "@ark-ui/react/toggle-group";
import { useState } from "react";
import { Button, IconButton } from "@/components/ds/Button";
import { Chip } from "@/components/ds/Chip";
import { EmptyState } from "@/components/ds/EmptyState";
import { Icon } from "@/components/ds/Icon";
import { NEW } from "@/components/notes/draft";
import { placeOf, titleOf, useQuote } from "@/components/notes/reference";
import type { Item, ItemKind } from "@/ipc/types";
import { cn } from "@/lib/utils";

export const KIND_LABELS: Record<ItemKind, string> = {
  note: "Note",
  bookmark: "Bookmark",
  highlight: "Highlight",
};

export type Filter = "all" | ItemKind;

const FILTERS: { value: Filter; label: string }[] = [
  { value: "all", label: "All" },
  { value: "note", label: "Notes" },
  { value: "bookmark", label: "Bookmarks" },
  { value: "highlight", label: "Highlights" },
];

/** How many rows are drawn at first: a row without text of its own reads its verse. */
const PAGE = 100;

interface Props {
  /** `undefined` while they are being read. */
  items: Item[] | undefined;
  selected: string | null;
  filter: Filter;
  query: string;
  onFilter: (filter: Filter) => void;
  onQuery: (query: string) => void;
  onPick: (id: string) => void;
  onNew: () => void;
  onExport: () => void;
  onImport: () => void;
  onRead: () => void;
}

export function NoteList(props: Props) {
  const { items, filter, query, onFilter, onQuery } = props;
  const [shown, setShown] = useState(PAGE);
  const filtered = filter !== "all" || query.trim() !== "";
  const nothingKept = items?.length === 0 && !filtered;
  return (
    <section className="notes__list" aria-label="Your notes and bookmarks">
      <div className="flex items-center gap-2">
        <h1 className="page__title" style={{ margin: "0 auto 0 0" }}>
          Notes &amp; bookmarks
        </h1>
        <Menu.Root positioning={{ placement: "bottom-end" }}>
          <Menu.Trigger asChild>
            <IconButton icon="more" label="Export and import" />
          </Menu.Trigger>
          <Menu.Positioner>
            <Menu.Content className="ml-menu ml-menu--list">
              <Menu.Item value="export" className="ml-menu__item" onSelect={props.onExport}>
                <Icon name="download" size={18} />
                Export notes…
              </Menu.Item>
              <Menu.Item value="import" className="ml-menu__item" onSelect={props.onImport}>
                <Icon name="upload" size={18} />
                Import notes…
              </Menu.Item>
            </Menu.Content>
          </Menu.Positioner>
        </Menu.Root>
        <IconButton icon="plus" label="New note" variant="primary" onClick={props.onNew} />
      </div>
      {nothingKept ? (
        <div className="m-auto flex flex-col items-center gap-2">
          <EmptyState
            icon="notes"
            title="Nothing kept yet"
            actions={
              <Button variant="primary" onClick={props.onRead}>
                Open the Reader
              </Button>
            }
          >
            Choose a verse number in the Reader to add a bookmark, highlight or note.
          </EmptyState>
          <Button variant="ghost" onClick={props.onImport}>
            Import notes…
          </Button>
        </div>
      ) : (
        <>
          <div className="ml-field">
            <Icon name="search" size={20} />
            <input
              type="search"
              aria-label="Search your notes"
              placeholder="Search your notes"
              value={query}
              autoComplete="off"
              onChange={(e) => onQuery(e.target.value)}
            />
          </div>
          <ToggleGroup.Root
            className="flex flex-wrap gap-1.5"
            aria-label="Kind"
            value={[filter]}
            // One kind is always chosen: pressing the chosen one again keeps it.
            onValueChange={(e) => onFilter((e.value[0] as Filter | undefined) ?? filter)}
          >
            {FILTERS.map((f) => (
              <ToggleGroup.Item key={f.value} value={f.value} className="ml-chip ml-chip--action">
                {f.label}
              </ToggleGroup.Item>
            ))}
          </ToggleGroup.Root>
          {!items ? (
            <p className="text-muted" role="status">
              Loading…
            </p>
          ) : items.length === 0 ? (
            <p className="text-muted" role="status">
              Nothing matches.
            </p>
          ) : (
            <ul className="ml-card ml-card--flush">
              {items.slice(0, shown).map((item) => (
                <li key={item.id}>
                  <Row item={item} selected={item.id === props.selected} onPick={props.onPick} />
                </li>
              ))}
            </ul>
          )}
          {items && items.length > shown ? (
            <Button onClick={() => setShown(shown + PAGE)}>Show more</Button>
          ) : null}
        </>
      )}
    </section>
  );
}

function Row({
  item,
  selected,
  onPick,
}: {
  item: Item;
  selected: boolean;
  onPick: (id: string) => void;
}) {
  return (
    <button
      type="button"
      className={cn("ml-row ml-row--link w-full text-left")}
      data-selected={selected}
      aria-current={selected ? "true" : undefined}
      onClick={() => onPick(item.id)}
    >
      <span className="ml-row__body">
        <span className="flex items-center gap-2">
          <span className="ml-row__title">{titleOf(placeOf(item))}</span>
          <Chip {...(selected ? {} : { tone: "muted" as const })}>{KIND_LABELS[item.kind]}</Chip>
          {item.id === NEW ? <Chip tone="warn">Not saved</Chip> : null}
        </span>
        <span className="ml-row__meta notes__snippet">
          {item.text ? item.text : <Snippet item={item} />}
        </span>
      </span>
    </button>
  );
}

/** The verse's own words, for an item with no text of its own. */
function Snippet({ item }: { item: Item }) {
  return useQuote(item).quote;
}
