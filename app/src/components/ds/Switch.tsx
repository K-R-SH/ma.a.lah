import { cn } from "@/lib/utils";

export function Switch({
  label,
  checked,
  onChange,
  disabled,
  className,
}: {
  label: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
  disabled?: boolean;
  className?: string;
}) {
  return (
    <button
      type="button"
      role="switch"
      className={cn("ml-switch", className)}
      aria-checked={checked}
      aria-label={label}
      disabled={disabled}
      onClick={() => onChange(!checked)}
    >
      <span className="ml-switch__track">
        <span className="ml-switch__knob" />
      </span>
    </button>
  );
}
