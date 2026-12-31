import { type Api, IpcError } from "./api";
import type { Item, Place, VerseMarks } from "./types";

export type FakeUserData = Pick<
  Api,
  | "chapterMarks"
  | "listItems"
  | "getItem"
  | "saveItem"
  | "deleteItem"
  | "exportItems"
  | "importItems"
  | "recentPlaces"
  | "recordPlace"
  | "userDataNotice"
>;

/** Add what `item` carries to the marks of its verses. */
function addMarks(marks: Map<number, VerseMarks>, item: Item): void {
  for (let verse = item.verse; verse <= item.endVerse; verse++) {
    const mark = marks.get(verse) ?? { verse, notes: [] };
    if (item.kind === "note") mark.notes.push(item.id);
    else if (item.kind === "bookmark") mark.bookmark = item.id;
    else if (item.colour) mark.highlight = { id: item.id, colour: item.colour };
    marks.set(verse, mark);
  }
}

/**
 * Notes, bookmarks, highlights and recent places in memory. Every version counts verses the same
 * way here: the mapping between numberings is step-core's and is tested there.
 */
export function createFakeUserData(): FakeUserData {
  const items = new Map<string, Item>();
  let exported: Item[] = [];
  let recent: Place[] = [];
  let next = 0;
  let clock = 0;
  const find = (id: string): Item => {
    const item = items.get(id);
    if (!item) throw new IpcError("item_not_found", "That item is no longer there.");
    return item;
  };
  const covers = (item: Item, book: string, chapter: number, verse: number) =>
    item.book === book && item.chapter === chapter && item.verse <= verse && verse <= item.endVerse;

  return {
    async chapterMarks(_module, book, chapter) {
      const marks = new Map<number, VerseMarks>();
      for (const item of items.values()) {
        if (item.book === book && item.chapter === chapter) addMarks(marks, item);
      }
      return [...marks.values()].sort((a, b) => a.verse - b.verse);
    },
    async listItems({ kind, query }) {
      const words = query.trim().toLowerCase();
      return [...items.values()]
        .filter((i) => !kind || i.kind === kind)
        .filter(
          (i) =>
            i.text.toLowerCase().includes(words) ||
            `${i.book} ${i.chapter}:${i.verse}`.toLowerCase().includes(words),
        )
        .sort((a, b) => b.updated - a.updated);
    },
    async getItem(id) {
      return { ...find(id) };
    },
    async saveItem(item) {
      const stored = items.get(item.id);
      clock += 1;
      let saved: Item;
      if (!item.id) {
        next += 1;
        saved = { ...item, id: `item-${next}`, v11n: "KJV", created: clock, updated: clock };
      } else if (stored) {
        const { text, colour, refs } = item;
        saved = { ...stored, text, refs, updated: clock, ...(colour ? { colour } : {}) };
      } else {
        saved = { ...item };
      }
      if (saved.kind !== "note") {
        for (const other of [...items.values()]) {
          if (
            other.id !== saved.id &&
            other.kind === saved.kind &&
            covers(other, saved.book, saved.chapter, saved.verse)
          )
            items.delete(other.id);
        }
      }
      saved.refs = saved.refs.map((r) => ({ ...r, v11n: r.v11n || saved.v11n }));
      items.set(saved.id, saved);
      return { ...saved };
    },
    async deleteItem(id) {
      const item = find(id);
      items.delete(id);
      return item;
    },
    async exportItems() {
      exported = [...items.values()];
      return exported.length;
    },
    async importItems() {
      const added = exported.filter((i) => !items.has(i.id));
      for (const item of added) items.set(item.id, item);
      return { added: added.length, updated: 0, unchanged: exported.length - added.length };
    },
    async recentPlaces() {
      return [...recent];
    },
    async recordPlace(_module, { book, chapter }) {
      const others = recent.filter((p) => p.book !== book || p.chapter !== chapter);
      recent = [{ book, chapter }, ...others].slice(0, 50);
    },
    async userDataNotice() {
      return null;
    },
  };
}
