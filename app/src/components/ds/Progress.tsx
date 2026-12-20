import { cn } from "@/lib/utils";

/** Without a value the bar shows that something is running. */
export function Progress({
  label,
  value,
  className,
}: {
  label: string;
  value?: number;
  className?: string;
}) {
  const busy = value === undefined;
  const v = busy ? 0 : Math.max(0, Math.min(100, value));
  return (
    <div className={cn("ml-progress", busy && "ml-progress--busy", className)}>
      <div className="ml-progress__top">
        <span>{label}</span>
        {busy ? null : <span>{Math.round(v)}%</span>}
      </div>
      <div
        className="ml-progress__bar"
        role="progressbar"
        aria-label={label}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={busy ? undefined : v}
      >
        <div className="ml-progress__fill" style={busy ? undefined : { width: `${v}%` }} />
      </div>
    </div>
  );
}
