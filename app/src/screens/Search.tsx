import { type ReactNode, useEffect, useRef, useState } from "react";
import { Link, useSearchParams } from "react-router-dom";
import { Banner } from "@/components/ds/Banner";
import { Button } from "@/components/ds/Button";
import { EmptyState } from "@/components/ds/EmptyState";
import { Progress } from "@/components/ds/Progress";
import { SegmentedControl } from "@/components/ds/SegmentedControl";
import { Select } from "@/components/ds/Select";
import { Switch } from "@/components/ds/Switch";
import { formatPlace } from "@/components/reader/NavigateDialog";
import { BibleMenu, BiblePicker, SearchIn } from "@/components/search/Bibles";
import { QueryField, RangeField } from "@/components/search/Controls";
import { Headword, Matches } from "@/components/search/Panels";
import { Related } from "@/components/search/Related";
import { Results } from "@/components/search/Results";
import { type Opened, Subjects } from "@/components/search/Subjects";
import { LANGUAGES, numbersOf, WordAbout, WordField, wordLabel } from "@/components/search/Word";
import { useBringBack, useForget, useRemember } from "@/hooks/lastSearch";
import { PHONE, useMediaQuery } from "@/hooks/media";
import {
  useBooks,
  useBooksOf,
  useModules,
  useReadingState,
  useSettings,
  useUpdateSettings,
} from "@/hooks/queries";
import {
  PAGE,
  useFollowIndexes,
  useIndexStatuses,
  useSearch,
  useSubjects,
  useSuggestions,
  useTypedReference,
  useWord,
} from "@/hooks/search";
import { toIpcError } from "@/ipc/api";
import { useApi } from "@/ipc/context";
import type {
  IndexStatus,
  ModuleSummary,
  Place,
  Scope,
  SearchQuery,
  SearchResults,
  SortOrder,
  WordLanguage,
  WordRow,
} from "@/ipc/types";
import { readPath } from "@/lib/place";
import {
  BOOK_GROUPS,
  inGroup,
  languageCode,
  type Mode,
  parseLanguage,
  parseMode,
  parseScope,
  parseSort,
  searchPath,
  typedNumbers,
} from "@/lib/search";
import { cn } from "@/lib/utils";

/** How many of the first verses the matches by Strong's number are counted in. */
const MATCH_BASIS = 100;

/** Under this width the side column goes above the results. */
const NARROW = "(max-width: 991.98px)";
const PLACEHOLDER: Record<Mode, string> = {
  words: "Words to find",
  phrase: "Words in this order",
  strongs: "A number such as G509 or H430",
  subject: "A subject, such as forgiveness",
  // The word field has its own, by language.
  word: "",
};

type Statuses = Map<string, IndexStatus | undefined>;

/** The related verses of one verse have their own heading and no box to type in. */
export function Search() {
  const [params] = useSearchParams();
  return params.get("related") ? <Related /> : <SearchPage />;
}

function SearchPage() {
  const modules = useModules();
  const reading = useReadingState();
  // Which Bibles match other forms is part of what is asked, so nothing is searched before.
  const settings = useSettings();
  const returning = useBringBack();
  if (returning || modules.isPending || reading.isPending || settings.isPending)
    return (
      <Frame>
        <p className="text-muted" role="status">
          Opening…
        </p>
      </Frame>
    );
  if (modules.isError)
    return (
      <Frame>
        <Banner tone="danger" title="Could not open Search">
          {toIpcError(modules.error).message}
        </Banner>
      </Frame>
    );
  const bibles = modules.data.filter((m) => m.kind === "bible" && !m.needsKey);
  if (bibles.length === 0)
    return (
      <Frame>
        <EmptyState icon="library" title="No Bible installed">
          Add a Bible in the{" "}
          <Link to="/library" className="underline">
            Library
          </Link>{" "}
          to search it.
        </EmptyState>
      </Frame>
    );
  // The versions side by side in Parallel, or else the one being read.
  const { modules: shown = [], parallel = false } = reading.data ?? {};
  return <SearchScreen bibles={bibles} reading={parallel ? shown : shown.slice(0, 1)} />;
}

function Frame({ children }: { children: ReactNode }) {
  return (
    <div className="page">
      <h1 className="page__title">Search</h1>
      {children}
    </div>
  );
}

type Change = {
  q?: string;
  mode?: Mode;
  in?: string;
  scope?: string;
  sort?: SortOrder;
  lang?: string;
  of?: string;
  as?: string | undefined;
};

