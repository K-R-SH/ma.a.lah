import { cn } from "@/lib/utils";
import { Icon } from "./Icon";
import type { IconName } from "./icons";

export interface SegmentOption<T extends string> {
  value: T;
  label: string;
  icon?: IconName;
  disabled?: boolean;
  /** Why the option is disabled, or what it does. */
  title?: string;
}

export function SegmentedControl<T extends string>({
  label,
  options,
  value,
  onChange,
  className,
  fill,
  labelClass,
}: {
  label: string;
  options: SegmentOption<T>[];
  value: T;
  onChange: (value: T) => void;
  className?: string;
  /** Stretch across the width of the container, each option taking an equal share. */
  fill?: boolean;
  /** Classes for the text of each option, for a screen that drops the text where room is short. */
  labelClass?: string;
}) {
  return (
    // biome-ignore lint/a11y/useSemanticElements: the design system's markup; a fieldset would need its own reset
    <div className={cn("ml-seg", fill && "w-full", className)} role="group" aria-label={label}>
      {options.map((o) => (
        <button
          key={o.value}
          type="button"
          className={cn(
            "ml-seg__btn disabled:cursor-not-allowed disabled:opacity-50",
            fill && "flex-1",
          )}
          aria-pressed={o.value === value}
          disabled={o.disabled}
          title={o.title}
          onClick={() => onChange(o.value)}
        >
          {o.icon ? <Icon name={o.icon} size={16} /> : null}
          {labelClass ? <span className={labelClass}>{o.label}</span> : o.label}
        </button>
      ))}
    </div>
  );
}
