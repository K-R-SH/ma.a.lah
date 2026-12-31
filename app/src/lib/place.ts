import type { Place, ReadingView } from "@/ipc/types";

/** How versions side by side are laid out, and whether their differences are marked. */
export interface Look {
  view: ReadingView;
  differences: boolean;
}

export const PLAIN_LOOK: Look = { view: "normal", differences: false };

/** Whether any version after the first can be compared with it. */
export function canCompare(panes: readonly { language: string }[]): boolean {
  const [first, ...others] = panes;
  return !!first && others.some((p) => sameLanguage(first.language, p.language));
}

const VIEWS: readonly ReadingView[] = ["normal", "interleaved", "interlinear"];

/** The layout in `?view=` and `?diff=1`; anything else reads as the normal view without marks. */
export function parseLook(search: URLSearchParams): Look {
  return {
    view: VIEWS.find((v) => v === search.get("view")) ?? "normal",
    differences: search.get("diff") === "1",
  };
}

/** Whether two language codes are the same language (`en` and `en-GB` are). */
export function sameLanguage(a: string, b: string): boolean {
  return a.split("-")[0]?.toLowerCase() === b.split("-")[0]?.toLowerCase();
}

/**
 * The address of a place: `/read/BSB/John/3?v=16` or `?v=16-18`. With `also`, the versions shown
 * beside the first: `?with=KJV,WEB`, and then their layout: `&view=interleaved&diff=1`. The
 * interlinear view also shows one version alone.
 */
export function readPath(
  module: string,
  place: Place,
  also: readonly string[] = [],
  look: Look = PLAIN_LOOK,
): string {
  const base = `/read/${encodeURIComponent(module)}/${encodeURIComponent(place.book)}/${place.chapter}`;
  const query: string[] = [];
  if (also.length > 0) {
    query.push(`with=${also.map(encodeURIComponent).join(",")}`);
    if (look.view === "interleaved") query.push("view=interleaved");
  }
  if (look.view === "interlinear") query.push("view=interlinear");
  if (also.length > 0 && look.differences) query.push("diff=1");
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

/** The versions in `?with=`, without repeats and at most five. */
export function parseWithParam(value: string | null, base: string): string[] {
  const out: string[] = [];
  for (const id of (value ?? "").split(",")) {
    if (id && id !== base && !out.includes(id) && out.length < 5) out.push(id);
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
