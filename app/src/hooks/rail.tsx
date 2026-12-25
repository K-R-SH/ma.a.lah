import { createContext, type ReactNode, useCallback, useContext, useMemo, useState } from "react";
import { readStored, writeStored } from "@/lib/storage";

const KEY = "maalah.sidebar-hidden";

interface Rail {
  /** The sidebar is hidden to give the text more room (wide windows only). */
  hidden: boolean;
  toggle: () => void;
}

const RailContext = createContext<Rail>({ hidden: false, toggle: () => {} });

/** Keeps whether the sidebar is shown, and remembers it for the next start. */
export function RailProvider({ children }: { children: ReactNode }) {
  const [hidden, setHidden] = useState(() => readStored(KEY) === "1");
  const toggle = useCallback(() => {
    setHidden((was) => {
      writeStored(KEY, was ? "0" : "1");
      return !was;
    });
  }, []);
  const value = useMemo(() => ({ hidden, toggle }), [hidden, toggle]);
  return <RailContext.Provider value={value}>{children}</RailContext.Provider>;
}

export const useRail = () => useContext(RailContext);