/** The installed Bibles among `ids`, each once, in that order. */
function installed(bibles: ModuleSummary[], ids: string[]): ModuleSummary[] {
  return [...new Set(ids)].flatMap((id) => bibles.find((b) => b.id === id) ?? []);
}

/** What the address says is searched, and how to change it. */
function useAddress(bibles: ModuleSummary[], reading: string[]) {
  const [params, setParams] = useSearchParams();
  const q = params.get("q") ?? "";
  const asked = parseMode(params.get("mode"));
  // Words that are all Strong's numbers are meant as numbers: no verse holds "G509" as a word.
  const numbers = q.trim().split(/\s+/).length;
  const mode =
    asked === "words" && q.trim() && typedNumbers(q).length === numbers ? "strongs" : asked;
  const scope = params.get("scope") ?? "";
  const sort = parseSort(params.get("sort"));
  const language = parseLanguage(params.get("lang"));
  const of = params.get("of");
  const as = params.get("as");
  let chosen = installed(bibles, params.get("in")?.split(",") ?? []);
  if (chosen.length === 0) chosen = installed(bibles, reading);
  if (chosen.length === 0) chosen = bibles.slice(0, 1);
  // The first stands for them where one Bible is needed: a typed reference, a range.
  const [bible = bibles[0] as ModuleSummary] = chosen;
  const ids = chosen.map((b) => b.id);
  const page = Math.max(1, Math.floor(Number(params.get("page"))) || 1);
  // The open subheading of a subject search and the page of its verses.
  const openEntry = params.has("open") ? Number(params.get("open")) : null;
  const versePage = Math.max(1, Math.floor(Number(params.get("vpage"))) || 1);
  const [text, setText] = useState(q);
  useEffect(() => setText(q), [q]);
  /** The address with some of it changed; every search is a step that Back undoes. */
  const go = (change: Change) => {
    // The mode asked for, not the one a typed number stands for: the next words are words.
    const to = change.mode ?? asked;
    // A word search's `q` is the numbers chosen, not words: neither is carried into the other.
    const carried =
      to === "word" ? (asked === "word" ? q : "") : asked === "word" ? "" : text.trim();
    const chosenWord =
      to === "word" && asked === "word"
        ? { lang: languageCode(language), of: of ?? undefined, as: as ?? undefined }
        : {};
    const next = {
      q: carried,
      mode: asked,
      in: ids.join(","),
      scope,
      sort,
      ...chosenWord,
      ...change,
    };
    // Without a page: a changed search starts at its first one.
    const relevance = next.sort === "relevance" ? next.sort : undefined;
    setParams(searchPath({ ...next, sort: relevance }).split("?")[1] ?? "");
  };
  const turn = (to: number, how?: { replace: boolean }) =>
    setParams((now) => {
      const next = new URLSearchParams(now);
      next.set("page", String(to));
      return next;
    }, how);
  // The lists of a subject search that are shown in full.
  const all = params.get("all")?.split(",") ?? [];
  // Opening is no step for Back, but it is in the address, so Back from the Reader finds it.
  const opened: Opened = {
    id: openEntry,
    page: versePage,
    onOpen: (id) =>
      setParams(
        (now) => {
          const next = new URLSearchParams(now);
          if (id === null) next.delete("open");
          else next.set("open", String(id));
          next.delete("vpage");
          return next;
        },
        { replace: true },
      ),
    onPage: (to) =>
      setParams(
        (now) => {
          const next = new URLSearchParams(now);
          next.set("vpage", String(to));
          return next;
        },
        { replace: true },
      ),
    all: new Set(all),
    onAll: (list) =>
      setParams(
        (now) => {
          const next = new URLSearchParams(now);
          next.set("all", [...all, list].join(","));
          return next;
        },
        { replace: true },
      ),
  };
  /** Searches every form of a word. */
  const search = (row: WordRow, lang: WordLanguage) =>
    go({
      mode: "word",
      lang: languageCode(lang),
      q: numbersOf(row).join(" "),
      of: row.forms[0]?.number ?? "",
      as: row.shared ? row.forms[0]?.gloss : undefined,
    });
  const word = { language, of, as, search };
  return { q, mode, scope, sort, bible, chosen, ids, page, text, setText, go, turn, opened, word };
}

type Address = ReturnType<typeof useAddress>;

