import { cn } from "@/lib/utils";

export interface SegmentOption<T extends string> {
  value: T;
  label: string;
}

export function SegmentedControl<T extends string>({
  label,
  options,
  value,
  onChange,
  className,
  fill,
}: {
  label: string;
  options: SegmentOption<T>[];
  value: T;
  onChange: (value: T) => void;
  className?: string;
  /** Stretch across the width of the container, each option taking an equal share. */
  fill?: boolean;
}) {
  return (
    // biome-ignore lint/a11y/useSemanticElements: the design system's markup; a fieldset would need its own reset
    <div className={cn("ml-seg", fill && "w-full", className)} role="group" aria-label={label}>
      {options.map((o) => (
        <button
          key={o.value}
          type="button"
          className={cn("ml-seg__btn", fill && "flex-1")}
          aria-pressed={o.value === value}
          onClick={() => onChange(o.value)}
        >
          {o.label}
        </button>
      ))}
    </div>
  );
}
