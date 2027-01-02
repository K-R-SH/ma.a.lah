import {
  type KeyboardEvent,
  type PointerEvent,
  type ReactNode,
  useContext,
  useEffect,
  useRef,
  useState,
} from "react";
import { createPortal } from "react-dom";
import { findWord } from "@/components/reader/words";
import { DockSlot } from "@/hooks/dockSlot";

const KEY = "maalah.dock-height";
const MIN = 180;
const STEP = 24;

/** The most the dock may take: the rest is left for the text. */
const most = () => Math.max(MIN, Math.round(window.innerHeight * 0.7));

/** The first height: a part of a tall window, less of a short one. */
const first = () => Math.min(330, Math.round(window.innerHeight * 0.45));

function stored(): number {
  try {
    const n = Number(localStorage.getItem(KEY));
    if (Number.isFinite(n) && n > 0) return n;
  } catch {
    // no storage: the first height is used
  }
  return first();
}

/**
 * The height of the dock, kept for the next start. A change that is still being dragged shows at
 * once; `settled` counts the changes that are done, for what must wait until they are.
 */
function useDockHeight() {
  const [height, setHeight] = useState(stored);
  const [settled, setSettled] = useState(0);
  const clamp = (n: number) => Math.min(most(), Math.max(MIN, Math.round(n)));
  const set = (next: number) => setHeight(clamp(next));
  /** A change is done at `at` (the height now, unless a key has just changed it). */
  const done = (at = height) => {
    setSettled((n) => n + 1);
    try {
      localStorage.setItem(KEY, String(at));
    } catch {
      // no storage: the height lasts until the window closes
    }
  };
  return { height: Math.min(height, most()), set, done, settled, clamp };
}

/** Moves the text so that the word is not under the dock, when it would be. */
function reveal(key: string, dock: HTMLElement) {
  const word = findWord(document, key);
  const page = document.querySelector("main");
  if (!word || !page) return;
  const rect = word.getBoundingClientRect();
  if (rect.height === 0) return; // no layout (a test)
  // Under the sticky bar, and the grammar key when it is there.
  const under = document.querySelector("[data-bar]")?.getBoundingClientRect().bottom;
  const bar = under ?? page.getBoundingClientRect().top + 68;
  const edge = dock.getBoundingClientRect().top - 12;
  // Never so far that the word goes under the bar.
  if (rect.bottom > edge)
    page.scrollTop += Math.min(rect.bottom - edge, Math.max(0, rect.top - bar));
  else if (rect.top < bar) page.scrollTop += rect.top - bar;
}

/** The panel now in the dock, by what closes it. */
let docked: { close: (replaced: boolean) => void } | null = null;

/** The dock holds one panel: opening one closes the other. */
function useDockAlone(onClose: (replaced?: boolean) => void, shows: string) {
  const close = useRef(onClose);
  close.current = onClose;
  const [me] = useState(() => ({ close: (replaced: boolean) => close.current(replaced) }));
  // biome-ignore lint/correctness/useExhaustiveDependencies: asked again when it shows something else
  useEffect(() => {
    if (docked && docked !== me) docked.close(true);
    docked = me;
  }, [me, shows]);
  useEffect(
    () => () => {
      if (docked === me) docked = null;
    },
    [me],
  );
}

/**
 * A panel docked to the bottom of the text, as a split: the text stays readable above it and
 * scrolls on its own, and a drag on the grip makes the dock taller or shorter. It holds nothing
 * back from the page, so it is not a dialog and has no backdrop.
 */
export function Dock({
  label,
  focusKey,
  focus,
  chosen = null,
  onClose,
  resizeLabel = "Resize word study",
  children,
}: {
  label: string;
  resizeLabel?: string;
  /** The word on show: the text is moved so that it is not hidden by the dock. */
  focusKey: string;
  /** Move the focus into the dock when it opens (it was opened with the keyboard). */
  focus: boolean;
  /** Changes when the focus should move in again, though the dock is open. */
  chosen?: object | null;
  /** `replaced`: another panel is taking the dock, so the focus is its to set. */
  onClose: (replaced?: boolean) => void;
  children: ReactNode;
}) {
  const el = useRef<HTMLElement>(null);
  const { height, set, done, settled, clamp } = useDockHeight();
  const drag = useRef<{ y: number; from: number } | null>(null);

  useDockAlone(onClose, focusKey);
  useEffect(() => {
    // After whatever the panel it replaces does with the focus.
    if (focus) setTimeout(() => el.current?.focus(), 0);
  }, [focus]);
  // Only what was chosen from a list: going from that back to a word of the text leaves the
  // focus there.
  // biome-ignore lint/correctness/useExhaustiveDependencies: again for each choice
  useEffect(() => {
    if (focus && chosen) setTimeout(() => el.current?.focus(), 0);
  }, [chosen]);
  // biome-ignore lint/correctness/useExhaustiveDependencies: runs for a new word and when a resize is done
  useEffect(() => {
    if (el.current) reveal(focusKey, el.current);
  }, [focusKey, settled]);

  const down = (e: PointerEvent<HTMLDivElement>) => {
    drag.current = { y: e.clientY, from: height };
    e.currentTarget.setPointerCapture?.(e.pointerId);
  };
  const move = (e: PointerEvent<HTMLDivElement>) => {
    if (drag.current) set(drag.current.from + drag.current.y - e.clientY);
  };
  const up = () => {
    if (!drag.current) return;
    drag.current = null;
    done();
  };
  const key = (e: KeyboardEvent<HTMLDivElement>) => {
    const to =
      e.key === "ArrowUp"
        ? height + STEP
        : e.key === "ArrowDown"
          ? height - STEP
          : e.key === "Home"
            ? MIN
            : e.key === "End"
              ? most()
              : null;
    if (to === null) return;
    e.preventDefault();
    set(to);
    done(clamp(to));
  };

  const slot = useContext(DockSlot);
  const section = (
    <section
      ref={el}
      aria-label={label}
      tabIndex={-1}
      className="@container relative z-10 flex flex-none flex-col outline-none"
      style={{
        height,
        background: "var(--surface-raised)",
        borderTop: "1px solid var(--control-border)",
        boxShadow: "0 -6px 0 color-mix(in srgb, var(--ink) 7%, transparent)",
      }}
      onKeyDown={(e) => {
        if (e.key === "Escape") {
          e.stopPropagation();
          onClose();
        }
      }}
    >
      {/* biome-ignore lint/a11y/useSemanticElements: an <hr> cannot hold the grip, and a separator that can be moved takes the focus, as the ARIA pattern says */}
      <div
        role="separator"
        aria-orientation="horizontal"
        aria-label={resizeLabel}
        aria-valuemin={MIN}
        aria-valuemax={most()}
        aria-valuenow={height}
        tabIndex={0}
        className="absolute inset-x-0 -top-[13px] flex h-[26px] cursor-row-resize touch-none items-center justify-center"
        onPointerDown={down}
        onPointerMove={move}
        onPointerUp={up}
        onPointerCancel={up}
        onKeyDown={key}
      >
        <span
          aria-hidden="true"
          className="block h-[5px] w-11 rounded-sm"
          style={{ background: "var(--control-border)" }}
        />
      </div>
      {children}
    </section>
  );
  return slot ? createPortal(section, slot) : section;
}