/** What is asked of the verses. A subject search is not a search of them, and is asked for apart. */
function verseQuery(
  { q, mode, scope, sort, ids }: Pick<Address, "q" | "mode" | "scope" | "sort" | "ids">,
  forms: boolean,
): SearchQuery | null {
  if (!q.trim() || mode === "subject") return null;
  const numbered = mode === "strongs" || mode === "word";
  return {
    modules: ids,
    // A word is searched by its numbers, any one of them.
    mode: mode === "word" ? "strongs" : mode,
    text: q,
    scope: parseScope(scope),
    // A number is in a verse or it is not: there is no better match to put first. Nor can the
    // scores of different indexes be compared.
    sort: numbered || ids.length > 1 ? "bible" : sort,
    forms,
    match: mode === "word" ? "any" : "all",
  };
}

/** The results of what the address says, with what to keep on the screen while it is refused. */
function useFound({ q, mode, scope, sort, chosen, ids, page }: Address, phone: boolean) {
  const wordForms = useSettings().data?.wordForms ?? [];
  const stemmable = chosen.filter((b) => b.stemmable).map((b) => b.id);
  const forms = mode === "words" && stemmable.some((id) => wordForms.includes(id));
  const query = verseQuery({ q, mode, scope, sort, ids }, forms);
  const search = useSearch(query, page);
  const first = search.data;
  const error = search.isError ? toIpcError(search.error) : null;
  const ready = !error && first?.state === "ready" ? first : null;
  const now =
    ready && query
      ? {
          bibles: chosen,
          first: ready,
          hits: ready.hits,
          line: countLine(ready, query, chosen, scope, phone, mode === "word"),
        }
      : null;
  // What was found last stays on the screen when the next text cannot be searched.
  const last = useRef<NonNullable<typeof now> | null>(null);
  if (now) last.current = now;
  if (!query) last.current = null;
  // A group has no field to correct, so what another Bible found is not left under its message.
  const typed = !BOOK_GROUPS.some((g) => g.range === scope);
  const refused =
    (error?.code === "invalid_scope" && typed) ||
    error?.code === "bad_strongs_number" ||
    error?.code === "bad_query";
  const retry = () => void search.refetch();
  return { query, first, error, ready, retry, shown: now ?? (refused ? last.current : null) };
}

function SearchScreen({
  bibles,
  reading,
}: {
  bibles: ModuleSummary[];
  /** The versions open, which are searched unless the address names others. */
  reading: string[];
}) {
  const phone = useMediaQuery(PHONE);
  const narrow = useMediaQuery(NARROW);
  const address = useAddress(bibles, reading);
  const { q, mode, scope, ids, text, setText, go, turn } = address;
  useFollowIndexes();
  const statuses = useIndexStatuses(bibles.map((b) => b.id));
  const found = useFound(address, phone);
  const { ready } = found;
  const subjectQuery =
    mode === "subject" && q.trim() ? { modules: ids, text: q, scope: parseScope(scope) } : null;
  const subjects = useSubjects(subjectQuery);
  useRemember(!!ready || !!subjects.data);
  const chosenWord = useWord(
    mode === "word" ? address.word.of : null,
    address.word.as,
    address.bible.id,
  ).data?.word;
  const forget = useForget();
  const api = useApi();
  /** Enter. A build that failed is tried again only when the person asks. */
  const submit = () => {
    if (!text.trim()) forget();
    go({});
    // With several Bibles a failed one is only left out. Asking for a Bible that has its index
    // does nothing.
    const skipped = (subjectQuery ? subjects.data : ready)?.skipped ?? [];
    const left = found.error?.code === "index_failed" ? ids : skipped.map((s) => s.module);
    const retry = subjectQuery ? () => void subjects.refetch() : found.retry;
    if (left.length > 0) void Promise.all(left.map((id) => api.ensureIndex(id))).then(retry);
  };
  const results = useRef<HTMLDivElement>(null);
  const turnTo = (to: number, list = "Results") => {
    turn(to);
    document.getElementById("main")?.scrollTo?.({ top: 0 });
    // By name: the Strong's matches above the results are a list too.
    results.current
      ?.querySelector<HTMLElement>(`ul[aria-label="${list}"]`)
      ?.focus({ preventScroll: true });
  };

  return (
    <div className="page">
      <h1 className="page__title">Search</h1>
      {mode === "word" ? (
        <WordField
          // Another language starts the field afresh.
          key={address.word.language}
          language={address.word.language}
          module={address.bible.id}
          chosen={chosenWord ? wordLabel(chosenWord) : ""}
          searched={`${address.word.of} ${address.word.as}`}
          onChoose={(row) => address.word.search(row, address.word.language)}
          onClear={() => {
            forget();
            go({ q: "", of: "", as: undefined });
          }}
        />
      ) : (
        <QueryField
          value={text}
          placeholder={PLACEHOLDER[mode]}
          onChange={setText}
          onSubmit={submit}
          onClear={() => {
            setText("");
            forget();
            go({ q: "" });
          }}
        />
      )}
      <Toolbar address={address} bibles={bibles} statuses={statuses} phone={phone} />
      {mode === "words" ? (
        // The switch is not in the address, so going to the first page is no step for Back.
        <WordForms bibles={address.chosen} onChange={() => turn(1, { replace: true })} />
      ) : null}
      <div ref={results}>
        {mode === "subject" ? (
          <SubjectBody
            address={address}
            query={subjectQuery}
            subjects={subjects}
            compact={phone}
            onPage={(to) => turnTo(to, "Topics")}
          />
        ) : (
          <VerseBody
            address={address}
            found={found}
            statuses={statuses}
            bibles={bibles}
            phone={phone}
            narrow={narrow}
            onPage={turnTo}
          />
        )}
      </div>
    </div>
  );
}

