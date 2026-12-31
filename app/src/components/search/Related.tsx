import { Tabs } from "@ark-ui/react/tabs";
import { useRef } from "react";
import { Link, useSearchParams } from "react-router-dom";
import { Banner } from "@/components/ds/Banner";
import { Button } from "@/components/ds/Button";
import { EmptyState } from "@/components/ds/EmptyState";
import { Progress } from "@/components/ds/Progress";
import { Results } from "@/components/search/Results";
import { useRemember } from "@/hooks/lastSearch";
import { useBooksOf, useModules } from "@/hooks/queries";
import { useFollowIndexes, useRelatedVerses, useVerseWords } from "@/hooks/search";
import { type RelatedBy, toIpcError } from "@/ipc/api";
import { useApi } from "@/ipc/context";
import type { ModuleSummary } from "@/ipc/types";

/** `John.3.16` as a place. */
function placeOf(verse: string) {
  const [book = "", chapter, number] = verse.split(".");
  return { book, chapter: Number(chapter), verse: Number(number) };
}

/** The Search screen showing the verses related to one, as its address says. */
export function Related() {
  const [params, setParams] = useSearchParams();
  const modules = useModules();
  const id = params.get("in") ?? "";
  const place = placeOf(params.get("related") ?? "");
  const by: RelatedBy = params.get("by") === "vocabulary" ? "vocabulary" : "meaning";
  const [books] = useBooksOf([id]);
  const bible = modules.data?.find((m) => m.id === id);
  const name = books?.find((b) => b.osis === place.book)?.name ?? place.book;
  const title = `${name} ${place.chapter}:${place.verse}`;
  // Only a verse with Strong's numbers has vocabulary to share.
  const words = useVerseWords({ module: id, ...place });
  useFollowIndexes();
  const bar = useRef<HTMLDivElement>(null);
  // A "Try again" button goes while its retry runs, and would drop the focus: to the chosen tab.
  const toTab = () =>
    bar.current?.querySelector<HTMLElement>('[role="tab"][aria-selected="true"]')?.focus();
  const tabs: { value: RelatedBy; label: string }[] = [{ value: "meaning", label: "Meaning" }];
  if (by === "vocabulary" || words.data?.words.length)
    tabs.push({ value: "vocabulary", label: "Vocabulary" });
  return (
    <div className="page">
      <h1 className="page__title">Verses related to {title}</h1>
      <Tabs.Root
        value={by}
        onValueChange={(d) =>
          setParams(
            (now) => {
              const next = new URLSearchParams(now);
              next.set("by", d.value);
              return next;
            },
            { replace: true },
          )
        }
        lazyMount
        unmountOnExit
      >
        <Tabs.List ref={bar} className="ml-tabs" aria-label="Related by">
          {tabs.map((t) => (
            <Tabs.Trigger key={t.value} value={t.value} className="ml-tabs__tab">
              {t.label}
            </Tabs.Trigger>
          ))}
        </Tabs.List>
        {words.isError && !words.data && by === "meaning" ? (
          <p className="muted" style={{ fontSize: 13, marginTop: 10 }}>
            Vocabulary is not available: {toIpcError(words.error).message}{" "}
            <Button
              onClick={() => {
                toTab();
                void words.refetch();
              }}
            >
              Try again
            </Button>
          </p>
        ) : null}
        <Tabs.Content value={by} style={{ paddingTop: 16 }}>
          {bible ? (
            <List bible={bible} place={place} by={by} title={title} onRetry={toTab} />
          ) : modules.data ? (
            <EmptyState icon="library" title={`${id} is not installed`}>
              Add it in the{" "}
              <Link to="/library" className="underline">
                Library
              </Link>
              .
            </EmptyState>
          ) : null}
        </Tabs.Content>
      </Tabs.Root>
    </div>
  );
}

function List({
  bible,
  place,
  by,
  title,
  onRetry,
}: {
  onRetry: () => void;
  bible: ModuleSummary;
  place: ReturnType<typeof placeOf>;
  by: RelatedBy;
  title: string;
}) {
  const api = useApi();
  const related = useRelatedVerses(bible.id, place, by);
  useRemember(!!related.data && related.data.building.length === 0, true);
  if (related.isError) {
    const error = toIpcError(related.error);
    return (
      <Banner tone="danger" title="Could not find related verses">
        {error.message}
        {error.code === "index_failed" ? (
          <Button
            className="mt-2 block"
            onClick={() => {
              onRetry();
              void api.ensureIndex(bible.id).then(() => related.refetch());
            }}
          >
            Try again
          </Button>
        ) : null}
      </Banner>
    );
  }
  const results = related.data;
  if (!results)
    return (
      <p className="muted" role="status">
        Loading…
      </p>
    );
  const [building] = results.building;
  if (building) {
    const { done, total } = building.progress;
    return (
      <Progress
        label={`Building the search index for the ${bible.id}…`}
        {...(total > 0 ? { value: (done / total) * 100 } : {})}
      />
    );
  }
  if (results.hits.length === 0)
    return <EmptyState icon="search" title={results.scopeNote ?? "No related verses"} />;
  return (
    <>
      <p className="muted" role="status" style={{ marginBottom: 12 }}>
        {by === "meaning"
          ? `Verses close in meaning to ${title}, in Bible order. ${bible.id}.`
          : `Verses that share the less common words of ${title}, most relevant first. ${bible.id}.`}
      </p>
      <Results hits={results.hits} bibles={[bible]} pages={null} />
      <p className="muted" style={{ fontSize: 13, marginTop: 14 }}>
        Up to {by === "meaning" ? 100 : 50} verses.
      </p>
    </>
  );
}
