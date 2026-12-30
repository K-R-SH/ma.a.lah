import { describe, expect, it } from "vitest";
import { createFakeApi } from "./fake";
import type { Item } from "./types";

const item = (kind: Item["kind"], verse: number, text = ""): Item => ({
  id: "",
  kind,
  module: "BSB",
  v11n: "",
  book: "John",
  chapter: 3,
  verse,
  endVerse: verse,
  text,
  ...(kind === "highlight" ? { colour: "yellow" as const } : {}),
  refs: [],
  created: 0,
  updated: 0,
});

describe("the fake user data", () => {
  it("keeps one highlight a verse and marks the chapter", async () => {
    const api = createFakeApi();
    await api.saveItem(item("highlight", 16));
    const blue = await api.saveItem({ ...item("highlight", 16), colour: "blue" });
    const note = await api.saveItem(item("note", 16, "Loved"));
    const bookmark = await api.saveItem(item("bookmark", 3));
    expect(await api.chapterMarks("BSB", "John", 3)).toEqual([
      { verse: 3, bookmark: bookmark.id, notes: [] },
      { verse: 16, highlight: { id: blue.id, colour: "blue" }, notes: [note.id] },
    ]);
    expect(await api.listItems({ query: "loved" })).toEqual([note]);
    expect(await api.listItems({ kind: "bookmark", query: "" })).toEqual([bookmark]);
  });

  it("restores a deleted item, from Undo or from a backup", async () => {
    const api = createFakeApi();
    const note = await api.saveItem(item("note", 1, "a"));
    const edited = await api.saveItem({ ...note, text: "b" });
    expect(await api.getItem(note.id)).toEqual(edited);
    expect(await api.exportItems()).toBe(1);
    const gone = await api.deleteItem(note.id);
    await expect(api.getItem(note.id)).rejects.toMatchObject({ code: "item_not_found" });
    expect(await api.saveItem(gone)).toEqual(edited);
    await api.deleteItem(note.id);
    expect(await api.importItems()).toEqual({ added: 1, updated: 0, unchanged: 0 });
    expect(await api.userDataNotice()).toBeNull();
  });

  it("lists recent places newest first, without repeats", async () => {
    const api = createFakeApi();
    for (const chapter of [1, 2, 1]) await api.recordPlace("BSB", { book: "Gen", chapter });
    expect(await api.recentPlaces("BSB")).toEqual([
      { book: "Gen", chapter: 1 },
      { book: "Gen", chapter: 2 },
    ]);
  });
});
