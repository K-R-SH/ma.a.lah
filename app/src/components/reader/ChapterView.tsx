import { Collapsible } from "@ark-ui/react/collapsible";
import { Fragment, type ReactNode, useState } from "react";
import { Icon } from "@/components/ds/Icon";
import { RedLetter, Scripture, StrongsWord, VerseNumber } from "@/components/ds/Scripture";
import { inked, type Line, lineOf, pointing } from "@/components/reader/grammar";
import { markOf } from "@/components/reader/highlight";
import { usePreviews } from "@/components/reader/Previews";
import { titleInVerse } from "@/components/reader/verses";
import {
  type PickedWord,
  useWordKeys,
  type VerseRef,
  type WordStudy,
} from "@/components/reader/words";
import { useApi } from "@/ipc/context";
import type { Block, Chapter, Direction, Inline, Mark, Settings, VerseMarks } from "@/ipc/types";
import { cn } from "@/lib/utils";

/** What the page looks like: the settings that matter to the text, and which verses are marked. */
export interface ViewOptions {
  settings: Pick<
    Settings,
    | "redLetters"
    | "verseNumbers"
    | "studyMarks"
    | "textSize"
    | "headings"
    | "verseLines"
    | "grammarMarks"
    | "grammarStyle"
  >;
  /** First and last verse to mark (a place with `verse` and `verseEnd`). */
  marked?: { from: number; to: number } | null;
  /** The mark has faded (it is shown for a short time unless the person prefers no motion). */
  faded?: boolean;
  /** The way the version reads; `ltr` when not given. */
  direction?: Direction;
  /** Prefix of the element ids of the verses, so two panes of one page do not clash. */
  idPrefix?: string;
  /** The reader's own marks, and the verse menu on the numbers. Without it there are neither. */
  verses?:
    | undefined
    | {
        book: string;
        /** The chapter a verse of this run of text is in (a Parallel cell can reach into two). */
        chapterOf: (verse: number) => number;
        marksOf: (verse: number) => VerseMarks | undefined;
      };
  /** With Study marks on, words that have data open the word study; this says which is chosen. */
  study?: WordStudy;
}

/** Walks the chapter in order; `verse` is the verse the text being drawn belongs to. */
interface Walk {
  opts: ViewOptions;
  verse: number;
  seq: number;
  /** The text being drawn is a heading's. */
  heading?: boolean;
  /** The text being drawn is a note's: its references can be previewed. */
  inNote?: boolean;
  /** Words drawn so far: a word keeps its key when the marks of differences add pieces. */
  words: number;
  /** The run of text drawn so far ends in white space, or nothing is drawn in it yet. */
  spaced: boolean;
  /** No text is drawn on the line yet, so a verse here needs no break of its own. */
  fresh: boolean;
}

const key = (w: Walk, kind: string) => `${kind}-${w.seq++}`;

function isMarked(w: Walk): boolean {
  const m = w.opts.marked;
  return !!m && w.verse >= m.from && w.verse <= m.to;
}

function withMarks(marks: Mark[], children: ReactNode, redLetters: boolean, id: string): ReactNode {
  return marks.reduce<ReactNode>((inner, mark, i) => {
    const k = `${id}-${mark}-${i}`;
    switch (mark) {
      case "jesus":
        return redLetters ? <RedLetter key={k}>{inner}</RedLetter> : inner;
      case "italic":
      case "added":
        return <i key={k}>{inner}</i>;
      case "bold":
        return <b key={k}>{inner}</b>;
      case "small_caps":
      case "divine_name":
        return (
          <span key={k} className="[font-variant:small-caps]">
            {inner}
          </span>
        );
      case "sup":
        return <sup key={k}>{inner}</sup>;
      case "sub":
        return <sub key={k}>{inner}</sub>;
      // The differences view: a word the first version does not have, or says differently.
      case "differs":
      case "reworded":
        return (
          <ins key={k} className={`ml-${mark}`}>
            {inner}
          </ins>
        );
      default:
        return inner;
    }
  }, children);
}

/** The text of a verse that is part of the marked range gets the mark. */
function Marked({ on, faded, children }: { on: boolean; faded: boolean; children: ReactNode }) {
  if (!on) return <>{children}</>;
  return (
    <mark
      className={cn(
        "rounded-sm text-inherit transition-colors duration-700",
        faded ? "bg-transparent" : "bg-[var(--phrase-highlight)]",
      )}
    >
      {children}
    </mark>
  );
}

