import { useRef } from "react";
import { Outlet, useLocation } from "react-router-dom";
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
  return (
    <div className="shell">
      {hidden && reading ? null : <NavRail />}
      <main ref={main} className="shell__main" id="main">
        <Outlet />
      </main>
      <TabBar />
    </div>
  );
}
