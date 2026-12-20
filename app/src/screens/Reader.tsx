import { EmptyState } from "@/components/ds/EmptyState";

/** An empty frame. `add-reading-and-navigation` puts the chapter, the passage name and the arrows here. */
export function Reader() {
  return (
    <div className="page">
      <h1 className="page__title">Read</h1>
      <EmptyState icon="read" title="Nothing to read yet">
        Chapters will appear here once reading is added to the app.
      </EmptyState>
    </div>
  );
}
