import { useQuery } from "@tanstack/react-query";
import {
  type FormEvent,
  type ReactNode,
  type RefObject,
  useEffect,
  useId,
  useRef,
  useState,
} from "react";
import { Link } from "react-router-dom";
import { Dialog } from "@/components/ds/Dialog";
import { Icon } from "@/components/ds/Icon";
import { SegmentedControl } from "@/components/ds/SegmentedControl";
import { PHONE, useMediaQuery } from "@/hooks/media";
import { keys, useBooks } from "@/hooks/queries";
import { toIpcError } from "@/ipc/api";
import { useApi } from "@/ipc/context";
import type { BookInfo, BookTestament, Place } from "@/ipc/types";
import { searchPath } from "@/lib/search";
import { cn } from "@/lib/utils";

/** How long to wait after typing before asking what was typed means. */
const TYPING_MS = 200;

export function formatPlace(name: string, place: Place): string {
  let text = `${name} ${place.chapter}`;
  if (place.verse) {
    text += `:${place.verse}`;
    if (place.verseEnd && place.verseEnd > place.verse) text += `-${place.verseEnd}`;
  }
  return text;
}

/** What the typed text means: a place, an error message, or nothing yet. */
type Reading = { kind: "place"; place: Place; text: string } | { kind: "error"; message: string };

function Tile({
  on,
  label,
  wide,
  onClick,
  children,
}: {
  on: boolean;
  label?: string;
  wide?: boolean;
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <button
      type="button"
      aria-pressed={on}
      aria-label={label}
      onClick={onClick}
      className={cn(
        "inline-flex min-h-11 min-w-0 cursor-pointer sm:min-w-11 items-center rounded-[var(--radius-md)] border px-1.5 text-[15px] leading-[22px] text-ink hover:bg-[var(--brand-tint)]",
        wide ? "justify-start px-3.5" : "justify-center",
        on
          ? "border-[var(--brand)] bg-[var(--brand-tint)] font-bold text-[var(--brand-strong)] shadow-[inset_0_-3px_0_var(--saffron)]"
          : wide
            ? "border-transparent bg-transparent font-medium"
            : "border-[var(--hairline)] bg-[var(--surface-raised)] font-medium",
      )}
    >
      {children}
    </button>
  );
}

/**
 * Where to go: type a reference and see how it reads, or pick a book, a chapter and a verse. The
 * two follow each other, so the field always says what the lists show.
 */
export function NavigateDialog({
  module,
  current,
  onGo,
  onClose,
}: {
  module: string;
  current: Place;
  onGo: (place: Place) => void;
  onClose: () => void;
}) {
  const books = useBooks(module);
  const phone = useMediaQuery(PHONE);
  return (
    <Dialog title="Go to passage" onClose={onClose} wide={!phone} sheet={phone}>
      {books.isError ? (
        <p role="alert">{toIpcError(books.error).message}</p>
      ) : books.data ? (
        <NavigateForm
          module={module}
          current={current}
          all={books.data.filter((b) => b.hasText)}
          phone={phone}
          onGo={onGo}
        />
      ) : (
        <p className="text-muted" role="status" style={{ padding: phone ? 20 : 0 }}>
          Loading the books…
        </p>
      )}
    </Dialog>
  );
}

