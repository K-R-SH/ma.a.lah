import type { HTMLAttributes, ReactNode } from "react";
import { cn } from "@/lib/utils";

export function Card({
  flush,
  raised,
  className,
  children,
  ...rest
}: HTMLAttributes<HTMLElement> & { flush?: boolean; raised?: boolean }) {
  return (
    <section
      className={cn("ml-card", flush && "ml-card--flush", raised && "ml-card--raised", className)}
      {...rest}
    >
      {children}
    </section>
  );
}

/** The small caps heading at the top of a card. */
export function CardHead({ children }: { children: ReactNode }) {
  return (
    <div className="card-head">
      <h2 className="label">{children}</h2>
    </div>
  );
}
