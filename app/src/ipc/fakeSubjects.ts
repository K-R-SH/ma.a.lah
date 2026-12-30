/** A few invented subjects for the browser preview and the tests, in the shape of Nave's. */
import type { Place, SubjectHeading, SubjectTopic } from "./types";

const at = (book: string, chapter: number, verse: number): Place => ({ book, chapter, verse });
const psalm = (from: number, many: number) =>
  Array.from({ length: many }, (_, i) => at("Ps", 119, from + i));

interface FakeEntry {
  title: string;
  places: Place[];
  see?: string[];
}

const TOPICS: { name: string; entries: FakeEntry[] }[] = [
  {
    name: "BIRTH",
    entries: [
      { title: "New birth", places: [at("John", 3, 3), at("John", 3, 7)] },
      { title: "Born of God", places: [at("John", 1, 13)] },
      { title: "", places: [], see: ["LIGHT:- Walking in"] },
    ],
  },
  {
    name: "LIGHT",
    entries: [
      { title: "Created", places: [at("Gen", 1, 1)] },
      { title: "Walking in", places: psalm(1, 30) },
      { title: "A figure of the word", places: psalm(31, 1) },
      { title: "Of the world", places: psalm(32, 1) },
      { title: "Given to servants", places: [at("Rom", 1, 1)] },
    ],
  },
  // Enough topics with one word to need more than one page.
  ...Array.from({ length: 30 }, (_, i) => ({
    name: `LAMP ${i + 1}`,
    entries: [{ title: "Burning", places: psalm(i + 1, 1) }],
  })),
];

/** The headings of the KJV; the fake's other Bibles have none. */
export const FAKE_HEADINGS: Record<string, SubjectHeading[]> = {
  KJV: [
    { place: at("Gen", 1, 1), text: "The Creation of Light" },
    { place: at("John", 3, 1), text: "The New Birth" },
  ],
};

/** Every entry with its number, which is how its verses are asked for. */
export const FAKE_ENTRIES = TOPICS.flatMap((t) =>
  t.entries.map((e) => ({ ...e, topic: t.name })),
).map((entry, id) => ({ ...entry, id }));

/** True when each typed word starts a word of the text. */
export function holds(text: string, typed: string): boolean {
  const words = text.toLowerCase().match(/[\p{L}\p{N}]+/gu) ?? [];
  const sought = typed.toLowerCase().match(/[\p{L}\p{N}]+/gu) ?? [];
  return sought.length > 0 && sought.every((s) => words.some((w) => w.startsWith(s)));
}

/** The topics that hold the words, with the verses of the scope counted. */
export function fakeTopics(typed: string, inScope: (p: Place) => boolean): SubjectTopic[] {
  const found = FAKE_ENTRIES.filter((e) => holds(`${e.topic} ${e.title}`, typed)).flatMap((e) => {
    const verses = e.places.filter(inScope).length;
    // One without a verse here is listed only for where it points.
    if (verses === 0 && e.places.length > 0) return [];
    return [{ topic: e.topic, entry: { id: e.id, title: e.title, verses, see: e.see ?? [] } }];
  });
  return [...new Set(found.map((f) => f.topic))].map((name) => ({
    name,
    entries: found.filter((f) => f.topic === name).map((f) => f.entry),
  }));
}
