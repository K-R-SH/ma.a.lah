import { type ReactNode, useEffect, useId, useRef } from "react";
import { IconButton } from "./Button";

const FOCUSABLE =
  "button:not([disabled]), [href], input, select, textarea, [tabindex]:not([tabindex='-1'])";

/** Tab and Shift+Tab wrap around inside the dialog instead of reaching the page behind it. */
function keepFocusInside(e: KeyboardEvent, dialog: HTMLElement) {
  const items = dialog.querySelectorAll<HTMLElement>(FOCUSABLE);
  const first = items[0];
  const last = items[items.length - 1];
  if (!first || !last) return;
  const active = document.activeElement;
  if (e.shiftKey && (active === first || active === dialog)) {
    e.preventDefault();
    last.focus();
  } else if (!e.shiftKey && active === last) {
    e.preventDefault();
    first.focus();
  }
}

/** A modal dialog: focus moves in, Escape closes, focus goes back to where it came from. */
export function Dialog({
  title,
  children,
  actions,
  onClose,
  wide,
  sheet,
}: {
  title: string;
  children: ReactNode;
  actions?: ReactNode;
  onClose: () => void;
  /** A wide dialog (880px) that sits near the top, for a dialog with several columns. */
  wide?: boolean;
  /** Fill the window, as a phone does: the body is a column that the content divides itself. */
  sheet?: boolean;
}) {
  const ref = useRef<HTMLDivElement>(null);
  const titleId = useId();
  const closeRef = useRef(onClose);
  closeRef.current = onClose;
  // Taken while rendering: a field with autoFocus has taken the focus by the time effects run.
  const opener = useRef(document.activeElement as HTMLElement | null);

  useEffect(() => {
    const previous = opener.current;
    // A field that took focus itself (autoFocus) keeps it.
    if (!ref.current?.contains(document.activeElement)) ref.current?.focus();
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") closeRef.current();
      if (e.key === "Tab" && ref.current) keepFocusInside(e, ref.current);
    };
    document.addEventListener("keydown", onKey);
    return () => {
      document.removeEventListener("keydown", onKey);
      previous?.focus?.();
    };
  }, []);

  return (
    // biome-ignore lint/a11y/noStaticElementInteractions: the backdrop only closes on a click; Escape does the same from the keyboard
    <div
      className="ml-overlay"
      // Inline: the design system's own rule for the overlay would win over utility classes.
      style={
        sheet
          ? { padding: 0, alignItems: "stretch" }
          : wide
            ? { alignItems: "flex-start", paddingTop: 56, overflowY: "auto" }
            : undefined
      }
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div
        className="ml-dialog"
        style={
          sheet
            ? { width: "100%", maxHeight: "none", borderRadius: 0, border: 0 }
            : wide
              ? { width: "min(880px, 100%)" }
              : undefined
        }
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
        tabIndex={-1}
        ref={ref}
      >
        <div
          className="ml-dialog__head"
          style={
            sheet ? { borderBottom: "1px solid var(--hairline)", paddingBottom: 12 } : undefined
          }
        >
          <h2
            className="ml-dialog__title"
            id={titleId}
            style={sheet ? { fontFamily: "var(--font-sans)" } : undefined}
          >
            {title}
          </h2>
          <IconButton icon="x" label="Close" onClick={onClose} />
        </div>
        <div
          className="ml-dialog__body"
          style={
            sheet
              ? {
                  display: "flex",
                  flexDirection: "column",
                  flex: 1,
                  minHeight: 0,
                  padding: 0,
                  overflow: "hidden",
                }
              : undefined
          }
        >
          {children}
        </div>
        {actions ? <div className="ml-dialog__foot">{actions}</div> : null}
      </div>
    </div>
  );
}
