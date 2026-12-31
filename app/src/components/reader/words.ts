import {
  type FocusEvent,
  type KeyboardEvent,
  type MouseEvent,
  useCallback,
  useLayoutEffect,
  useRef,
} from "react";
import type { Highlight } from "@/components/reader/highlight";
import type { Matched } from "@/ipc/types";

/** The word the person chose in the text: what the word study needs, read back from the page. */
export interface PickedWord {
  /** Names the word on the page (it stays the same while the chapter is drawn the same). */
  key: string;
  /** The version it was read in; words are grouped by it. */
  group: string;
  /** The word as written in the version, for the panel's first line. */
  text: string;
  /** Each number once, however often the word is tagged with it. */
  strongs: string[];
  /** The numbers the word is tagged with more than once, and how often. */
  repeated?: Record<string, number>;
  lemma: string[];
  morph: string[];
  /** For a word whose version gives no code: what the Hebrew or Greek text says of it. */
  matched?: Matched[];
  /** The verse it belongs to (0 when it stands before the first verse). */
  verse: number;
  /** Where that verse is, in its version's numbering, when the page says. */
  book?: string;
  chapter?: number;
  /** Set for a word chosen from a list of a verse, not in the text: what opened the list. */
  listedFrom?: HTMLElement | "moved";
}

/** A verse as its version numbers it. */
export interface VerseRef {
  module: string;
  book: string;
  chapter: number;
  verse: number;
}

/** How the page draws words for the word study: which one is chosen, and where words belong. */
export interface WordStudy {
  /** `PickedWord.key` of the chosen word. */
  selected: string | null;
  /** The numbers that light up with the chosen word, and those related to them. */
  highlight?: Highlight | undefined;
  /** The version the words of this run of text belong to. */
  group: string;
  /** Keeps the keys of words apart from those of other runs of text on one page. */
  scope: string;
}

const split = (value: string | null): string[] => (value ? value.split(" ").filter(Boolean) : []);

const WORDS = "[data-word-key]";

const NUMBERS = "button[data-verse]";

/** What the keyboard moves through, each with its own tab stop in each version. */
const KINDS = [WORDS, NUMBERS];

/** The version a run of text belongs to; its container says so (`data-group`). */
const groupName = (el: Element) => el.closest("[data-group]")?.getAttribute("data-group") ?? "";

/** The verse a word stands in: the last verse number before it in its own run of text. */
function verseOf(el: HTMLElement): Pick<PickedWord, "verse" | "book" | "chapter"> {
  const run = el.closest("[data-group]") ?? document;
  let found: Element | null = null;
  for (const v of run.querySelectorAll("[data-verse]")) {
    if (!(v.compareDocumentPosition(el) & Node.DOCUMENT_POSITION_FOLLOWING)) break;
    found = v;
  }
  const book = found?.getAttribute("data-book");
  return {
    verse: Number(found?.getAttribute("data-verse") ?? 0),
    ...(book ? { book, chapter: Number(found?.getAttribute("data-chapter")) } : {}),
  };
}

/** Read a word back from the button that was pressed. */
export function readWord(el: HTMLElement): PickedWord {
  const times = new Map<string, number>();
  for (const s of split(el.getAttribute("data-strongs")))
    if (!isTenseNumber(s)) times.set(s, (times.get(s) ?? 0) + 1);
  return {
    key: el.getAttribute("data-word-key") ?? "",
    group: groupName(el),
    text: (el.textContent ?? "").trim(),
    strongs: [...times.keys()],
    repeated: Object.fromEntries([...times].filter(([, n]) => n > 1)),
    lemma: split(el.getAttribute("data-lemma")),
    morph: split(el.getAttribute("data-morph")),
    matched: JSON.parse(el.getAttribute("data-matched") ?? "[]"),
    ...verseOf(el),
  };
}

/** The words (or verse numbers) of one group, in the order of the page. */
function groupOf(root: HTMLElement, kind: string, group: string): HTMLElement[] {
  return [...root.querySelectorAll<HTMLElement>(kind)].filter((w) => groupName(w) === group);
}

/** The button that shows this word, if the page draws it. */
export function findWord(root: ParentNode, key: string): HTMLElement | null {
  for (const el of root.querySelectorAll<HTMLElement>(WORDS))
    if (el.getAttribute("data-word-key") === key) return el;
  return null;
}

/**
 * Words are one tab stop for each version, as a list is: Tab goes into the text and out of it,
 * and the arrow keys move from word to word. Which word holds the tab stop is kept on the page,
 * not in state, so a chapter of thousands of words is not drawn again for each step.
 */
/**
 * Give or take the tab stop. A verse number is a `<button>`, so it has the stop by having no
 * `tabindex`; a `tabindex="0"` on it reads to axe as something that reaches behind an open dialog.
 */
function setStop(el: HTMLElement, on: boolean) {
  if (on && el instanceof HTMLButtonElement) el.removeAttribute("tabindex");
  else el.setAttribute("tabindex", on ? "0" : "-1");
}