/** The verse that what was typed names, when it reads as a reference. */
function useReference(module: string, text: string): Place | undefined {
  const place = useTypedReference(module, text).data;
  return text.trim() ? place : undefined;
}

/** The verses found, beside what narrows the search down. */
function VerseBody({
  address,
  found,
  statuses,
  bibles,
  phone,
  narrow,
  onPage,
}: {
  address: Address;
  found: ReturnType<typeof useFound>;
  statuses: Statuses;
  bibles: ModuleSummary[];
  phone: boolean;
  narrow: boolean;
  onPage: (page: number) => void;
}) {
  const { q, mode, bible, ids, page, go } = address;
  const { ready } = found;
  const numbered = mode === "strongs" || mode === "word";
  const reference = useReference(bible.id, numbered ? "" : q);
  const matches =
    ready && ready.strongsMatches.length > 0 ? (
      <Matches
        matches={ready.strongsMatches}
        basis={ready.total > MATCH_BASIS ? MATCH_BASIS : null}
        compact={narrow}
        onSearch={(number) => go({ q: number, mode: "strongs" })}
      />
    ) : null;
  return (
    <div className="mt-4 grid items-start gap-6 min-[992px]:grid-cols-[minmax(0,1fr)_300px]">
      <div className="min-w-0">
        <RelatedAbout address={address} />
        {/* Always on the page, so that a new count is read out. */}
        <div role="status" className={found.shown?.line ? "muted mb-3 text-[14px]" : "sr-only"}>
          {found.shown ? <CountLine line={found.shown.line} /> : null}
        </div>
        <Headwords numbers={mode === "strongs" ? q : ""} />
        {reference ? <GoTo bible={bible} place={reference} phone={phone} /> : null}
        {narrow && matches ? <div className="mb-4">{matches}</div> : null}
        {ready ? <Partly results={ready} /> : null}
        <Notice
          address={address}
          found={found}
          statuses={statuses}
          bibles={bibles}
          offered={!!reference}
        />
        <OfferedWord address={address} none={ready?.total === 0 && !reference} />
        {found.shown && found.shown.hits.length > 0 ? (
          <Results
            hits={found.shown.hits}
            bibles={found.shown.bibles}
            pages={
              found.shown.first.total > PAGE
                ? { total: found.shown.first.total, page, onChange: onPage, compact: phone }
                : null
            }
          />
        ) : null}
      </div>
      {narrow ? null : (
        <aside className="flex flex-col gap-4">
          {matches}
          <SearchIn
            bibles={bibles}
            chosen={ids}
            statuses={statuses}
            onChoose={(next) => go({ in: next.join(",") })}
          />
        </aside>
      )}
    </div>
  );
}

/** What the lexicon calls each number searched. */
function Headwords({ numbers }: { numbers: string }) {
  return typedNumbers(numbers).map((n) => (
    <div key={n} className="mb-3">
      <Headword number={n} />
    </div>
  ));
}

/** The word of the search, its forms and its related words. */
function RelatedAbout({ address: { q, mode, bible, go, word } }: { address: Address }) {
  const api = useApi();
  if (mode !== "word" || !word.of) return null;
  return (
    <WordAbout
      number={word.of}
      gloss={word.as}
      module={bible.id}
      ticked={typedNumbers(q)}
      onTick={(numbers) => go({ q: numbers.join(" ") })}
      onRelated={(number) =>
        void api.getWord(number, null, bible.id).then((found) => {
          if (!found) return;
          // A related word may be of the other language; English lists both.
          const other = found.word.forms[0]?.number.startsWith("G") ? "greek" : "hebrew";
          word.search(found.word, word.language === "english" ? "english" : other);
        })
      }
    />
  );
}

