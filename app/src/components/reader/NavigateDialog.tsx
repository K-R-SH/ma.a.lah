import { type FormEvent, type ReactNode, useEffect, useId, useRef, useState } from "react";
import { Dialog } from "@/components/ds/Dialog";
import { Icon } from "@/components/ds/Icon";
import { SegmentedControl } from "@/components/ds/SegmentedControl";
import { useBooks } from "@/hooks/queries";
import { toIpcError } from "@/ipc/api";
import { useApi } from "@/ipc/context";
import type { BookInfo, BookTestament, Place } from "@/ipc/types";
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
        "inline-flex min-h-11 min-w-11 cursor-pointer items-center rounded-[var(--radius-md)] border px-1.5 text-[15px] leading-[22px] text-ink hover:bg-[var(--brand-tint)]",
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
  return (
    <Dialog title="Go to passage" onClose={onClose} wide>
      {books.isError ? (
        <p role="alert">{toIpcError(books.error).message}</p>
      ) : books.data ? (
        <NavigateForm
          module={module}
          current={current}
          all={books.data.filter((b) => b.hasText)}
          onGo={onGo}
        />
      ) : (
        <p className="text-muted" role="status">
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
  onGo,
}: {
  module: string;
  current: Place;
  all: BookInfo[];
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
    const timer = setTimeout(async () => {
      try {
        setReading({ kind: "place", place: await api.resolveReference(module, text), text });
        setView(null);
      } catch (e) {
        setReading({ kind: "error", message: toIpcError(e).message });
      }
    }, TYPING_MS);
    return () => clearTimeout(timer);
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

  return (
    <form onSubmit={submit}>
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
        <span className="ml-chip ml-chip--muted" aria-hidden="true">
          Enter
        </span>
      </div>
      <p
        id={noteId}
        aria-live="polite"
        className={cn("text-[13.5px]", error ? "text-[var(--danger)]" : "text-muted")}
        style={{ marginBottom: 18 }}
      >
        {error ? (
          error
        ) : typedNothing ? (
          "Type a reference, or choose from the lists."
        ) : reading.kind === "place" && reading.text === text ? (
          <>
            Reads as <b className="text-ink">{formatPlace(name, reading.place)}</b>. Try “jn
            3:16-18” or “1 cor 13”.
          </>
        ) : (
          "Reading what you typed…"
        )}
      </p>

      <div className="grid grid-cols-1 gap-5 sm:grid-cols-[minmax(0,1.15fr)_minmax(0,1fr)_minmax(0,1.15fr)]">
        <section aria-label="Books">
          <SegmentedControl
            className="mb-2.5"
            label="Testament"
            options={[
              { value: "ot", label: "Old Testament" },
              { value: "nt", label: "New Testament" },
            ]}
            value={testament}
            onChange={setView}
          />
          <div className="flex max-h-[200px] flex-col gap-0.5 overflow-y-auto pr-1 sm:max-h-[360px]">
            {inTestament.map((b) => (
              <Tile
                key={b.osis}
                wide
                on={b.osis === place.book}
                onClick={() => choose({ book: b.osis, chapter: 1 }, b.name)}
              >
                {b.name}
              </Tile>
            ))}
          </div>
        </section>

        <section aria-label="Chapters">
          <p className="label" style={{ marginBottom: 10 }}>
            Chapter
          </p>
          <div className="grid max-h-[360px] grid-cols-[repeat(auto-fill,minmax(48px,1fr))] gap-2 overflow-y-auto p-0.5">
            {Array.from({ length: chapters }, (_, i) => i + 1).map((n) => (
              <Tile
                key={n}
                label={`Chapter ${n}`}
                on={n === place.chapter}
                onClick={() => choose({ book: place.book, chapter: n }, `${name} ${n}`)}
              >
                {n}
              </Tile>
            ))}
          </div>
        </section>

        <section aria-label="Verses">
          <p className="label" style={{ marginBottom: 10 }}>
            Verse
          </p>
          <div className="grid max-h-[360px] grid-cols-[repeat(auto-fill,minmax(48px,1fr))] gap-2 overflow-y-auto p-0.5">
            {Array.from({ length: verses }, (_, i) => i + 1).map((n) => (
              <Tile
                key={n}
                label={`Verse ${n}`}
                on={n === place.verse}
                onClick={() =>
                  choose(
                    { book: place.book, chapter: place.chapter, verse: n },
                    `${name} ${place.chapter}:${n}`,
                  )
                }
              >
                {n}
              </Tile>
            ))}
          </div>
        </section>
      </div>

      <div className="mt-5 flex items-center justify-end border-t border-t-[var(--hairline)] pt-4">
        <button
          type="submit"
          className="ml-btn ml-btn--primary"
          disabled={busy || typedNothing || error !== null || reading.kind !== "place"}
        >
          Go to {formatPlace(name, place)}
          <Icon name="right" size={18} />
        </button>
      </div>
    </form>
  );
}
