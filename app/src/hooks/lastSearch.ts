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

/** The same for the list of related verses, which must not replace the last search. */
const keptRelated = new WeakMap<QueryClient, Last>();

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
  const store = related ? keptRelated : kept;
  // Where to scroll to, read before this visit writes over it.
  const wanted = useRef(store.get(client));
  // Set once this visit has remembered an address.
  const seen = useRef(false);
  useEffect(() => {
    // An address without words is not a cleared search: choosing Search while on it gives one.
    if (!search) return;
    const before = store.get(client);
    const main = box();
    // An address that changes under the reader, as when a subheading is opened, leaves the page
    // where it is. On arriving, what the box shows is not yet this search.
    const here = seen.current ? (main?.scrollTop ?? 0) : 0;
    seen.current = true;
    store.set(client, { search, top: before?.search === search ? before.top : here });
    if (!main) return;
    const onScroll = () => store.set(client, { search, top: main.scrollTop });
    main.addEventListener("scroll", onScroll, { passive: true });
    return () => main.removeEventListener("scroll", onScroll);
  }, [client, search, store]);
  useEffect(() => {
    const last = wanted.current;
    if (!ready || !last) return;
    wanted.current = undefined;
    const main = box();
    if (main && last.search === search) main.scrollTop = last.top;
  }, [ready, search]);
}