/** When no verse holds a typed word that is a Hebrew or Greek word or a name, the way to it. */
function OfferedWord({
  address: { q, mode, bible, word },
  none,
}: {
  address: Address;
  /** No verse holds what was typed. */
  none: boolean;
}) {
  const text = mode === "words" && none ? q.trim() : "";
  const single = text && !/\s/.test(text) ? text : "";
  const inGreek = useSuggestions(single, "greek", bible.id, 1);
  const inHebrew = useSuggestions(single, "hebrew", bible.id, 1);
  // An answer for the word typed before is not an offer for this one.
  const greek = inGreek.isPlaceholderData ? undefined : inGreek.data;
  const hebrew = inHebrew.isPlaceholderData ? undefined : inHebrew.data;
  const rows = [
    ...(greek?.groups ?? []).map((g) => ({ language: "greek" as const, row: g.rows[0] })),
    ...(hebrew?.groups ?? []).map((g) => ({ language: "hebrew" as const, row: g.rows[0] })),
  ];
  const { language, row } = rows.find((r) => r.row?.exact) ?? {};
  const own = row?.forms[0];
  if (!language || !row || !own) return null;
  return (
    <Button className="mx-auto" onClick={() => word.search(row, language)}>
      Search the {LANGUAGES[language]} word{" "}
      <span lang={language === "greek" ? "grc" : "he"}>{own.original}</span> ({own.gloss})
    </Button>
  );
}

/** The topics and headings of a subject search, or why there are none. */
function SubjectBody({
  address: { q, scope, chosen, bible, page, opened, go },
  query,
  subjects,
  compact,
  onPage,
}: {
  address: Address;
  query: { modules: string[]; text: string; scope: Scope } | null;
  subjects: ReturnType<typeof useSubjects>;
  compact: boolean;
  onPage: (page: number) => void;
}) {
  const error = query && subjects.isError ? toIpcError(subjects.error) : null;
  const found = query && !error ? subjects.data : undefined;
  const topics = found?.topics.length ?? 0;
  const headings = found?.headings.reduce((sum, b) => sum + b.headings.length, 0) ?? 0;
  const line = subjectLine(topics, headings, q.trim(), compact);
  return (
    <div className="mt-4 max-w-[720px]">
      {/* Always on the page, so that a new count is read out. */}
      <div role="status" className={line ? "muted mb-3 text-[14px]" : "sr-only"}>
        <CountLine line={line} />
      </div>
      {!query ? (
        <EmptyState icon="search" title={`Search ${named(chosen, bible.description)}`}>
          Type a subject, such as forgiveness, then press Enter.
        </EmptyState>
      ) : null}
      {error ? <Refused error={error} scope={scope} chosen={chosen} /> : null}
      {query && !error && !found ? (
        <p className="text-muted" role="status">
          Searching…
        </p>
      ) : null}
      {found ? (
        <>
          <Building results={found} />
          <Partly results={{ building: [], skipped: found.skipped }} />
          {found.scopeNote ? (
            <EmptyState icon="search" title={found.scopeNote}>
              Choose another part of the Bible, or another Bible.
            </EmptyState>
          ) : null}
          {topics + headings === 0 && found.building.length === 0 && !found.scopeNote ? (
            <EmptyState icon="search" title="Nothing found">
              No topic or heading has “{q.trim()}”{where(scope)}.
            </EmptyState>
          ) : null}
          <Subjects
            key={`${q} ${scope} ${chosen.map((b) => b.id).join()}`}
            found={found}
            bibles={chosen}
            scope={parseScope(scope)}
            opened={opened}
            page={Math.min(page, Math.max(1, Math.ceil(topics / PAGE)))}
            onPage={onPage}
            onSee={(see) => go({ q: see })}
            compact={compact}
          />
        </>
      ) : null}
    </div>
  );
}

/** `2 topics|and 1 heading for “aaron”`; a phone leaves out the words. */
function subjectLine(topics: number, headings: number, text: string, phone: boolean): string {
  const many = (n: number, word: string) =>
    `${n.toLocaleString("en")} ${word}${n === 1 ? "" : "s"}`;
  if (topics + headings === 0) return "";
  const what = [
    ...(topics > 0 ? [many(topics, "topic")] : []),
    ...(headings > 0 ? [many(headings, "heading")] : []),
  ];
  const [first = "", second] = what;
  const rest = [second ? `and ${second}` : "", phone ? "" : `for “${text}”`];
  return `${first}|${rest.filter(Boolean).join(" ")}`;
}

