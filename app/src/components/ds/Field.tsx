import { type InputHTMLAttributes, type ReactNode, type SelectHTMLAttributes, useId } from "react";
import { cn } from "@/lib/utils";
import { Icon } from "./Icon";

/** A text field with its label above and a message below (an error replaces the hint). */
export function TextField({
  label,
  hint,
  error,
  className,
  ...rest
}: {
  label: string;
  hint?: ReactNode;
  error?: string | null;
} & InputHTMLAttributes<HTMLInputElement>) {
  const id = useId();
  const noteId = `${id}-note`;
  const note = error ?? hint;
  return (
    <div className={cn("ml-field-wrap", className)}>
      <label className="ml-field-label" htmlFor={id}>
        {label}
      </label>
      <div className={cn("ml-field", error && "ml-field--error")}>
        <input
          id={id}
          aria-invalid={error ? true : undefined}
          aria-describedby={note ? noteId : undefined}
          {...rest}
        />
      </div>
      {note ? (
        <p
          id={noteId}
          role={error ? "alert" : undefined}
          className={cn(
            "text-[13px] leading-[18px]",
            error ? "text-[var(--danger)]" : "text-muted",
          )}
        >
          {note}
        </p>
      ) : null}
    </div>
  );
}

/** A native select in the design system's frame. */
export function SelectField({
  label,
  className,
  children,
  ...rest
}: { label: string } & SelectHTMLAttributes<HTMLSelectElement>) {
  const id = useId();
  return (
    <div className={cn("ml-field-wrap", className)}>
      <label className="ml-field-label" htmlFor={id}>
        {label}
      </label>
      <div className="ml-select">
        <select id={id} {...rest}>
          {children}
        </select>
        <Icon name="down" size={18} />
      </div>
    </div>
  );
}
