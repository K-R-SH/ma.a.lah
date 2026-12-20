import type { ReactNode } from "react";
import { cn } from "@/lib/utils";

export function Chip({
  tone,
  children,
  className,
}: {
  tone?: "ok" | "warn" | "danger" | "muted";
  children: ReactNode;
  className?: string;
}) {
  return <span className={cn("ml-chip", tone && `ml-chip--${tone}`, className)}>{children}</span>;
}