/** The verse's highlight, behind its text. */
function highlighted(w: Walk, children: ReactNode): ReactNode {
  const colour = w.opts.verses?.marksOf(w.verse)?.highlight?.colour;
  // It goes over the mark of the verses a link asked for, which with reduced motion never fades.
  if (!colour || w.heading) return children;
  return <span className={`ml-hl ml-hl--${colour}`}>{children}</span>;
}

/** The signs beside a verse number: what the reader has put on the verse. */
function Signs({ marks }: { marks: VerseMarks | undefined }) {
  if (!marks) return null;
  return (
    <>
      {marks.highlight ? (
        <span role="img" aria-label={`Highlighted ${marks.highlight.colour}`} />
      ) : null}
      {marks.bookmark ? (
        <span className="ml-sign" role="img" aria-label="Bookmarked">
          <Icon name="notes" size={13} />
        </span>
      ) : null}
      {marks.notes.length > 0 ? (
        <span className="ml-sign" role="img" aria-label="Has a note">
          <Icon name="note" size={13} />
        </span>
      ) : null}
    </>
  );
}

/** The words of a run of text, without its markup. */
function plainText(nodes: Inline[]): string {
  return nodes
    .map((n) => (n.type === "text" ? n.text : "children" in n ? plainText(n.children) : " "))
    .join("");
}

/** Letters of the Hebrew, Syriac, Arabic and other right-to-left blocks. */
const RTL_LETTER = /[\u0590-\u08FF\uFB1D-\uFDFF\uFE70-\uFEFF]/u;

/** Two lower-case Latin letters in a row: a word of a language written left to right. */
const LATIN_WORD = /(?:(?=\p{Ll})\p{Script=Latin}){2}/u;

/**
 * A note reads the way its own words do, not the way the Bible does: an English note in a Hebrew
 * Bible reads left to right. A note with lower-case Latin words is such a note, however much
 * Hebrew it quotes (`For Ketiv … Qere= …`). Otherwise, as with capital sigla such as `BHS`, most
 * of its letters decide. Nothing is set when it reads the way the text around it does.
 */
export function noteDirection(text: string, around: Direction): { dir?: Direction; lang?: string } {
  const letters = text.match(/\p{L}/gu) ?? [];
  if (letters.length === 0) return {};
  const rtl = letters.filter((l) => RTL_LETTER.test(l)).length;
  const own: Direction = !LATIN_WORD.test(text) && rtl * 2 > letters.length ? "rtl" : "ltr";
  // The language of such a note is not known, only that it is not the Bible's.
  return own === around ? {} : { dir: own, lang: "" };
}

/** The design system's boxed note marker; it opens its text right below, in the flow of the verse. */
function Note({
  label,
  tail,
  noteText,
  textDirection,
  children,
}: {
  /** The words of the note, which say which way it reads. */
  noteText: string;
  /** The way the Bible around it reads. */
  textDirection: Direction;
  label: string;
  /** Punctuation right after the marker, drawn before the opened text. */
  tail?: ReactNode;
  children: ReactNode;
}) {
  const [open, setOpen] = useState(false);
  return (
    <>
      <button
        type="button"
        className="ml-fn cursor-pointer bg-transparent p-0 align-super"
        aria-expanded={open}
        aria-label={`Note ${label}`}
        onClick={() => setOpen(!open)}
      >
        {label}
      </button>
      {tail}
      {open ? (
        <span
          role="note"
          {...noteDirection(noteText, textDirection)}
          className="my-2 block border-t border-t-[var(--hairline)] pt-2 font-(family-name:--font-sans) text-[14px] leading-[1.6] text-muted"
        >
          <span className="ml-fn align-baseline text-[12px]">{label}</span> {children}
        </span>
      ) : null}
    </>
  );
}

/** A reference in a note: it previews the verse it names, from the Bible it is written in. */
function NoteReference({ target, children }: { target: string; children: ReactNode }) {
  const { open } = usePreviews();
  return (
    <button
      type="button"
      className="cursor-pointer bg-transparent p-0 text-(--brand-strong) underline [font:inherit]"
      aria-haspopup="dialog"
      onClick={(e) => {
        const module = e.currentTarget
          .closest<HTMLElement>("[data-group]")
          ?.getAttribute("data-group");
        if (module) open(module, target);
      }}
    >
      {children}
    </button>
  );
}

/** The attributes that give a word its grammar line. */
const lineProps = (line: Line | null, rtl: boolean) =>
  line ? { "data-line": pointing(line.shape, rtl), ...inked(line.colour) } : {};

/**
 * A word that opens the word study, so the keyboard and screen readers reach it. It is a `span`
 * with the role of a button, not a `<button>`: a button never breaks across lines, so a tagged
 * phrase would wrap as a block and leave its punctuation behind (useWordKeys handles Enter and Space).
 */
