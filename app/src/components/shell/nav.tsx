import { Link, useLocation } from "react-router-dom";
import { Icon } from "@/components/ds/Icon";
import type { IconName } from "@/components/ds/icons";

export interface NavItem {
  id: string;
  label: string;
  /** Shorter label for the tab bar. */
  shortLabel?: string;
  icon: IconName;
  to: string;
  /** Shown but not available yet (the change that builds it is not done). */
  disabled?: boolean;
}

export const NAV_ITEMS: NavItem[] = [
  { id: "read", label: "Read", icon: "read", to: "/read" },
  { id: "search", label: "Search", icon: "search", to: "/search", disabled: true },
  { id: "library", label: "Library", icon: "library", to: "/library" },
  {
    id: "notes",
    label: "Notes & bookmarks",
    shortLabel: "Notes",
    icon: "notes",
    to: "/notes",
    disabled: true,
  },
  { id: "settings", label: "Settings", icon: "settings", to: "/settings" },
];

/** Help opens from Settings, so Settings stays the marked item while it is open. */
export function activeNavId(pathname: string): string {
  if (pathname.startsWith("/help")) return "settings";
  return NAV_ITEMS.find((i) => pathname.startsWith(i.to))?.id ?? "read";
}

function NavLinkItem({
  item,
  active,
  className,
  size,
  label,
}: {
  item: NavItem;
  active: boolean;
  className: string;
  size: number;
  label: string;
}) {
  const content = (
    <>
      <Icon name={item.icon} size={size} />
      <span>{label}</span>
    </>
  );
  if (item.disabled) {
    // Kept focusable so a screen reader finds it and hears that it is unavailable.
    return (
      // biome-ignore lint/a11y/useValidAnchor: an unavailable item has no destination on purpose
      <a role="link" tabIndex={0} aria-disabled="true" className={className}>
        {content}
      </a>
    );
  }
  return (
    <Link to={item.to} className={className} aria-current={active ? "page" : undefined}>
      {content}
    </Link>
  );
}

export function NavRail() {
  const active = activeNavId(useLocation().pathname);
  return (
    <nav className="ml-rail" aria-label="Main">
      <Link className="ml-rail__brand" to="/read">
        <span className="ml-rail__mark">
          <Icon name="steps" size={18} />
        </span>
        ma.a.lah
      </Link>
      {NAV_ITEMS.map((item) => (
        <NavLinkItem
          key={item.id}
          item={item}
          active={item.id === active}
          className="ml-rail__link"
          size={20}
          label={item.label}
        />
      ))}
    </nav>
  );
}

export function TabBar() {
  const active = activeNavId(useLocation().pathname);
  return (
    <nav className="ml-tabbar" aria-label="Main">
      {NAV_ITEMS.map((item) => (
        <NavLinkItem
          key={item.id}
          item={item}
          active={item.id === active}
          className="ml-tab"
          size={22}
          label={item.shortLabel ?? item.label}
        />
      ))}
    </nav>
  );
}