function NavigateForm({
  module,
  current,
  all,
  phone,
  onGo,
}: {
  module: string;
  current: Place;
  all: BookInfo[];
  /** A phone: the dialog is the whole window, the lists are boxes and the button sits at the foot. */
  phone: boolean;
  onGo: (place: Place) => void;
}) {
  const api = useApi();
  const inputId = useId();
  const noteId = useId();
  const nameOf = (osis: string) => all.find((b) => b.osis === osis)?.name ?? osis;

  const [text, setText] = useState(() => formatPlace(nameOf(current.book), current));
  const [reading, setReading] = useState<Reading>({
    kind: "place",
    place: current,
    text: formatPlace(nameOf(current.book), current),
  });
  const [view, setView] = useState<BookTestament | null>(null);
  const [busy, setBusy] = useState(false);
  const lastPlace = useRef<Place>(current);
  const skip = useRef<string | null>(null); // text set by a list: no need to ask what it means
  const field = useRef<HTMLInputElement>(null);

  if (reading.kind === "place") lastPlace.current = reading.place;
  const place = lastPlace.current;
  const book: BookInfo | undefined = all.find((b) => b.osis === place.book);
  const testament = view ?? book?.testament ?? "nt";

  // Typing: after a pause, ask what it means.
  useEffect(() => {
    if (skip.current === text) return;
    if (!text.trim()) return;
    // An answer that comes after the text has changed must not undo what was chosen since.
    let stale = false;
    const timer = setTimeout(async () => {
      try {
        const place = await api.resolveReference(module, text);
        if (stale) return;
        setReading({ kind: "place", place, text });
        setView(null);
      } catch (e) {
        if (!stale) setReading({ kind: "error", message: toIpcError(e).message });
      }
    }, TYPING_MS);
    return () => {
      stale = true;
      clearTimeout(timer);
    };
  }, [text, api, module]);

  // The cursor starts in the field, with what is there selected so typing replaces it.
  useEffect(() => field.current?.focus(), []);

  const choose = (next: Place, shown: string) => {
    skip.current = shown;
    setText(shown);
    setReading({ kind: "place", place: next, text: shown });
  };

  async function submit(e: FormEvent) {
    e.preventDefault();
    if (!text.trim()) return;
    if (reading.kind === "place" && reading.text === text) return onGo(reading.place);
    setBusy(true);
    try {
      onGo(await api.resolveReference(module, text));
    } catch (err) {
      setReading({ kind: "error", message: toIpcError(err).message });
      setBusy(false);
    }
  }

  const inTestament = all.filter((b) => b.testament === testament);
  const chapters = book?.chapters ?? 0;
  const verses = book?.verses[place.chapter - 1] ?? 0;
  const name = book?.name ?? place.book;
  const typedNothing = !text.trim();
  const error = reading.kind === "error" && !typedNothing ? reading.message : null;

  const chips = <RecentChips module={module} current={current} nameOf={nameOf} onGo={onGo} />;

  const go = (
    <button
      type="submit"
      className={cn("ml-btn ml-btn--primary", phone ? "w-full justify-center" : "ml-auto")}
      disabled={busy || typedNothing || error !== null || reading.kind !== "place"}
    >
      Go to {formatPlace(name, place)}
      <Icon name="right" size={18} />
    </button>
  );

  return (
    <form onSubmit={submit} className={phone ? "flex min-h-0 flex-1 flex-col" : undefined}>
      <div className={phone ? "min-h-0 flex-1 overflow-y-auto px-5 pt-2 pb-4" : undefined}>
        <div
          className={cn(
            "ml-field focus-within:border-[var(--brand)] focus-within:shadow-[0_0_0_3px_var(--surface-sunken)]",
            error && "ml-field--error",
          )}
          style={{ margin: "8px 0 6px" }}
        >
          <Icon name="search" size={20} />
          <label htmlFor={inputId} className="sr-only">
            Reference
          </label>
          <input
            id={inputId}
            value={text}
            ref={field}
            autoComplete="off"
            spellCheck={false}
            aria-invalid={error ? true : undefined}
            aria-describedby={noteId}
            onFocus={(e) => e.currentTarget.select()}
            onChange={(e) => {
              skip.current = null;
              setText(e.target.value);
            }}
          />
          <kbd className="shrink-0 rounded-[var(--radius-sm)] border border-[var(--control-border)] border-b-2 bg-[var(--surface-raised)] px-1.5 font-(family-name:--font-sans) text-[12px] leading-[18px] font-semibold text-muted">
            Enter
          </kbd>
        </div>
        <p
          id={noteId}
          aria-live="polite"
          className={cn("text-[13.5px]", error ? "text-[var(--danger)]" : "text-muted")}
          style={{ marginBottom: phone ? 14 : 18 }}
        >
          <Hint
            search={searchPath({ q: text.trim(), in: module })}
            error={error}
            typedNothing={typedNothing}
            reads={reading.kind === "place" && reading.text === text ? reading.place : null}
            name={name}
            phone={phone}
          />
        </p>

        {phone ? chips : null}

        <div className="grid grid-cols-1 gap-5 sm:grid-cols-[minmax(0,1.15fr)_minmax(0,1fr)_minmax(0,1.15fr)]">
          <BookSection
            books={inTestament}
            testament={testament}
            current={place.book}
            phone={phone}
            onTestament={setView}
            onPick={(b) => choose({ book: b.osis, chapter: 1 }, b.name)}
          />

          <NumberGrid
            heading="Chapter"
            count={chapters}
            current={place.chapter}
            phone={phone}
            labelOf={(n) => `Chapter ${n}`}
            onPick={(n) => choose({ book: place.book, chapter: n }, `${name} ${n}`)}
          />
          <NumberGrid
            heading="Verse"
            count={verses}
            current={place.verse}
            phone={phone}
            labelOf={(n) => `Verse ${n}`}
            onPick={(n) =>
              choose(
                { book: place.book, chapter: place.chapter, verse: n },
                `${name} ${place.chapter}:${n}`,
              )
            }
          />
        </div>

        {phone ? null : (
          <div className="mt-5 flex items-center gap-4 border-t border-t-[var(--hairline)] pt-4">
            {chips}
            {go}
          </div>
        )}
      </div>
      {phone ? (
        <div className="border-t border-t-[var(--hairline)] bg-[var(--surface-raised)] px-5 py-3.5">
          {go}
        </div>
      ) : null}
    </form>
  );
}

/** How many recent places the dialog offers. */
const RECENT_SHOWN = 3;

