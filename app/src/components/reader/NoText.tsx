import { Button } from "@/components/ds/Button";
import { EmptyState } from "@/components/ds/EmptyState";
import type { BookInfo, Place } from "@/ipc/types";

/**
 * The version being read has nothing for this place. It says so calmly and offers two ways on:
 * the first book the version does have, or another version.
 */
export function NoText({
  module,
  title,
  book,
  books,
  onGo,
  onVersion,
}: {
  module: string;
  title: string;
  /** The book being asked for; it is not offered as the way out. */
  book: string;
  books: readonly BookInfo[] | undefined;
  onGo: (to: Place) => void;
  onVersion: () => void;
}) {
  const first = books?.find((b) => b.hasText);
  return (
    <EmptyState
      icon="read"
      title={`${module} has no text for ${title}`}
      actions={
        <>
          {first && first.osis !== book ? (
            <Button onClick={() => onGo({ book: first.osis, chapter: 1 })}>
              Go to {first.name}
            </Button>
          ) : null}
          <Button variant="secondary" onClick={onVersion}>
            Change version
          </Button>
        </>
      }
    >
      Another chapter or another version may have it.
    </EmptyState>
  );
}
