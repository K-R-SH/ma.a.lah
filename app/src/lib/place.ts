import type { Place } from "@/ipc/types";

/**
 * The address of a place: `/read/BSB/John/3?v=16` or `?v=16-18`. With `also`, the versions shown
 * beside the first: `?with=KJV,WEB`.
 */
export function readPath(module: string, place: Place, also: readonly string[] = []): string {
  const base = `/read/${encodeURIComponent(module)}/${encodeURIComponent(place.book)}/${place.chapter}`;
  const query: string[] = [];
  if (also.length > 0) query.push(`with=${also.map(encodeURIComponent).join(",")}`);
  if (place.verse) {
    query.push(
      `v=${
        place.verseEnd && place.verseEnd > place.verse
          ? `${place.verse}-${place.verseEnd}`
          : place.verse
      }`,
    );
  }
  return query.length > 0 ? `${base}?${query.join("&")}` : base;
}

/** The place an address names: the chapter, with the verses of `?v=` when there are any. */
export function placeOf(
  book: string,
  chapter: number,
  range: { from: number; to: number } | null,
): Place {
  return { book, chapter, ...(range ? { verse: range.from, verseEnd: range.to } : {}) };
}

/** Verse numbers are optional in a place. */
const agree = (a?: number, b?: number) => !a || !b || a === b;

export function samePlace(a: Place | null | undefined, b: Place | null | undefined): boolean {
  if (!a || !b || a.book !== b.book || a.chapter !== b.chapter) return false;
  return agree(a.verse, b.verse) && agree(a.verseEnd, b.verseEnd);
}

/** The versions in `?with=`, without repeats and at most three. */
export function parseWithParam(value: string | null, base: string): string[] {
  const out: string[] = [];
  for (const id of (value ?? "").split(",")) {
    if (id && id !== base && !out.includes(id) && out.length < 3) out.push(id);
  }
  return out;
}

/** The verse range in `?v=`, or `null` when there is none or it makes no sense. */
export function parseVerseParam(v: string | null): { from: number; to: number } | null {
  const m = /^(\d+)(?:-(\d+))?$/.exec(v ?? "");
  if (!m?.[1]) return null;
  const from = Number(m[1]);
  const to = m[2] ? Number(m[2]) : from;
  return from >= 1 && to >= from ? { from, to } : null;
}
