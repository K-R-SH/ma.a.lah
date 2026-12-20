import type { ReactNode } from "react";
import { cn } from "@/lib/utils";

export function ListRow({
  title,
  meta,
  trailing,
  className,
}: {
  title: ReactNode;
  meta?: ReactNode;
  trailing?: ReactNode;
  className?: string;
}) {
  return (
    <div className={cn("ml-row", className)}>
      <span className="ml-row__body">
        <div className="ml-row__title">{title}</div>
        {meta ? <div className="ml-row__meta">{meta}</div> : null}
      </span>
      {trailing ? <span className="ml-row__trail">{trailing}</span> : null}
    </div>
  );
}
