import { useCallback, useEffect, useRef, useState } from "react";
import { findWord, type PickedWord, readWord } from "@/components/reader/words";

/** How long the pointer or the focus rests on a word before its popup shows. */
export const PAUSE = 300;
/** Long enough to move the pointer from the word into the popup. */
const LEAVE = 200;

/** Marks the popup, so that what happens inside it does not close it. */
export const QUICK = "data-quick-lexicon";

const WORDS = "[data-word-key]";

const wordAt = (target: EventTarget | null) =>
  target instanceof Element ? target.closest<HTMLElement>(WORDS) : null;

const inPopup = (target: EventTarget | null) =>
  target instanceof Element && target.closest(`[${QUICK}]`) !== null;

/**
 * Which word the quick lexicon shows. It listens to the whole page, so the text does not have to
 * pass anything on: a mouse or the keyboard resting on a word shows it, and a finger's first tap
 * is taken here (`tap`) instead of opening the panel. `off` while it is switched off or the panel
 * is open.
 */
export function useQuickLexicon(off: boolean) {
  const [word, setWord] = useState<PickedWord | null>(null);
  const shown = useRef<PickedWord | null>(null);
  shown.current = word;
  /** How the person last acted: a tap has no hover, and a focus it gives is not the keyboard's. */
  const input = useRef<"mouse" | "touch" | "key">("mouse");
  const showing = useRef<ReturnType<typeof setTimeout>>(undefined);
  const hiding = useRef<ReturnType<typeof setTimeout>>(undefined);

  // The pointer is in the popup: a word it crossed on the way does not take over.
  const stay = useCallback(() => {
    clearTimeout(hiding.current);
    clearTimeout(showing.current);
  }, []);
  const close = useCallback(() => {
    clearTimeout(showing.current);
    clearTimeout(hiding.current);
    setWord(null);
  }, []);
  const leave = useCallback(() => {
    clearTimeout(showing.current);
    clearTimeout(hiding.current);
    hiding.current = setTimeout(() => setWord(null), LEAVE);
  }, []);

  useEffect(() => {
    if (off) return;
    const rest = (el: HTMLElement) => {
      stay();
      clearTimeout(showing.current);
      showing.current = setTimeout(() => setWord(readWord(el)), PAUSE);
    };
    const listeners: [string, (e: Event) => void][] = [
      [
        "pointerdown",
        (e) => {
          input.current = (e as PointerEvent).pointerType === "touch" ? "touch" : "mouse";
        },
      ],
      [
        "pointerover",
        (e) => {
          const el = wordAt(e.target);
          if (el && (e as PointerEvent).pointerType !== "touch") rest(el);
        },
      ],
      [
        "pointerout",
        (e) => {
          const el = wordAt(e.target);
          const to = (e as PointerEvent).relatedTarget;
          if (!el || (e as PointerEvent).pointerType === "touch") return;
          if (!(to instanceof Node && el.contains(to)) && !inPopup(to)) leave();
        },
      ],
      [
        "focusin",
        (e) => {
          const el = wordAt(e.target);
          if (el && input.current === "key") rest(el);
        },
      ],
      [
        "focusout",
        (e) => {
          const to = (e as FocusEvent).relatedTarget;
          if (wordAt(e.target) && input.current === "key" && !inPopup(to)) leave();
        },
      ],
      [
        "keydown",
        (e) => {
          input.current = "key";
          if ((e as KeyboardEvent).key !== "Escape" || !shown.current) return;
          e.stopPropagation();
          e.preventDefault();
          const inside = inPopup(e.target);
          const at = shown.current.key;
          close();
          if (!inside) return;
          findWord(document, at)?.focus();
          // The focus that comes back to the word does not open it again.
          clearTimeout(showing.current);
        },
      ],
      [
        "click",
        (e) => {
          if (!wordAt(e.target) && !inPopup(e.target)) close();
        },
      ],
    ];
    for (const [type, listener] of listeners) document.addEventListener(type, listener, true);
    return () => {
      for (const [type, listener] of listeners) document.removeEventListener(type, listener, true);
      close();
    };
  }, [off, stay, leave, close]);

  /** A word was chosen. True when this was a finger's first tap, which only shows the popup. */
  const tap = useCallback(
    (picked: PickedWord, byKeyboard: boolean) => {
      const first =
        !off && !byKeyboard && input.current === "touch" && shown.current?.key !== picked.key;
      if (first) setWord(picked);
      else close();
      return first;
    },
    [off, close],
  );

  return { word: off ? null : word, tap, close, stay, leave };
}
