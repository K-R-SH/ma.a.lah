import { useRef, useState } from "react";
import { Outlet, useLocation } from "react-router-dom";
import { DockSlot } from "@/hooks/dockSlot";
import { RailProvider, useRail } from "@/hooks/rail";
import { useScrollKeys } from "@/hooks/scrollKeys";
import { activeNavId, NavRail, TabBar } from "./nav";

/** The window: navigation on the left, or at the bottom under 640px, and the open screen. */
export function Shell() {
  return (
    <RailProvider>
      <Frame />
    </RailProvider>
  );
}

function Frame() {
  const { hidden } = useRail();
  const main = useRef<HTMLElement>(null);
  const { pathname } = useLocation();
  // Only the reader has the button that brings the sidebar back, so only the reader goes without it.
  const reading = activeNavId(pathname) === "read";
  useScrollKeys(main);
  const [dock, setDock] = useState<HTMLDivElement | null>(null);
  return (
    <div className="shell">
      {hidden && reading ? null : <NavRail />}
      <div className="shell__column">
        <main ref={main} className="shell__main" id="main">
          <DockSlot.Provider value={dock}>
            <Outlet />
          </DockSlot.Provider>
        </main>
        {/* Below the screen and not in it, so their scrollbars never share an edge. */}
        <div ref={setDock} />
      </div>
      <TabBar />
    </div>
  );
}
