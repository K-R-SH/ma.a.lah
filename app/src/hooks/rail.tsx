import { createContext, type ReactNode, useCallback, useContext, useMemo, useState } from "react";

const KEY = "maalah.sidebar-hidden";

interface Rail {
  /** The sidebar is hidden to give the text more room (wide windows only). */
  hidden: boolean;
  toggle: () => void;
}

const RailContext = createContext<Rail>({ hidden: false, toggle: () => {} });

function stored(): boolean {
  try {
    return localStorage.getItem(KEY) === "1";
  } catch {
    return false;
  }
}

/** Keeps whether the sidebar is shown, and remembers it for the next start. */
export function RailProvider({ children }: { children: ReactNode }) {
  const [hidden, setHidden] = useState(stored);
  const toggle = useCallback(() => {
    setHidden((was) => {
      try {
        localStorage.setItem(KEY, was ? "0" : "1");
      } catch {
        // no storage: the choice lasts until the window closes
      }
      return !was;
    });
  }, []);
  const value = useMemo(() => ({ hidden, toggle }), [hidden, toggle]);
  return <RailContext.Provider value={value}>{children}</RailContext.Provider>;
}

export const useRail = () => useContext(RailContext);
