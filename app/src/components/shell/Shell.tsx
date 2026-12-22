import { Outlet } from "react-router-dom";
import { RailProvider, useRail } from "@/hooks/rail";
import { NavRail, TabBar } from "./nav";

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
  return (
    <div className="shell">
      {hidden ? null : <NavRail />}
      <main className="shell__main" id="main">
        <Outlet />
      </main>
      <TabBar />
    </div>
  );
}
