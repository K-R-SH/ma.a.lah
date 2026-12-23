import type { Scope, SearchMode } from "@/ipc/types";

/** What the address of the Search screen says: `#/search?q=born+again&mode=phrase&in=KJV`. */
export interface SearchAddress {
  q?: string;
  mode?: SearchMode;
  in?: string;
  /** `ot`, `nt`, or a typed range such as `Mt 5-7`; left out for the whole Bible. */
  scope?: string;
}

export function searchPath(address: SearchAddress): string {
  const params = new URLSearchParams();
  for (const [key, value] of Object.entries(address)) if (value) params.set(key, value);
  const query = params.toString();
  return query ? `/search?${query}` : "/search";
}

export function parseMode(value: string | null): SearchMode {
  return value === "phrase" || value === "strongs" ? value : "words";
}

export function parseScope(value: string | null): Scope {
  if (!value) return { kind: "all" };
  if (value === "ot") return { kind: "old_testament" };
  if (value === "nt") return { kind: "new_testament" };
  return { kind: "range", text: value };
}

/** The Strong's numbers in what was typed, as `G509`. Anything else is left out. */
export function typedNumbers(text: string): string[] {
  return text.split(/\s+/).flatMap((item) => {
    const m = /^(?:strong:)?([gh])0*([1-9]\d*)([a-z]?)$/i.exec(item);
    return m ? [`${m[1]?.toUpperCase()}${m[2]}${m[3]?.toLowerCase()}`] : [];
  });
}
