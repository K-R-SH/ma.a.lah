import { type FormEvent, useState } from "react";
import { Button } from "@/components/ds/Button";
import { Dialog } from "@/components/ds/Dialog";
import { SelectField, TextField } from "@/components/ds/Field";
import { SegmentedControl } from "@/components/ds/SegmentedControl";
import { useBooks } from "@/hooks/queries";
import { toIpcError } from "@/ipc/api";
import { useApi } from "@/ipc/context";
import type { BookInfo, BookTestament, Place } from "@/ipc/types";

const FORM = "navigate-form";

/** Where to go: a typed reference, or a book, chapter and verse chosen from lists. */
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
  const api = useApi();
  const books = useBooks(module);
  const all = books.data?.filter((b) => b.hasText) ?? [];
  const here = all.find((b) => b.osis === current.book);

  const [text, setText] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [testament, setTestament] = useState<BookTestament | null>(null);
  const [book, setBook] = useState<string | null>(null);
  const [chapter, setChapter] = useState<number | null>(null);
  const [verse, setVerse] = useState(0);

  const shownTestament = testament ?? here?.testament ?? "nt";
  const inTestament = all.filter((b) => b.testament === shownTestament);
  const chosen: BookInfo | undefined =
    inTestament.find((b) => b.osis === (book ?? current.book)) ?? inTestament[0];
  const chapterNo = Math.min(chapter ?? current.chapter, chosen?.chapters ?? 1);
  const verses = chosen?.verses[chapterNo - 1] ?? 0;

  // Choosing from a list replaces whatever was typed.
  const picked = () => {
    setText("");
    setError(null);
  };

  async function submit(e: FormEvent) {
    e.preventDefault();
    setError(null);
    if (text.trim()) {
      setBusy(true);
      try {
        onGo(await api.resolveReference(module, text));
      } catch (err) {
        setError(toIpcError(err).message);
        setBusy(false);
      }
    } else if (chosen) {
      onGo(
        verse > 0 && verse <= verses
          ? { book: chosen.osis, chapter: chapterNo, verse }
          : { book: chosen.osis, chapter: chapterNo },
      );
    }
  }

  return (
    <Dialog
      title="Go to a passage"
      onClose={onClose}
      actions={
        <>
          <Button onClick={onClose}>Cancel</Button>
          <Button variant="primary" type="submit" form={FORM} disabled={busy}>
            Go
          </Button>
        </>
      }
    >
      <form id={FORM} onSubmit={submit} className="flex flex-col gap-4">
        <TextField
          label="Reference"
          hint="For example John 3:16, Jn 3 or Ps 23"
          error={error}
          value={text}
          autoFocus
          autoComplete="off"
          spellCheck={false}
          onChange={(e) => {
            setText(e.target.value);
            setError(null);
          }}
        />
        <fieldset className="m-0 flex flex-col gap-3 border-0 p-0">
          <legend className="ml-field-label mb-2 p-0">Or choose</legend>
          {books.isPending ? (
            <p className="text-muted">Loading the books…</p>
          ) : (
            <>
              <SegmentedControl
                label="Testament"
                options={[
                  { value: "ot", label: "Old Testament" },
                  { value: "nt", label: "New Testament" },
                ]}
                value={shownTestament}
                onChange={(t) => {
                  picked();
                  setTestament(t);
                  setBook(all.find((b) => b.testament === t)?.osis ?? null);
                  setChapter(1);
                  setVerse(0);
                }}
              />
              <SelectField
                label="Book"
                value={chosen?.osis ?? ""}
                onChange={(e) => {
                  picked();
                  setBook(e.target.value);
                  setChapter(1);
                  setVerse(0);
                }}
              >
                {inTestament.map((b) => (
                  <option key={b.osis} value={b.osis}>
                    {b.name}
                  </option>
                ))}
              </SelectField>
              <div className="grid grid-cols-[1fr_2fr] gap-3">
                <SelectField
                  label="Chapter"
                  value={chapterNo}
                  onChange={(e) => {
                    picked();
                    setChapter(Number(e.target.value));
                    setVerse(0);
                  }}
                >
                  {Array.from({ length: chosen?.chapters ?? 0 }, (_, i) => i + 1).map((n) => (
                    <option key={n} value={n}>
                      {n}
                    </option>
                  ))}
                </SelectField>
                <SelectField
                  label="Verse"
                  value={verse}
                  onChange={(e) => {
                    picked();
                    setVerse(Number(e.target.value));
                  }}
                >
                  <option value={0}>Whole chapter</option>
                  {Array.from({ length: verses }, (_, i) => i + 1).map((n) => (
                    <option key={n} value={n}>
                      {n}
                    </option>
                  ))}
                </SelectField>
              </div>
            </>
          )}
        </fieldset>
      </form>
    </Dialog>
  );
}