function WordButton({
  wordKey,
  selected,
  mark,
  data,
  line,
  children,
}: {
  /** The attributes of the verb grammar the line below shows. */
  line: ReturnType<typeof lineProps>;
  wordKey: string;
  selected: boolean;
  /** How it is marked beside the chosen word: the same number, or a related one. */
  mark: "related" | "similar" | undefined;
  data: { strongs: string; lemma: string; morph: string; matched?: string | undefined };
  children: ReactNode;
}) {
  return (
    // biome-ignore lint/a11y/useSemanticElements: a <button> cannot break across lines
    <span
      role="button"
      className="ml-sw"
      // Which word holds the tab stop is kept on the page (see useWordKeys), so this stays -1.
      tabIndex={-1}
      aria-pressed={selected || undefined}
      data-state={selected ? "selected" : mark}
      data-word-key={wordKey}
      data-strongs={data.strongs || undefined}
      data-lemma={data.lemma || undefined}
      data-morph={data.morph || undefined}
      data-matched={data.matched}
      {...line}
    >
      {children}
    </span>
  );
}

/** A verse's number, with what the reader has put on the verse beside it. */
function verseNode(number: number, w: Walk): ReactNode {
  w.verse = number;
  const id = `${w.opts.idPrefix ?? "v"}${number}`;
  // Some modules put no space between the end of a verse and the start of the next.
  // With each verse on its own line, the break takes the place of that space.
  const broken = w.opts.settings.verseLines && !w.fresh;
  const gap = broken ? <br /> : w.spaced ? null : " ";
  w.spaced = true;
  w.fresh = false;
  const verses = w.opts.verses;
  const at = verses && { book: verses.book, chapter: verses.chapterOf(number) };
  // The anchor stays when the numbers are hidden, so a place can still be scrolled to.
  return (
    <Fragment key={key(w, "v")}>
      {gap}
      {w.opts.settings.verseNumbers ? (
        <VerseNumber n={number} id={id} menu={number > 0 ? at : undefined} />
      ) : (
        <span id={id} data-verse={number} data-book={at?.book} data-chapter={at?.chapter} />
      )}
      <Signs marks={verses?.marksOf(number)} />
    </Fragment>
  );
}

function wordNode(node: Extract<Inline, { type: "word" }>, w: Walk): ReactNode {
  const id = `w-${w.words++}`;
  const inner = inlineList(node.children, w);
  // Without Study marks, or with nothing to study, a word is just its text: a mark would
  // promise what a tap cannot give, and a long chapter has fewer elements.
  if (!w.opts.settings.studyMarks || (!node.strongs.length && !node.morph.length)) {
    return <Fragment key={id}>{inner}</Fragment>;
  }
  const data = {
    strongs: node.strongs.join(" "),
    lemma: node.lemma.join(" "),
    morph: node.morph.join(" "),
    matched: JSON.stringify(node.matched),
  };
  const study = w.opts.study;
  const { grammarMarks, grammarStyle } = w.opts.settings;
  const line = lineProps(
    grammarMarks && node.grammar ? lineOf(node.grammar, grammarStyle) : null,
    w.opts.direction === "rtl",
  );
  // Only a word with data has anything to study; the others are marked and left alone.
  if (study && (data.strongs || data.morph)) {
    const wordKey = `${study.scope}/${id}`;
    return (
      <WordButton
        key={id}
        wordKey={wordKey}
        selected={study.selected === wordKey}
        mark={study.highlight ? markOf(node.strongs, study.highlight) : undefined}
        data={data}
        line={line}
      >
        {inner}
      </WordButton>
    );
  }
  return (
    <StrongsWord key={id} data={data} line={line}>
      {inner}
    </StrongsWord>
  );
}