/** The places visited last, without the one on show. */
function RecentChips({
  module,
  current,
  nameOf,
  onGo,
}: {
  module: string;
  current: Place;
  nameOf: (osis: string) => string;
  onGo: (place: Place) => void;
}) {
  const api = useApi();
  const recent = useQuery({
    queryKey: [...keys.recent, module],
    queryFn: () => api.recentPlaces(module),
  });
  const places = (recent.data ?? [])
    .filter((p) => p.book !== current.book || p.chapter !== current.chapter)
    .slice(0, RECENT_SHOWN);
  if (places.length === 0) return null;
  return (
    <section aria-label="Recent" className="flex min-w-0 flex-wrap items-center gap-2 max-sm:mb-4">
      <span className="label">Recent</span>
      {places.map((p) => (
        <button
          key={`${p.book}.${p.chapter}`}
          type="button"
          className="ml-chip ml-chip--action"
          onClick={() => onGo(p)}
        >
          {formatPlace(nameOf(p.book), p)}
        </button>
      ))}
    </section>
  );
}

/**
 * Keeps the chosen tile of a scrolling list in view, so a long list opens at the place and not at
 * the top. A tile already in view stays where it is.
 */
function useChosenInView(list: RefObject<HTMLDivElement | null>, chosen: unknown, gap: number) {
  // biome-ignore lint/correctness/useExhaustiveDependencies: runs when the choice changes
  useEffect(() => {
    const box = list.current;
    const tile = box?.querySelector<HTMLElement>('[aria-pressed="true"]');
    if (!box || !tile) return;
    const b = box.getBoundingClientRect();
    const t = tile.getBoundingClientRect();
    if (t.top >= b.top && t.bottom <= b.bottom) return;
    // Leave the row above in view, so that the place has something around it.
    const padding = Number.parseFloat(getComputedStyle(box).paddingTop) || 0;
    box.scrollTop += t.top - b.top - (t.height + gap + padding);
  }, [list, chosen, gap]);
}

/** The books of one testament, with the switch between the two. */
function BookSection({
  books,
  testament,
  current,
  phone,
  onTestament,
  onPick,
}: {
  books: BookInfo[];
  testament: BookTestament;
  current: string;
  phone: boolean;
  onTestament: (testament: BookTestament) => void;
  onPick: (book: BookInfo) => void;
}) {
  const list = useRef<HTMLDivElement>(null);
  useChosenInView(list, `${testament}/${current}`, 2);
  return (
    <section aria-label="Books">
      {phone ? (
        <p className="label" style={{ marginBottom: 8 }}>
          Book
        </p>
      ) : null}
      <SegmentedControl
        className="mb-2.5"
        fill={phone}
        label="Testament"
        options={[
          { value: "ot", label: "Old Testament" },
          { value: "nt", label: "New Testament" },
        ]}
        value={testament}
        onChange={onTestament}
      />
      <div
        ref={list}
        className={cn(
          "flex flex-col gap-0.5 overflow-y-auto",
          phone
            ? "max-h-[190px] rounded-[var(--radius-md)] border border-[var(--hairline)] bg-[var(--surface-raised)] p-1"
            : "max-h-[360px] pr-1",
        )}
      >
        {books.map((b) => (
          <Tile key={b.osis} wide on={b.osis === current} onClick={() => onPick(b)}>
            {b.name}
          </Tile>
        ))}
      </div>
    </section>
  );
}

/** The line under the field: what the text means, what is wrong with it, or what to do. */
function Hint({
  search,
  error,
  typedNothing,
  reads,
  name,
  phone,
}: {
  /** Where the typed text is searched for, when it is not a reference. */
  search: string;
  error: string | null;
  typedNothing: boolean;
  reads: Place | null;
  name: string;
  phone: boolean;
}) {
  if (error)
    return (
      <>
        {error}{" "}
        <Link to={search} className="underline">
          Search for it instead
        </Link>
      </>
    );
  if (typedNothing) return "Type a reference, or choose from the lists.";
  if (!reads) return "Reading what you typed…";
  return (
    <>
      Reads as <b className="text-ink">{formatPlace(name, reads)}</b>
      {phone ? null : ". Try “jn 3:16-18” or “1 cor 13”."}
    </>
  );
}

/** The chapter or the verse numbers of the chosen book, as tiles to tap. */
function NumberGrid({
  heading,
  count,
  current,
  phone,
  labelOf,
  onPick,
}: {
  heading: string;
  count: number;
  current: number | undefined;
  phone: boolean;
  labelOf: (n: number) => string;
  onPick: (n: number) => void;
}) {
  const list = useRef<HTMLDivElement>(null);
  useChosenInView(list, `${count}/${current}`, 8);
  return (
    <section aria-label={`${heading}s`}>
      <p className="label" style={{ marginBottom: phone ? 8 : 10 }}>
        {heading}
      </p>
      <div
        ref={list}
        className={cn(
          "grid gap-2 overflow-y-auto",
          phone
            ? "max-h-[136px] grid-cols-6 rounded-[var(--radius-md)] border border-[var(--hairline)] bg-[var(--surface-raised)] p-1.5"
            : "max-h-[360px] grid-cols-[repeat(auto-fill,minmax(48px,1fr))] p-0.5",
        )}
      >
        {Array.from({ length: count }, (_, i) => i + 1).map((n) => (
          <Tile key={n} label={labelOf(n)} on={n === current} onClick={() => onPick(n)}>
            {n}
          </Tile>
        ))}
      </div>
    </section>
  );
}
