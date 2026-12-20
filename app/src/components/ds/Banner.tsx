import type { ReactNode } from "react";
import { cn } from "@/lib/utils";
import { Icon } from "./Icon";

const ICON = { info: "info", warn: "alert", danger: "alert", ok: "check" } as const;

export function Banner({
  tone = "info",
  title,
  children,
  actions,
  className,
}: {
  tone?: "info" | "warn" | "danger" | "ok";
  title: string;
  children?: ReactNode;
  actions?: ReactNode;
  className?: string;
}) {
  return (
    <div
      className={cn("ml-banner", tone !== "info" && `ml-banner--${tone}`, className)}
      role={tone === "danger" ? "alert" : "status"}
    >
      <span className="ml-banner__tile">
        <Icon name={ICON[tone]} size={18} />
      </span>
      <div className="ml-banner__body">
        <p className="ml-banner__title">{title}</p>
        {children ? <p className="ml-banner__text">{children}</p> : null}
        {actions ? <div className="ml-banner__act">{actions}</div> : null}
      </div>
    </div>
  );
}
