import { Popover } from "@ark-ui/react/popover";
import { useEffect, useRef } from "react";
import { Link } from "react-router-dom";
import { Banner } from "@/components/ds/Banner";
import { IconButton } from "@/components/ds/Button";
import { Dialog } from "@/components/ds/Dialog";
import { shortNumber, type VerseRef } from "@/components/reader/words";
import { PHONE, useMediaQuery } from "@/hooks/media";
import { useBooksOf } from "@/hooks/queries";
import { toIpcError } from "@/ipc/api";
import type { VerseWord, VerseWords } from "@/ipc/types";
import { relatedPath, searchPath } from "@/lib/search";

interface Props {
  verse: VerseRef;
  /** The verse, as `John 3:16`. */
  title: string;
  /** The verse number; the list opens beside it, and gives the focus back to it. */
  anchor: HTMLElement;
  data: VerseWords | undefined;
  error: unknown;
  /** A row was chosen: study that word. */
  onWord: (word: VerseWord, byKeyboard: boolean) => void;
  onClose: () => void;
}

/** The original words of a verse: a popover beside its number, or on a phone a sheet. */
export function VerseWordsPopup(props: Props) {
  const phone = useMediaQuery(PHONE);
  const { anchor, title, onClose } = props;
  if (phone)
    return (
      <Dialog bottom title={title} onClose={onClose} returnTo={anchor}>
        <p className="m-0 mb-2">
          <Link to={relatedPath(props.verse.module, props.verse)} className="ml-btn ml-btn--sm">
            Related verses
          </Link>
        </p>
        <WordList {...props} />
      </Dialog>
    );
  return <Beside {...props} />;
}

function Beside(props: Props) {
  const { anchor, title, onClose } = props;
  const content = useRef<HTMLDivElement>(null);
  // The number may stand anywhere on the page, so the list is kept within the window.
  useEffect(() => content.current?.focus(), []);
  const close = () => {
    anchor.focus();
    onClose();
  };
  return (
    <Popover.Root
      open
      onOpenChange={(e) => {
        if (!e.open) close();
      }}
      autoFocus={false}
      positioning={{
        placement: "bottom-start",
        getAnchorRect: () => anchor.getBoundingClientRect(),
      }}
    >
      <Popover.Positioner>
        <Popover.Content
          ref={content}
          tabIndex={-1}
          className="ml-card ml-card--raised ml-verse-words"
        >
          <div className="flex items-center justify-between gap-3">
            <Popover.Title className="font-bold">Words in {title}</Popover.Title>
            <IconButton icon="x" label="Close" onClick={close} />
          </div>
          <WordList {...props} />
        </Popover.Content>
      </Popover.Positioner>
    </Popover.Root>
  );
}

/** The counts that are not there: still being made, or not known for this verse. */
const missing = (building: boolean) => (building ? "…" : "–");

function WordList({ verse, data, error, onWord }: Props) {
  const [books] = useBooksOf([verse.module]);
  const book = books?.find((b) => b.osis === verse.book)?.name ?? verse.book;
  if (!data) {
    if (error)
      return (
        <Banner tone="danger" title="Could not list the words">
          {toIpcError(error).message}
        </Banner>
      );
    return (
      <p className="muted" role="status">
        Loading…
      </p>
    );
  }
  const building = data.state === "building";
  const count = (number: string, found: number | undefined, scope: string, within: string) =>
    found === undefined ? (
      <span className="muted">{missing(building)}</span>
    ) : (
      <Link
        to={searchPath({ q: shortNumber(number), mode: "strongs", in: verse.module, scope })}
        aria-label={`${found.toLocaleString("en")} verses ${within} with ${shortNumber(number)}`}
      >
        {found.toLocaleString("en")}×
      </Link>
    );
  return (
    <>
      <table className="ml-verse-words__table">
        <thead>
          <tr>
            <th scope="col">Word</th>
            <th scope="col">In {book}</th>
            <th scope="col">In the Bible</th>
          </tr>
        </thead>
        <tbody>
          {data.words.map((w) => (
            <tr key={w.number}>
              <td>
                <button
                  type="button"
                  className="ml-verse-words__row"
                  onClick={(e) => onWord(w, e.detail === 0)}
                >
                  <b>{w.gloss ?? shortNumber(w.number)}</b>{" "}
                  <span className="muted">{w.transliteration}</span>{" "}
                  <span className="ml-verse-words__original">{w.headword}</span>
                </button>
              </td>
              <td>{count(w.number, w.inBook, verse.book, `in ${book}`)}</td>
              <td>{count(w.number, w.inBible, "", "in the Bible")}</td>
            </tr>
          ))}
        </tbody>
      </table>
      <p className="muted" role="status" style={{ fontSize: 12.5, marginTop: 10 }}>
        {data.failed
          ? `No counts: the search index could not be built. ${data.failed}`
          : building
            ? "The counts appear when the search index is built."
            : "Counts are verses."}
      </p>
    </>
  );
}