function inlineNode(node: Inline, w: Walk, tail?: ReactNode): ReactNode {
  switch (node.type) {
    case "verse":
      return verseNode(node.number, w);
    // A word of the first version that this one lacks, where it would stand.
    case "removed":
      w.spaced = false;
      w.fresh = false;
      return (
        <del key={key(w, "d")} className="ml-removed">
          {node.text}
        </del>
      );
    case "break":
      w.spaced = true;
      w.fresh = true;
      return <br key={key(w, "b")} />;
    case "text": {
      const id = key(w, "t");
      if (node.text) w.spaced = /\s$/.test(node.text);
      if (node.text.trim()) w.fresh = false;
      return (
        <Marked key={id} on={isMarked(w)} faded={!!w.opts.faded}>
          {highlighted(w, withMarks(node.marks, node.text, w.opts.settings.redLetters, id))}
        </Marked>
      );
    }
    case "word":
      return wordNode(node, w);
    case "note": {
      // The text of a note is not marked, and does not move the verse the walk is at.
      const { verses: _, ...plain } = w.opts;
      const inside = { ...w, inNote: true, opts: { ...plain, marked: null } };
      const inner = inlineList(node.children, inside);
      w.words = inside.words;
      w.spaced = false;
      return (
        <Note
          key={key(w, "n")}
          label={node.label}
          tail={tail}
          noteText={plainText(node.children)}
          textDirection={w.opts.direction ?? "ltr"}
        >
          {inner}
        </Note>
      );
    }
    case "reference": {
      const id = key(w, "r");
      const inner = inlineList(node.children, w);
      // Outside a note, or when it cannot be read, a reference is shown as its text.
      return w.inNote && node.target ? (
        <NoteReference key={id} target={node.target}>
          {inner}
        </NoteReference>
      ) : (
        <Fragment key={id}>{inner}</Fragment>
      );
    }
    case "variant":
      // A variant reading is kept in the data and not shown yet.
      return null;
  }
}

/**
 * Punctuation that closes what came before a note marker, such as `.”`. A straight quote opens
 * a sentence as well as closing one, so it does not count in front of a letter.
 */
