import { createContext } from "react";

/** The place under the scrolling screen where a docked panel is drawn (see the shell). */
export const DockSlot = createContext<HTMLElement | null>(null);
