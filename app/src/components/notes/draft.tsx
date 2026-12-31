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
export function isChanged(draft: Draft | null | undefined): boolean {
  if (!draft) return false;
  const { base, item } = draft;
  return (
    item.text !== base.text ||
    item.colour !== base.colour ||
    JSON.stringify(item.refs) !== JSON.stringify(base.refs)
  );
}

interface Drafts {
  /** What is being edited, by item id: moving through history must not lose one for another. */
  drafts: ReadonlyMap<string, Draft>;
  /** The id edited last, also when the edit was taken back: it is what opens again. */
  latest: string | null;
  setDraft: (draft: Draft) => void;
  dropDraft: (id: string) => void;
}

const Context = createContext<Drafts>({
  drafts: new Map(),
  latest: null,
  setDraft: () => {},
  dropDraft: () => {},
});

export const useDrafts = () => useContext(Context);

/**
 * Holds what is being edited above the screens, so that going elsewhere (the navigation, Back)
 * does not lose it: the Notes screen shows it again.
 */
export function DraftProvider({ children }: { children: ReactNode }) {
  const [state, setState] = useState<Pick<Drafts, "drafts" | "latest">>({
    drafts: new Map(),
    latest: null,
  });
  const actions = useMemo(() => {
    const edit = (id: string, draft: Draft | null) =>
      setState(({ drafts }) => {
        const next = new Map(drafts);
        if (draft) next.set(id, draft);
        else next.delete(id);
        return { drafts: next, latest: id };
      });
    // Saved, deleted or discarded: there is nothing to come back to.
    const forget = (id: string) =>
      setState(({ drafts, latest }) => {
        const next = new Map(drafts);
        next.delete(id);
        return { drafts: next, latest: latest === id ? null : latest };
      });
    return {
      // An edit taken back is no edit: the stored item shows again, with any later change to it.
      // A new note stays, as it is stored nowhere else.
      setDraft: (draft: Draft) =>
        edit(draft.id, draft.id === NEW || isChanged(draft) ? draft : null),
      dropDraft: forget,
    };
  }, []);
  const value = useMemo(() => ({ ...state, ...actions }), [state, actions]);
  return <Context.Provider value={value}>{children}</Context.Provider>;
}