/** The kind of search, the Bible and the part of it. */
function Toolbar({
  address: { mode, scope, sort, chosen, ids, go, word },
  bibles,
  statuses,
  phone,
}: {
  address: Address;
  bibles: ModuleSummary[];
  statuses: Statuses;
  phone: boolean;
}) {
  // "Book or range" is chosen before anything is typed in it, so the address cannot hold that.
  const [rangeOpen, setRangeOpen] = useState(false);
  const named = scope === "ot" || scope === "nt" || BOOK_GROUPS.some((g) => g.range === scope);
  const inAddress = scope === "" ? "all" : named ? scope : "range";
  const books = useBooksOf(ids);
  /** True when no chosen Bible has text in any book of the group. */
  const lacks = (range: string) =>
    books.every((list) => !!list && !list.some((b) => b.hasText && inGroup(range, b.osis)));
  const bibleChoice = {
    bibles,
    chosen: ids,
    statuses,
    onChoose: (next: string[]) => go({ in: next.join(",") }),
  };
  const choice = rangeOpen ? "range" : inAddress;
  // Once the address holds a range it says so itself; until then the field must not go away.
  useEffect(() => {
    if (inAddress === "range") setRangeOpen(false);
  }, [inAddress]);
  return (
    <>
      <div className="mt-3 flex flex-wrap items-center gap-3">
        <SegmentedControl
          label="Kind of search"
          className="search-kinds"
          fill={phone}
          value={mode}
          onChange={(value) => go({ mode: value })}
          options={[
            { value: "words", label: "Words" },
            { value: "phrase", label: "Phrase" },
            { value: "strongs", label: phone ? "Strong's" : "Strong's number" },
            { value: "subject", label: "Subject" },
            { value: "word", label: "Word" },
          ]}
        />
        {mode === "word" ? (
          <SegmentedControl
            label="Language of the word"
            fill={phone}
            value={word.language}
            // Another language has other words: what was chosen goes.
            onChange={(value) => go({ lang: languageCode(value), q: "", of: "", as: undefined })}
            options={(Object.keys(LANGUAGES) as WordLanguage[]).map((value) => ({
              value,
              label: LANGUAGES[value],
            }))}
          />
        ) : null}
        {phone ? <BiblePicker {...bibleChoice} /> : <BibleMenu {...bibleChoice} />}
        <Select
          label="Part of the Bible"
          chip={phone}
          value={choice}
          onChange={(value) => {
            setRangeOpen(value === "range");
            if (value !== "range") go({ scope: value === "all" ? "" : value });
          }}
          options={[
            { value: "all", label: "Whole Bible" },
            { value: "ot", label: "Old Testament" },
            { value: "nt", label: "New Testament" },
            ...BOOK_GROUPS.map((g, i) => ({
              value: g.range,
              label: g.label,
              disabled: lacks(g.range),
              separated: i === 0,
            })),
            { value: "range", label: "Book or range…", separated: true },
          ]}
        />
        {mode === "strongs" || mode === "subject" || mode === "word" ? null : (
          <Select
            label="Order of the results"
            chip={phone}
            value={chosen.length > 1 ? "bible" : sort}
            disabled={chosen.length > 1}
            onChange={(value) => go({ sort: parseSort(value) })}
            options={[
              { value: "bible", label: "Sort: Bible order" },
              { value: "relevance", label: "Sort: Relevance" },
            ]}
          />
        )}
      </div>
      {chosen.length > 1 && (mode === "words" || mode === "phrase") ? (
        <p className="muted mt-2 text-[13px]">Sorting by relevance needs one Bible.</p>
      ) : null}
      {choice === "range" ? (
        <div className="mt-3">
          <RangeField
            modules={ids}
            value={inAddress === "range" ? scope : ""}
            onApply={(typed) => go({ scope: typed })}
          />
        </div>
      ) : null}
    </>
  );
}

/** Whether plain words also find their other forms; remembered for each Bible that can. */
function WordForms({ bibles, onChange }: { bibles: ModuleSummary[]; onChange: () => void }) {
  const chosen = useSettings().data?.wordForms ?? [];
  const { update, error } = useUpdateSettings();
  const modules = bibles.filter((b) => b.stemmable).map((b) => b.id);
  if (modules.length === 0) return null;
  const label = "Other forms of a word";
  return (
    <div className="mt-3 flex items-center gap-2">
      <Switch
        label={label}
        checked={modules.some((id) => chosen.includes(id))}
        onChange={(on) => {
          const others = chosen.filter((id) => !modules.includes(id));
          update({ wordForms: on ? [...others, ...modules] : others });
          onChange();
        }}
      />
      <span aria-hidden="true">{label}</span>
      {error ? <span role="alert">{error.message}</span> : null}
    </div>
  );
}