const CLOSING = /^(?:(?![¿¡"'])[\p{Pe}\p{Pf}\p{Po}]|["'](?![\p{L}\p{N}]))+/u;

/** The punctuation at the start of `next` that belongs with the marker before it. */
function closingOf(next: Inline | undefined, after: Inline | undefined): string {
  if (next?.type !== "text") return "";
  const found = CLOSING.exec(next.text)?.[0] ?? "";
  // A straight quote that ends its piece of text may open the word that comes after it.
  const runsOn = after && after.type !== "verse" && after.type !== "note";
  return runsOn && found === next.text ? found.replace(/["']+$/, "") : found;
}

function inlineList(nodes: Inline[], w: Walk): ReactNode[] {
  const out: ReactNode[] = [];
  for (let i = 0; i < nodes.length; i++) {
    const node = nodes[i] as Inline;
    const next = nodes[i + 1];
    const closing = node.type === "note" ? closingOf(next, nodes[i + 2]) : "";
    if (!closing || next?.type !== "text") {
      out.push(inlineNode(node, w));
      continue;
    }
    // The punctuation stays on the marker's line, so an open note does not push it below.
    const tail = inlineNode({ ...next, text: closing }, w);
    out.push(inlineNode(node, w, tail));
    w.spaced = /\s$/.test(closing);
    const rest = next.text.slice(closing.length);
    if (rest) out.push(inlineNode({ ...next, text: rest }, w));
    i++;
  }
  return out;
}

function blockNode(block: Block, w: Walk, inVerse: boolean): ReactNode {
  w.spaced = true;
  w.fresh = true;
  switch (block.type) {
    case "heading": {
      const Tag = (block.level ?? 1) <= 2 ? "h2" : "h3";
      // A section heading is part of no verse's highlight; a title in the verse's text is.
      w.heading = !inVerse;
      const children = inlineList(block.children, w);
      w.heading = false;
      return (
        <Tag
          key={key(w, "h")}
          className="ml-sec"
          // A psalm title that is part of the verse is centred and upright-weight.
          style={block.canonical ? { textAlign: "center", fontWeight: 400 } : undefined}
        >
          {children}
        </Tag>
      );
    }
    case "paragraph":
      return (
        // Inline, because the page's `p { margin: 0 }` would win over a utility class.
        <p key={key(w, "p")} style={{ marginBottom: 14 }}>
          {inlineList(block.children, w)}
        </p>
      );
    case "lines":
      return (
        <div key={key(w, "l")} className="mb-3.5">
          {block.lines.map((line) => {
            w.spaced = true;
            w.fresh = true;
            return (
              <div
                key={key(w, "line")}
                // A line that wraps hangs under its start; each level indents one step further.
                style={{ paddingInlineStart: `${(line.indent + 1) * 1.5}em`, textIndent: "-1.5em" }}
              >
                {inlineList(line.children, w)}
              </div>
            );
          })}
        </div>
      );
  }
}

/**
 * With Headings off, a heading that is not part of the Bible's text is left out. A psalm's title
 * is part of it, and stays (STEP, `default.xsl`).
 */
export function isHidden(block: Block, settings: Pick<Settings, "headings">): boolean {
  return !settings.headings && block.type === "heading" && !block.canonical;
}

/** Draw blocks of a chapter. Pure: the same chapter and options draw the same page. */
export function Blocks({
  blocks,
  opts,
  skip,
}: {
  blocks: Block[];
  opts: ViewOptions;
  /** Blocks not to draw here. Their words are still counted, so the others keep their keys. */
  skip?: (block: Block) => boolean;
}) {
  const w: Walk = { opts, verse: 0, seq: 0, words: 0, spaced: true, fresh: true };
  return (
    <>
      {blocks.map((b, i) => {
        const drawn = blockNode(b, w, titleInVerse(blocks, i));
        return skip?.(b) || isHidden(b, opts.settings) ? null : drawn;
      })}
    </>
  );
}

/** What the text does when a word is chosen: pick it, or close what it opened. */
export interface WordActions {
  onPick: (word: PickedWord, byKeyboard: boolean) => void;
  onClose: () => void;
  /** A verse number was pressed. */
  onVerse?: ((verse: VerseRef, number: HTMLElement) => void) | undefined;
}

const NO_WORDS: WordActions = { onPick: () => {}, onClose: () => {} };

/** The introductions the person has opened, for as long as the app runs. */
const openIntros = new WeakMap<object, Set<string>>();

/**
 * A book's introduction can run to several screens, so it starts closed and verse 1 is in view.
 * It is drawn only once opened, and stays as it was left: coming back to a place further down
 * would otherwise find the page shorter and show other text.
 */
function Intro({
  bookName,
  blocks,
  opts,
}: {
  bookName: string;
  blocks: Block[];
  opts: ViewOptions;
}) {
  const api = useApi();
  const opened = openIntros.get(api) ?? new Set<string>();
  openIntros.set(api, opened);
  const id = `${opts.study?.group ?? ""}/${bookName}`;
  return (
    <section aria-label={`About ${bookName}`} className="mb-6">
      <Collapsible.Root
        lazyMount
        unmountOnExit
        defaultOpen={opened.has(id)}
        onOpenChange={({ open }) => (open ? opened.add(id) : opened.delete(id))}
      >
        <Collapsible.Trigger
          className="ml-btn ml-btn--sm ml-btn--ghost -ml-3"
          // The bar and the page are left to right; so is this control in a Hebrew Bible.
          dir="ltr"
          lang="en"
        >
          <Collapsible.Indicator className="inline-flex data-[state=open]:rotate-90">
            <Icon name="right" size={16} />
          </Collapsible.Indicator>
          About {bookName}
        </Collapsible.Trigger>
        <Collapsible.Content className="mt-2 text-muted">
          {/* The introduction is not a heading: it is shown whole. */}
          <Blocks
            blocks={blocks}
            opts={{ ...opts, settings: { ...opts.settings, headings: true } }}
          />
        </Collapsible.Content>
      </Collapsible.Root>
    </section>
  );
}

/** The text of one chapter, in the settings the person chose. */
export function ChapterView({
  chapter,
  opts,
  words = NO_WORDS,
}: {
  chapter: Chapter;
  opts: ViewOptions;
  words?: WordActions;
}) {
  const { textSize } = opts.settings;
  const keys = useWordKeys({
    groups: [opts.study?.group ?? ""],
    selected: opts.study?.selected ?? null,
    ...words,
  });
  return (
    // biome-ignore lint/a11y/noStaticElementInteractions: the words inside are buttons; this only hears their clicks and arrow keys (one handler, not one for each word)
    <div
      ref={keys.ref}
      data-group={opts.study?.group ?? ""}
      onClick={keys.onClick}
      onKeyDown={keys.onKeyDown}
      onFocus={keys.onFocus}
    >
      <Scripture
        study={opts.settings.studyMarks}
        grammar={opts.settings.grammarMarks}
        // A mark that is not a button (a word with no data, or Study marks without a panel) does nothing.
        className="[&_span.ml-sw:not([role=button])]:pointer-events-none [&_span.ml-sw:not([role=button])]:cursor-default"
        // The column is set by the screen; the design system's narrower default would leave it ragged.
        style={{
          fontSize: textSize,
          lineHeight: `${Math.round(textSize * 1.68)}px`,
          maxWidth: "none",
        }}
      >
        <div dir={chapter.direction} lang={chapter.language}>
          {chapter.intro.length > 0 ? (
            <Intro
              bookName={chapter.bookName}
              blocks={chapter.intro}
              opts={{
                ...opts,
                direction: chapter.direction,
                marked: null,
                verses: undefined,
                ...(opts.study
                  ? { study: { ...opts.study, scope: `${opts.study.scope}/intro` } }
                  : {}),
              }}
            />
          ) : null}
          <Blocks blocks={chapter.blocks} opts={{ ...opts, direction: chapter.direction }} />
        </div>
      </Scripture>
    </div>
  );
}
