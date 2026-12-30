import { createContext, type ReactNode, useContext, useMemo, useState } from "react";
import type { Item } from "@/ipc/types";

/** The id a note has while it has never been saved. */
export const NEW = "new";

/** An item as it is being edited on the Notes screen. */
export interface Draft {
  /** The item's id, or `NEW`. */
  id: string;
  /** As it is stored, or as it would start. */
  base: Item;
  item: Item;
}

/** Whether leaving the draft would lose something. */
export function isChanged(draft: Draft | null): boolean {
  if (!draft) return false;
  const { base, item } = draft;
  return (
    item.text !== base.text ||
    item.colour !== base.colour ||
    JSON.stringify(item.refs) !== JSON.stringify(base.refs)
  );
}

const Drafts = createContext<{ draft: Draft | null; setDraft: (draft: Draft | null) => void }>({
  draft: null,
  setDraft: () => {},
});

export const useDraft = () => useContext(Drafts);

/**
 * Holds what is being edited above the screens, so that going elsewhere (the navigation, Back)
 * does not lose it: the Notes screen shows it again.
 */
export function DraftProvider({ children }: { children: ReactNode }) {
  const [draft, setDraft] = useState<Draft | null>(null);
  const value = useMemo(() => ({ draft, setDraft }), [draft]);
  return <Drafts.Provider value={value}>{children}</Drafts.Provider>;
}
