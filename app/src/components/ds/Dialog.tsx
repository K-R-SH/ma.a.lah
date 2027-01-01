import { Dialog as ArkDialog } from "@ark-ui/react/dialog";
import { type ReactNode, type RefObject, useRef } from "react";
import { IconButton } from "./Button";

/** A modal dialog: focus moves in, Escape closes, focus goes back to where it came from. */
export function Dialog({
  title,
  children,
  actions,
  onClose,
  wide,
  sheet,
  returnTo,
  focusRef,
  bottom,
  width,
}: {
  /** A width other than the design system's, for a dialog on a wide window. */
  width?: number;
  /** What takes the focus on opening, instead of the dialog itself. */
  focusRef?: RefObject<HTMLElement | null>;
  /** Where the focus goes on closing, when it is not where it was on opening. */
  returnTo?: HTMLElement;
  title: string;
  children: ReactNode;
  actions?: ReactNode;
  onClose: () => void;
  /** A wide dialog (880px) that sits near the top, for a dialog with several columns. */
  wide?: boolean;
  /** Fill the window, as a phone does: the body is a column that the content divides itself. */
  sheet?: boolean;
  /** Rise from the foot of the window, over the page: a phone's short list to choose from. */
  bottom?: boolean;
}) {
  const ref = useRef<HTMLDivElement>(null);
  // Taken while rendering: a field with autoFocus has taken the focus by the time effects run.
  const opener = useRef(document.activeElement as HTMLElement | null);

  return (
    // Mounted only while it is open. Ark UI holds the focus inside, closes on Escape and on a click
    // outside, and hides the page behind from screen readers.
    <ArkDialog.Root
      open
      onOpenChange={(e) => {
        if (!e.open) onClose();
      }}
      // A field that took focus itself (autoFocus) keeps it; otherwise the dialog takes it.
      initialFocusEl={() =>
        focusRef?.current ??
        (ref.current?.contains(document.activeElement)
          ? (document.activeElement as HTMLElement)
          : ref.current)
      }
      finalFocusEl={() => returnTo ?? opener.current}
    >
      <ArkDialog.Positioner
        className={bottom ? "ml-overlay ml-overlay--sheet" : "ml-overlay"}
        // Inline: the design system's own rule for the overlay would win over utility classes.
        // The pointer is off for the page behind a modal dialog, and must stay on here.
        style={{
          pointerEvents: "auto",
          ...(sheet
            ? { padding: 0, alignItems: "stretch" }
            : wide
              ? { alignItems: "flex-start", paddingTop: 56, overflowY: "auto" }
              : {}),
        }}
      >
        <ArkDialog.Content
          className={bottom ? "ml-sheet" : "ml-dialog"}
          style={
            sheet
              ? { width: "100%", maxHeight: "none", borderRadius: 0, border: 0 }
              : wide
                ? { width: "min(880px, 100%)" }
                : width
                  ? { width: `min(${width}px, 100%)` }
                  : undefined
          }
          ref={ref}
        >
          {bottom ? <span aria-hidden="true" className="ml-sheet__grab" /> : null}
          <div
            className="ml-dialog__head"
            style={
              sheet ? { borderBottom: "1px solid var(--hairline)", paddingBottom: 12 } : undefined
            }
          >
            <ArkDialog.Title
              className="ml-dialog__title"
              style={sheet ? { fontFamily: "var(--font-sans)" } : undefined}
            >
              {title}
            </ArkDialog.Title>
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
        </ArkDialog.Content>
      </ArkDialog.Positioner>
    </ArkDialog.Root>
  );
}
