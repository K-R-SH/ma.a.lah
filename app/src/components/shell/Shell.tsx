import { Outlet } from "react-router-dom";
import { NavRail, TabBar } from "./nav";

/** The window: navigation on the left, or at the bottom under 640px, and the open screen. */
export function Shell() {
  return (
    <div className="shell">
      <NavRail />
      <main className="shell__main" id="main">
        <Outlet />
      </main>
      <TabBar />
    </div>
  );
}