function restTabStops(root: HTMLElement, kind: string, groups: readonly string[]) {
  // Verse numbers are found by tag name and sifted here: in jsdom a second round of selectors over
  // every element of a long chapter costs a tenth of the draw.
  const numbers =
    kind === NUMBERS
      ? Array.from(root.getElementsByTagName("button")).filter((b) => b.hasAttribute("data-verse"))
      : undefined;
  const stops = numbers
    ? numbers.filter((b) => b.getAttribute("tabindex") !== "-1")
    : root.querySelectorAll<HTMLElement>(`${kind}[tabindex="0"]`);
  const held = new Set<string>();
  for (const w of stops) {
    const group = groupName(w);
    if (held.has(group)) setStop(w, false);
    held.add(group);
  }
  for (const group of groups) {
    if (held.has(group)) continue;
    const quoted = group.replace(/["\\]/g, "\\$&");
    const first = numbers
      ? numbers.find((b) => groupName(b) === group)
      : root.querySelector<HTMLElement>(`[data-group="${quoted}"] ${kind}`);
    if (first) setStop(first, true);
  }
}

function moveStop(to: HTMLElement, kind: string, root: HTMLElement) {
  for (const w of groupOf(root, kind, groupName(to))) setStop(w, w === to);
}

/** The word or verse number that an event came from, and which of the two it is. */
function stopOf(target: EventTarget) {
  for (const kind of KINDS) {
    const el = (target as Element).closest<HTMLElement>(kind);
    if (el) return { el, kind };
  }
  return null;
}

/** A word is a span with the role of a button, so Enter and Space are handled here. */
function openWithKey(e: KeyboardEvent, onPick: (word: PickedWord, byKeyboard: boolean) => void) {
  if (e.key !== "Enter" && e.key !== " ") return false;
  const word = (e.target as Element).closest<HTMLElement>(WORDS);
  if (!word || e.altKey || e.ctrlKey || e.metaKey) return false;
  e.preventDefault();
  onPick(readWord(word), true);
  return true;
}

/**
 * What a run of text with words needs: a press on a word picks it, Left and Right move between
 * the words (Right is the next word, also in a right-to-left text where it points the other way),
 * and Escape closes what the word opened. Spread the result on the element around the text.
 */
export function useWordKeys({
  groups,
  selected,
  onPick,
  onClose,
  onVerse,
}: {
  /** A verse number was pressed: open its menu. */
  onVerse?:
    | ((
        verse: VerseRef,
        number: HTMLElement,
        pick?: (word: PickedWord, byKeyboard: boolean) => void,
      ) => void)
    | undefined;
  /** The versions whose words the element holds; each has one tab stop. */
  groups: readonly string[];
  selected: string | null;
  onPick: (word: PickedWord, byKeyboard: boolean) => void;
  onClose: () => void;
}) {
  const ref = useRef<HTMLDivElement>(null);
  // Without a dependency list on purpose: a new chapter or a changed setting draws new words.
  useLayoutEffect(() => {
    if (ref.current) for (const kind of KINDS) restTabStops(ref.current, kind, groups);
  });
  const onClick = useCallback(
    (e: MouseEvent) => {
      const number = (e.target as Element).closest<HTMLElement>(NUMBERS);
      if (number) {
        onVerse?.(
          {
            module: groupName(number),
            book: number.getAttribute("data-book") ?? "",
            chapter: Number(number.getAttribute("data-chapter")),
            verse: Number(number.getAttribute("data-verse")),
          },
          number,
          onPick,
        );
        return;
      }
      const el = (e.target as Element).closest<HTMLElement>(WORDS);
      if (!el) return;
      // A click made with Enter or Space has no position: the person is using the keyboard.
      onPick(readWord(el), e.detail === 0);
    },
    [onPick, onVerse],
  );
  const onKeyDown = useCallback(
    (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        if (selected) {
          e.stopPropagation();
          onClose();
        }
        return;
      }
      if (openWithKey(e, onPick)) return;
      if (e.key !== "ArrowLeft" && e.key !== "ArrowRight") return;
      if (e.altKey || e.ctrlKey || e.metaKey) return; // Alt+arrow turns the page
      const stop = stopOf(e.target);
      const root = ref.current;
      if (!stop || !root) return;
      const { el, kind } = stop;
      const rtl = el.closest("[dir]")?.getAttribute("dir") === "rtl";
      const forward = (e.key === "ArrowRight") !== rtl;
      const words = groupOf(root, kind, groupName(el));
      const at = words.indexOf(el);
      const to = words[at + (forward ? 1 : -1)];
      if (!to) return;
      e.preventDefault();
      moveStop(to, kind, root);
      to.focus();
    },
    [selected, onPick, onClose],
  );
  const onFocus = useCallback((e: FocusEvent) => {
    const stop = stopOf(e.target);
    if (stop && ref.current) moveStop(stop.el, stop.kind, ref.current);
  }, []);
  return { ref, onClick, onKeyDown, onFocus };
}

/**
 * The numbers G5625 to G5942 and H8675 to H8853 stand for tense, voice and mood. Some texts tag
 * verbs with them beside the word's own number, and no lexicon explains them. Higher numbers are
 * not tense codes: some texts use them for more words, prefixes and punctuation.
 */
export function isTenseNumber(strongs: string): boolean {
  const m = /^([GH])0*(\d+)/i.exec(strongs);
  if (!m) return false;
  const [from, to] = m[1]?.toUpperCase() === "G" ? [5625, 5942] : [8675, 8853];
  const n = Number(m[2]);
  return n >= from && n <= to;
}

/** The text a Strong's number is shown with: `H0430` as `H430`. */
export function shortNumber(strongs: string): string {
  const m = /^([GHgh])0*(\d+)(.*)$/.exec(strongs);
  return m ? `${(m[1] ?? "").toUpperCase()}${m[2] ?? ""}${m[3] ?? ""}` : strongs;
}