/** The way straight to the verse, when what was typed reads as a reference. */
function GoTo({ bible, place, phone }: { bible: ModuleSummary; place: Place; phone: boolean }) {
  const books = useBooks(bible.id);
  const name = books.data?.find((b) => b.osis === place.book)?.name ?? place.book;
  const text = formatPlace(name, place);
  return (
    <Banner
      title={`${text} is a verse reference`}
      className="mb-3"
      aside={
        <Link
          to={readPath(bible.id, place)}
          className={cn("ml-btn ml-btn--secondary", !phone && "ml-btn--sm")}
        >
          Go to {text}
        </Link>
      }
    />
  );
}

/** What is said in place of results, or above them. */
function Notice({
  address: { mode, scope, bible, chosen, word },
  found: { query, first, error, ready },
  statuses,
  bibles,
  offered,
}: {
  address: Address;
  found: ReturnType<typeof useFound>;
  statuses: Statuses;
  bibles: ModuleSummary[];
  /** A reference is offered above, which is answer enough when no verse holds the words. */
  offered: boolean;
}) {
  if (error) return <Refused error={error} scope={scope} chosen={chosen} />;
  if (!query)
    return (
      <EmptyState icon="search" title={`Search ${named(chosen, bible.description)}`}>
        {mode !== "word"
          ? "Type words, a phrase or a Strong's number such as G509, then press Enter."
          : word.of
            ? "Choose at least one form."
            : "Type a word and choose it from the list."}
      </EmptyState>
    );
  if (!first)
    return (
      <p className="text-muted" role="status">
        Searching…
      </p>
    );
  if (first.state === "building") return <Building results={first} />;
  if (!ready) return null;
  if (query.mode === "strongs" && !ready.hasStrongsData)
    // A Bible still being indexed may be the one with the numbers.
    return ready.building.length > 0 ? null : (
      <NoNumbers chosen={chosen} other={bibles.find((b) => statuses.get(b.id)?.hasStrongsData)} />
    );
  if (ready.scopeNote)
    return (
      <EmptyState icon="search" title={ready.scopeNote}>
        Choose another part of the Bible, or another Bible.
      </EmptyState>
    );
  if (ready.total > 0 || offered) return null;
  return (
    <EmptyState icon="search" title="Nothing found">
      No verse of {chosen.length > 1 ? "the chosen Bibles" : theName(bible.description)}
      {where(scope)} {mode === "word" ? "has this word" : sought(query, false)}.
    </EmptyState>
  );
}

/** `3 Bibles`, or the one Bible's name. */
function named(chosen: ModuleSummary[], only: string): string {
  return chosen.length > 1 ? `${chosen.length} Bibles` : only;
}

/** Why nothing was searched. */
function Refused({
  error,
  scope,
  chosen,
}: {
  error: { code: string; message: string };
  scope: string;
  chosen: ModuleSummary[];
}) {
  if (error.code !== "invalid_scope") return <Problem error={error} />;
  // A range that cannot be searched is explained under its field, which a group does not have.
  const group = BOOK_GROUPS.find((g) => g.range === scope);
  if (!group) return null;
  const who =
    chosen.length > 1 ? "The chosen Bibles have" : `${chosen.map((b) => b.id).join("")} has`;
  return (
    <EmptyState icon="search" title={`${who} no text in ${group.within}`}>
      Choose another part of the Bible, or another Bible.
    </EmptyState>
  );
}

/** A number search where no chosen Bible has Strong's data. */
function NoNumbers({
  chosen,
  other,
}: {
  chosen: ModuleSummary[];
  /** An installed Bible that has the data. */
  other: ModuleSummary | undefined;
}) {
  const who =
    chosen.length > 1
      ? "None of the chosen Bibles has"
      : `${chosen.map((b) => b.id).join("")} has no`;
  return (
    <Banner tone="warn" title={`${who} Strong's data`}>
      A search by number needs a Bible that has it{other ? `, such as ${other.id}` : ""}.
    </Banner>
  );
}

/** A version's name with its article: not every name brings its own. */
function theName(description: string): string {
  return /^the /i.test(description) ? description : `the ${description}`;
}

