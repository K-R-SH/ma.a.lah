import { type FormEvent, type ReactNode, useEffect, useId, useState } from "react";
import { IconButton } from "@/components/ds/Button";
import { Icon } from "@/components/ds/Icon";
import { useReadRange } from "@/hooks/search";
import { toIpcError } from "@/ipc/api";
import { cn } from "@/lib/utils";

/** How long to wait after typing before asking what the range means. */
const TYPING_MS = 200;

const FIELD =
  "ml-field focus-within:border-[var(--brand)] focus-within:shadow-[0_0_0_3px_var(--surface-sunken)]";

/** The words to look for. Enter searches. */
export function QueryField({
  value,
  onChange,
  onSubmit,
  onClear,
  placeholder,
}: {
  value: string;
  onChange: (value: string) => void;
  onSubmit: () => void;
  onClear: () => void;
  placeholder: string;
}) {
  const id = useId();
  const submit = (e: FormEvent) => {
    e.preventDefault();
    onSubmit();
  };
  return (
    // biome-ignore lint/a11y/useSemanticElements: <search> is not in every webview yet
    <form role="search" onSubmit={submit}>
      <div className={FIELD} style={{ minHeight: 56 }}>
        <Icon name="search" size={20} />
        <label htmlFor={id} className="sr-only">
          Search for
        </label>
        <input
          id={id}
          value={value}
          placeholder={placeholder}
          enterKeyHint="search"
          autoComplete="off"
          spellCheck={false}
          onChange={(e) => onChange(e.target.value)}
        />
        {value ? <IconButton icon="x" label="Clear" size="sm" onClick={onClear} /> : null}
      </div>
    </form>
  );
}

/** A menu that says its choice: a field on a wide window, a chip on a phone. */
export function Menu({
  label,
  value,
  onChange,
  chip,
  children,
}: {
  label: string;
  value: string;
  onChange: (value: string) => void;
  chip: boolean;
  children: ReactNode;
}) {
  return (
    <div className={cn("ml-select", chip ? "min-w-0 max-w-full" : "min-w-[170px]")}>
      <select
        aria-label={label}
        value={value}
        onChange={(e) => onChange(e.target.value)}
        style={chip ? { minHeight: 44, font: "600 13px/18px var(--font-sans)" } : undefined}
      >
        {children}
      </select>
      <Icon name="down" size={18} />
    </div>
  );
}

/** The "Book or range" field, with how what is typed reads. Enter searches there. */
export function RangeField({
  module,
  value,
  onApply,
}: {
  module: string;
  /** The range being searched. */
  value: string;
  onApply: (text: string) => void;
}) {
  const id = useId();
  const noteId = useId();
  const [text, setText] = useState(value);
  const [asked, setAsked] = useState(value.trim());
  useEffect(() => setText(value), [value]);
  useEffect(() => {
    const timer = setTimeout(() => setAsked(text.trim()), TYPING_MS);
    return () => clearTimeout(timer);
  }, [text]);
  const read = useReadRange(module, asked);
  const error = asked && read.isError ? toIpcError(read.error).message : null;
  const reads = asked === text.trim() ? read.data : undefined;
  return (
    <form
      className="max-w-[420px]"
      onSubmit={(e) => {
        e.preventDefault();
        if (text.trim()) onApply(text.trim());
      }}
    >
      <label className="ml-field-label" htmlFor={id}>
        Book or range
      </label>
      <div className={cn(FIELD, error && "ml-field--error")} style={{ marginBlock: 6 }}>
        <input
          id={id}
          value={text}
          placeholder="John, Gen-Deut, Mt 5-7"
          enterKeyHint="search"
          autoComplete="off"
          spellCheck={false}
          aria-invalid={error ? true : undefined}
          aria-describedby={noteId}
          onChange={(e) => setText(e.target.value)}
        />
      </div>
      <p
        id={noteId}
        aria-live="polite"
        className={cn("text-[13.5px]", error ? "text-[var(--danger)]" : "text-muted")}
      >
        {error ??
          (reads ? (
            <>
              Reads as <b className="text-ink">{reads}</b>. Press Enter to search there.
            </>
          ) : (
            "Type a book or a range, then press Enter."
          ))}
      </p>
    </form>
  );
}
