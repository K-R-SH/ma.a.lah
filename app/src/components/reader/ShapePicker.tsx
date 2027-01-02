import { Portal } from "@ark-ui/react/portal";
import { useState } from "react";
import { Dialog } from "@/components/ds/Dialog";
import { Icon } from "@/components/ds/Icon";
import { SHAPES } from "@/components/reader/grammar";
import { PHONE, useMediaQuery } from "@/hooks/media";
import type { LineShape } from "@/ipc/types";

/** A line of one shape, as long as a short word. */
const Picture = ({ shape }: { shape: LineShape }) => (
  <span
    aria-hidden="true"
    className="ml-gram block h-0 w-[60px] shrink-0"
    data-line={shape}
    data-ink="ink"
  />
);

/** The line a part has, shown as it is drawn, which opens the choice of another. */
export function ShapePicker({
  label,
  title,
  value,
  disabled,
  onChange,
}: {
  label: string;
  title: string;
  value: LineShape;
  disabled?: boolean;
  onChange: (shape: LineShape) => void;
}) {
  const [open, setOpen] = useState(false);
  const phone = useMediaQuery(PHONE);
  const name = SHAPES.find((s) => s.value === value)?.label;
  return (
    <>
      <button
        type="button"
        className="ml-select__trigger !w-[104px] shrink-0"
        aria-label={`${label}: ${name}`}
        aria-haspopup="dialog"
        disabled={disabled ?? false}
        onClick={() => setOpen(true)}
      >
        <Picture shape={value} />
        <Icon name="down" size={18} />
      </button>
      {open ? (
        <Portal>
          <Dialog title={title} bottom={phone} width={390} onClose={() => setOpen(false)}>
            <div className="grid grid-cols-2 gap-2 max-sm:px-4 max-sm:pb-4">
              {SHAPES.map((s) => (
                <button
                  key={s.value}
                  type="button"
                  className="flex min-h-14 cursor-pointer flex-col items-center justify-center gap-2 rounded-[var(--radius-sm)] border border-[var(--control-border)] bg-transparent text-[14px] text-[var(--ink)] aria-pressed:bg-[var(--brand-tint)] aria-pressed:font-semibold"
                  aria-pressed={s.value === value}
                  onClick={() => {
                    onChange(s.value);
                    setOpen(false);
                  }}
                >
                  <Picture shape={s.value} />
                  {s.label}
                </button>
              ))}
            </div>
          </Dialog>
        </Portal>
      ) : null}
    </>
  );
}
