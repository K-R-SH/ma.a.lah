import type { ReactNode } from "react";
import { useApi } from "@/ipc/context";

/**
 * A link to a page outside the app. It opens in the system's browser and never in the app's own
 * window, and the arrow says that it leaves the app. Only addresses that
 * `src-tauri/capabilities/default.json` allows can be opened.
 */
export function ExternalLink({ href, children }: { href: string; children: ReactNode }) {
  const api = useApi();
  const open = (e: { preventDefault: () => void }) => {
    e.preventDefault();
    void api.openExternal(href);
  };
  return (
    <a
      href={href}
      rel="noreferrer"
      className="text-(--brand-strong) underline"
      onClick={open}
      // A middle click would open the address in a window of the app. A right click is left alone.
      onAuxClick={(e) => {
        if (e.button === 1) open(e);
      }}
    >
      {children}
      <span aria-hidden="true"> ↗</span>
    </a>
  );
}
