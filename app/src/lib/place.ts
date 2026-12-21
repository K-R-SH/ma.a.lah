import type { Place } from "@/ipc/types";

/** The address of a place: `/read/BSB/John/3?v=16` or `?v=16-18`. */
export function readPath(module: string, place: Place): string {
  const base = `/read/${encodeURIComponent(module)}/${encodeURIComponent(place.book)}/${place.chapter}`;
  if (!place.verse) return base;
  const v =
    place.verseEnd && place.verseEnd > place.verse
      ? `${place.verse}-${place.verseEnd}`
      : `${place.verse}`;
  return `${base}?v=${v}`;
}

/** The verse range in `?v=`, or `null` when there is none or it makes no sense. */
export function parseVerseParam(v: string | null): { from: number; to: number } | null {
  const m = /^(\d+)(?:-(\d+))?$/.exec(v ?? "");
  if (!m?.[1]) return null;
  const from = Number(m[1]);
  const to = m[2] ? Number(m[2]) : from;
  return from >= 1 && to >= from ? { from, to } : null;
}