/** ` in the Old Testament`, ` in Mt 5-7`, or nothing for the whole Bible. */
function where(scope: string): string {
  if (!scope) return "";
  if (scope === "ot") return " in the Old Testament";
  if (scope === "nt") return " in the New Testament";
  const group = BOOK_GROUPS.find((g) => g.range === scope);
  if (group) return ` in ${group.within}`;
  return ` in ${scope}`;
}

/** What the verses have in common: `contains the phrase “born again”`. */
function sought(query: SearchQuery, plural: boolean): string {
  const contain = plural ? "contain" : "contains";
  const text = query.text.trim();
  if (query.mode === "strongs") return `${contain} ${text.toUpperCase()}`;
  if (query.mode === "phrase") return `${contain} the phrase “${text}”`;
  if (hasSyntax(text)) return `${plural ? "match" : "matches"} “${text}”`;
  return /\s/.test(text) ? `${contain} all of the words “${text}”` : `${contain} “${text}”`;
}

/** True when Words mode reads more into the text than words that must all be there. */
function hasSyntax(text: string): boolean {
  return /["“”*]|(^|\s)(-\S|(OR|AND)(\s|$))/.test(text);
}

/** The shorter words a phone has room for. */
function phoneSought(query: SearchQuery, plural: boolean): string {
  const text = query.text.trim();
  if (query.mode === "words" && hasSyntax(text)) return sought(query, plural);
  return `${plural ? "contain" : "contains"} “${text}”`;
}

/** `3 verses|contain the phrase “born again” in the King James Version`; a phone says less. */
function countLine(
  results: SearchResults,
  query: SearchQuery,
  bibles: ModuleSummary[],
  scope: string,
  phone: boolean,
  /** The word searched is named above the verses. */
  ofWord: boolean,
): string {
  if (results.total === 0) return "";
  const many = results.total !== 1;
  const count = `${results.total.toLocaleString("en")} ${many ? "verses" : "verse"}`;
  // Several Bibles are not named: each row says which it is from.
  const [only, ...more] = bibles;
  const within = only && more.length === 0 ? ` in ${theName(only.description)}` : "";
  const what = ofWord ? "" : sought(query, many);
  const rest = phone
    ? ofWord
      ? ""
      : phoneSought(query, many)
    : `${what}${where(scope)}${within}`.trim();
  return `${count}|${rest}`;
}

function CountLine({ line }: { line: string }) {
  if (!line) return null;
  const [count, ...rest] = line.split("|");
  return (
    <>
      <b className="text-ink">{count}</b> {rest.join("|")}
    </>
  );
}

/** How far the index of each Bible still being built is. */
function Building({ results }: { results: Pick<SearchResults, "building"> }) {
  return (
    <div className="mb-3 flex flex-col gap-2">
      {results.building.map(({ module, progress: { done, total } }) => (
        <Progress
          key={module}
          label={`Building the search index for the ${module}…`}
          {...(total > 0 ? { value: (done / total) * 100 } : {})}
        />
      ))}
    </div>
  );
}

/** Which of the chosen Bibles the results leave out, and why. */
function Partly({
  results: { building, skipped },
}: {
  results: Pick<SearchResults, "building" | "skipped">;
}) {
  return (
    <>
      {building.length > 0 ? (
        <Banner
          title={`Still indexing ${building.map((b) => b.module).join(", ")}`}
          className="mb-3"
        >
          {building.length > 1 ? "Their verses are" : "Its verses are"} added when the index is
          ready.
        </Banner>
      ) : null}
      {skipped.length > 0 ? (
        <Banner title={`Not searched: ${skipped.map((s) => s.module).join(", ")}`} className="mb-3">
          {skipped.map((s) => s.reason).join(" ")}
        </Banner>
      ) : null}
    </>
  );
}

function Problem({ error }: { error: { code: string; message: string } }) {
  if (error.code === "bad_query") {
    // The first sentence names the problem, and the rest says what to do.
    const [title = "", ...rest] = error.message.split(". ");
    return (
      <Banner tone="warn" title={title} className="mb-3">
        {rest.join(". ")}
      </Banner>
    );
  }
  if (error.code === "bad_strongs_number")
    return (
      <Banner tone="warn" title="That is not a Strong's number" className="mb-3">
        {error.message}
      </Banner>
    );
  return (
    <Banner tone="danger" title="Could not search" className="mb-3">
      {error.message}
      {error.code === "index_failed" ? " Press Enter to try again." : null}
    </Banner>
  );
}
