import { type QueryClient, useQueryClient } from "@tanstack/react-query";
import { useEffect, useRef, useState } from "react";
import { useSearchParams } from "react-router-dom";

interface Last {
  /** The address's query, without `?`. */
  search: string;
  /** How far the results were scrolled. */
  top: number;
}

/** Kept with the app's query cache: it lasts as long as the window does. */
const kept = new WeakMap<QueryClient, Last>();

/**
 * How far each list of related verses was scrolled, by its address: one list leads to another, and
 * Back returns through them. They must not replace the last search.
 */
const keptRelated = new WeakMap<QueryClient, Map<string, number>>();

/** How far the results at `search` were scrolled, if that is still known. */
function topOf(client: QueryClient, search: string, related: boolean): number | undefined {
  if (related) return keptRelated.get(client)?.get(search);
  const last = kept.get(client);
  return last?.search === search ? last.top : undefined;
}

function keep(client: QueryClient, search: string, related: boolean, top: number) {
  if (!related) kept.set(client, { search, top });
  else keptRelated.set(client, (keptRelated.get(client) ?? new Map()).set(search, top));
}

const box = () => document.getElementById("main");

/** For Clear, the one thing that forgets the last search. */
export function useForget(): () => void {
  const client = useQueryClient();
  return () => kept.delete(client);
}

/**
 * Coming back to Search without words shows the last search again. True while that is being done,
 * so that the empty screen does not flash first.
 */
export function useBringBack(): boolean {
  const client = useQueryClient();
  const [params, setParams] = useSearchParams();
  const [back, setBack] = useState(() => {
    const last = kept.get(client);
    if (params.get("q") || !last) return null;
    // A Bible named by the address wins over the one searched last.
    const next = new URLSearchParams(last.search);
    const bible = params.get("in");
    if (bible && bible !== next.get("in")) {
      next.set("in", bible);
      next.delete("page");
    }
    return next.toString();
  });
  useEffect(() => {
    if (back === null) return;
    setParams(back, { replace: true });
    setBack(null);
  }, [back, setParams]);
  return back !== null;
}

/**
 * Remember the search on the screen and how far it is scrolled, and scroll there again once its
 * results (`ready`) are back. With `related`, the list of verses related to one.
 */
export function useRemember(ready: boolean, related = false) {
  const client = useQueryClient();
  const [params] = useSearchParams();
  const search = params.get(related ? "related" : "q") ? params.toString() : "";
  // Where to scroll to, read before this visit writes over it.
  const [before] = useState((): Last | undefined => {
    if (!related) return kept.get(client);
    const top = topOf(client, search, related);
    return top === undefined ? undefined : { search, top };
  });
  const restored = useRef(false);
  // Set once this visit has remembered an address.
  const seen = useRef(false);
  useEffect(() => {
    // An address without words is not a cleared search: choosing Search while on it gives one.
    if (!search) return;
    const main = box();
    // An address that changes under the reader, as when a subheading is opened, leaves the page
    // where it is. On arriving, what the box shows is not yet this search.
    const here = seen.current ? (main?.scrollTop ?? 0) : 0;
    seen.current = true;
    keep(client, search, related, topOf(client, search, related) ?? here);
    if (!main) return;
    const onScroll = () => keep(client, search, related, main.scrollTop);
    main.addEventListener("scroll", onScroll, { passive: true });
    return () => main.removeEventListener("scroll", onScroll);
  }, [client, search, related]);
  useEffect(() => {
    if (!ready || !before || restored.current) return;
    restored.current = true;
    const main = box();
    if (main && before.search === search) main.scrollTop = before.top;
  }, [ready, search, before]);
}
