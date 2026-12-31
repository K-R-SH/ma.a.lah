import { Tabs } from "@ark-ui/react/tabs";
import { type ReactNode, useId, useState } from "react";
import { Link } from "react-router-dom";
import { Banner } from "@/components/ds/Banner";
import { Button, IconButton } from "@/components/ds/Button";
import { ExternalLink } from "@/components/ds/ExternalLink";
import { Icon } from "@/components/ds/Icon";
import { Dock } from "@/components/reader/Dock";
import { LexiconPicker, Senses } from "@/components/reader/Lexicon";
import { VersesTab } from "@/components/reader/VersesTab";
import type { PickedWord } from "@/components/reader/words";
import { shortNumber } from "@/components/reader/words";
import { useLexiconEntry, useMorphology } from "@/hooks/queries";
import { useCountStrongs } from "@/hooks/search";
import { toIpcError } from "@/ipc/api";
import type { LexiconEntry, Morphology, Piece, Place, StrongsCount } from "@/ipc/types";
import { searchPath } from "@/lib/search";
import { cn } from "@/lib/utils";

export type PanelTab = "lexicon" | "morphology" | "verses";

/** The code as the Bible writes it, without the name of the scheme (`robinson:ADV` is `ADV`). */
const bareCode = (code: string) => code.replace(/^[A-Za-z]+:/, "");

/** A Greek code can be expanded by a Robinson module; a Hebrew one cannot. */
const isGreekCode = (code: string) => /^(robinson|sb):/i.test(code) || !code.includes(":");

/** Not verb forms: they mark a word that is written one way and read another (Ketiv and Qere). */
const WRITTEN_READ = /^strongMorph:TH867[56]$/;

/** The number is tagged once for the written word and once for the read one. */
const writtenAndRead = (word: PickedWord) =>
  Object.keys(word.repeated ?? {}).length > 0 && word.morph.some((c) => WRITTEN_READ.test(c));

const MONO = { fontFamily: "ui-monospace, Menlo, monospace" } as const;

/** One line of the panel: a muted label and the value. */
function Row({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div
      style={{
        display: "flex",
        gap: 12,
        padding: "9px 0",
        borderTop: "1px solid var(--hairline)",
      }}
    >
      <span className="muted" style={{ flex: "0 0 112px", fontSize: 13.5 }}>
        {label}
      </span>
      <span style={{ fontSize: 14.5, flex: 1, minWidth: 0, overflowWrap: "anywhere" }}>
        {children}
      </span>
    </div>
  );
}

export const COUNTED_IN = {
  ot: "In the Old Testament",
  nt: "In the New Testament",
  both: "In this Bible",
} as const;

/** The numbers of the `see GREEK for 25` lines, without the repeated words. */
function seeNumbers(pieces: Piece[]) {
  let letter = "";
  return pieces.flatMap((p): { number: string; link: boolean }[] => {
    if (p.kind === "link") return [{ number: p.number, link: true }];
    const language = /see (GREEK|HEBREW) for/.exec(p.text)?.[1];
    if (language) letter = language.charAt(0);
    return (p.text.match(/\d+/g) ?? []).map((n) => ({
      number: `${letter}${Number(n)}`,
      link: false,
    }));
  });
}

function SeeAlso({ pieces, onOpen }: { pieces: Piece[]; onOpen: (number: string) => void }) {
  return (
    <ul className="flex list-none flex-wrap gap-x-3 gap-y-1 p-0">
      {seeNumbers(pieces).map(({ number, link }, i) => (
        // biome-ignore lint/suspicious/noArrayIndexKey: the numbers never change order
        <li key={i}>
          {link ? (
            <button
              type="button"
              className="cursor-pointer bg-transparent p-0 text-(--brand-strong) underline [font:inherit]"
              aria-label={`Open ${shortNumber(number)}`}
              onClick={() => onOpen(number)}
            >
              {shortNumber(number)}
            </button>
          ) : (
            shortNumber(number)
          )}
        </li>
      ))}
    </ul>
  );
}

const GREEK_LETTERS = /\p{Script=Greek}+/u;

/** STEP's "Lookup morphologies": Perseus parses the word, for a text that gives no code for it. */
function lookupUrl(word: string): string {
  return `https://www.perseus.tufts.edu/hopper/morph?l=${encodeURIComponent(word)}&la=greek`;
}

/**
 * The Greek word Perseus is asked about, when the text gives no code for it: the word as it
 * stands in a Greek text, or else the entry's own form. Only for the word's own numbers.
 */
function lookupWord(
  word: PickedWord,
  codes: readonly string[],
  viewing: string | null,
  headword: string | null,
) {
  if (codes.length > 0 || !viewing?.startsWith("G") || !word.strongs.includes(viewing)) return null;
  return GREEK_LETTERS.exec(word.text)?.[0] ?? headword;
}

/** A Hebrew headword runs from right to left in a panel that does not. */
function Headword({ text, hebrew }: { text: string; hebrew: boolean }) {
  return hebrew ? (
    <span lang="he" dir="rtl">
      {text}
    </span>
  ) : (
    text
  );
}

/** The word's own numbers, then the one an entry sent the person to, when it is another. */
const shownNumbers = (word: PickedWord, viewing: string | null) =>
  viewing && !word.strongs.includes(viewing) ? [...word.strongs, viewing] : word.strongs;

/** The tab of one number: how its word sounds, when the lexicon says, and the number. */
function NumberTab({ number, stacked }: { number: string; stacked: boolean }) {
  const transliteration = useLexiconEntry(number).data?.transliteration;
  return (
    <Tabs.Trigger
      value={number}
      className="ml-tabs__tab"
      style={{ flex: stacked ? "1 0 auto" : "none", justifyContent: "center" }}
    >
      {transliteration ? `${transliteration} · ` : null}
      {shortNumber(number)}
    </Tabs.Trigger>
  );
}

/**
 * The panel under its header. A word with several numbers has a tab for each, which chooses the
 * entry everything below is about. The body is the same element with tabs or without, so that what
 * is open in it stays open when the tabs come and go.
 */
function Numbers({
  numbers,
  viewing,
  onView,
  stacked,
  children,
}: {
  numbers: string[];
  viewing: string | null;
  onView: (number: string) => void;
  stacked: boolean;
  children: ReactNode;
}) {
  const id = useId();
  const tabId = (number: string) => `${id}-tab-${number}`;
  const panelId = `${id}-panel`;
  const several = numbers.length > 1 && viewing !== null;
  return (
    <>
      {several ? (
        <Tabs.Root
          value={viewing}
          onValueChange={(d) => onView(d.value)}
          ids={{ trigger: tabId, content: () => panelId }}
          className="flex-none"
        >
          <Tabs.List
            className={cn("ml-tabs overflow-x-auto", stacked ? "px-5" : "px-6")}
            aria-label="Strong's numbers of this word"
          >
            {numbers.map((n) => (
              <NumberTab key={n} number={n} stacked={stacked} />
            ))}
          </Tabs.List>
        </Tabs.Root>
      ) : null}
      <div
        {...(several
          ? { id: panelId, role: "tabpanel", "aria-labelledby": tabId(viewing) }
          : undefined)}
        className={cn("min-h-0 flex-1", stacked ? "overflow-y-auto" : "flex")}
      >
        {children}
      </div>
    </>
  );
}

/** Text of an entry, with the numbers it mentions as links to their own entries. */
function Pieces({ pieces, onOpen }: { pieces: Piece[]; onOpen: (number: string) => void }) {
  return (
    <>
      {pieces.map((p, i) =>
        p.kind === "link" ? (
          <button
            // biome-ignore lint/suspicious/noArrayIndexKey: the pieces never change order
            key={i}
            type="button"
            className="cursor-pointer bg-transparent p-0 text-(--brand-strong) underline [font:inherit]"
            aria-label={`Open ${shortNumber(p.number)}`}
            onClick={() => onOpen(p.number)}
          >
            {shortNumber(p.number)}
          </button>
        ) : (
          // biome-ignore lint/suspicious/noArrayIndexKey: the pieces never change order
          <span key={i}>{p.text}</span>
        ),
      )}
    </>
  );
}

const hasPieces = (pieces: Piece[]) => pieces.some((p) => p.text.trim() !== "");

/** What the person sees for a missing lexicon, a missing entry, or a failed call. */
function EntryProblem({ error }: { error: unknown }) {
  const e = toIpcError(error);
  if (e.code === "no_lexicon")
    return (
      <Banner tone="warn" title="No lexicon is installed">
        Meanings come from a lexicon module. Add Strong's Greek or Hebrew in the{" "}
        <Link to="/library" className="underline">
          Library
        </Link>
        .
      </Banner>
    );
  if (e.code === "no_such_entry")
    return (
      <Banner tone="warn" title="The lexicon has no entry for this number">
        {e.message}
      </Banner>
    );
  return (
    <Banner tone="danger" title="Could not read the lexicon">
      {e.message}
    </Banner>
  );
}

function LexiconTab({
  entry,
  parsing,
  number,
  lookup,
  count,
  onOpen,
  onVerse,
  sense,
}: {
  sense: string | undefined;
  /** Show a verse a definition names (`Matt.1.21`). */
  onVerse: (target: string) => void;
  /** The Greek word to look up outside the app, when the text has no code for it. */
  lookup: string | null;
  /** In how many verses of the Bible the number stands, once its index is built. */
  count: StrongsCount | undefined;
  entry: ReturnType<typeof useLexiconEntry>;
  parsing: string | null;
  number: string | null;
  onOpen: (number: string) => void;
}) {
  if (!number) return <p className="muted">This word has no Strong's number in this version.</p>;
  return (
    <>
      <LexiconPicker number={number} />
      <Entry
        entry={entry}
        parsing={parsing}
        lookup={lookup}
        count={count}
        onOpen={onOpen}
        onVerse={onVerse}
        sense={sense}
      />
    </>
  );
}

function Entry({
  entry,
  parsing,
  lookup,
  count,
  onOpen,
  onVerse,
  sense,
}: {
  sense: string | undefined;
  entry: ReturnType<typeof useLexiconEntry>;
  parsing: string | null;
  lookup: string | null;
  count: StrongsCount | undefined;
  onOpen: (number: string) => void;
  onVerse: (target: string) => void;
}) {
  if (entry.isError) return <EntryProblem error={entry.error} />;
  if (!entry.data)
    return (
      <p className="muted" role="status">
        Loading the entry…
      </p>
    );
  const e = entry.data;
  return (
    <>
      {e.senses?.length ? (
        <Senses key={`${e.number} ${sense}`} senses={e.senses} first={sense} onVerse={onVerse} />
      ) : null}
      {e.meaningSource && hasPieces(e.meaning) ? (
        <p className="label" style={{ marginBottom: 6 }}>
          Meaning from {e.meaningSource}
        </p>
      ) : null}
      {hasPieces(e.meaning) ? (
        <p
          style={{
            font: "400 16px/1.6 var(--font-serif)",
            marginBottom: 12,
            overflowWrap: "anywhere",
          }}
        >
          <Pieces pieces={e.meaning} onOpen={onOpen} />
        </p>
      ) : null}
      <Row label="Strong's">
        {shortNumber(e.number)}
        {hasPieces(e.etymology) ? (
          <>
            {", "}
            <Pieces pieces={e.etymology} onOpen={onOpen} />
          </>
        ) : null}
      </Row>
      {e.renderings ? <Row label="KJV renders">{e.renderings}</Row> : null}
      {e.pronunciation ? <Row label="Pronounced">{e.pronunciation}</Row> : null}
      {parsing ? <Row label="Parsing">{parsing}</Row> : null}
      {count?.state === "ready" ? (
        <Row label={COUNTED_IN[count.scope]}>
          {count.count === 1 ? "1 verse" : `${count.count.toLocaleString("en")} verses`}
        </Row>
      ) : null}
      {hasPieces(e.see) ? (
        <Row label="See also">
          <SeeAlso pieces={e.see} onOpen={onOpen} />
        </Row>
      ) : null}
      {lookup ? (
        <Row label="Morphology">
          <ExternalLink href={lookupUrl(lookup)}>Lookup morphologies</ExternalLink>
          <span className="muted"> Opens Perseus in your browser. Needs internet.</span>
        </Row>
      ) : null}
    </>
  );
}

function Unknown({ code, reason }: { code: string; reason: string }) {
  return (
    <>
      <Banner tone="warn" title="This code is not in the app's tables" className="mb-3">
        {reason} Nothing is guessed, and the code stays visible.
        {isGreekCode(code) ? (
          <>
            {" "}
            A Robinson module added in the{" "}
            <Link to="/library" className="underline">
              Library
            </Link>{" "}
            can put it in words.
          </>
        ) : null}
      </Banner>
      <Row label="Code">
        <span style={MONO}>{bareCode(code)}</span>
      </Row>
    </>
  );
}

function Expanded({ m }: { m: Extract<Morphology, { kind: "expanded" }> }) {
  const code = (
    <Row label="Code">
      <span style={MONO}>{bareCode(m.code)}</span>
    </Row>
  );
  // The code of a joined word belongs to all its parts, so it stands above them.
  const joined = m.parts.length > 1;
  return (
    <>
      {joined ? <div style={{ marginBottom: 16 }}>{code}</div> : null}
      {m.parts.map((part, i) => (
        // biome-ignore lint/suspicious/noArrayIndexKey: the parts of a code have a fixed order
        <div key={i} style={i > 0 ? { marginTop: 16 } : undefined}>
          {part.label ? (
            <p className="label" style={{ marginBottom: 6 }}>
              {part.label}
            </p>
          ) : null}
          {part.sentence.length > 0 ? (
            <p style={{ font: "400 16px/1.6 var(--font-serif)", marginBottom: 12 }}>
              {part.sentence.map((run, j) =>
                run.strong ? (
                  // biome-ignore lint/suspicious/noArrayIndexKey: runs have a fixed order
                  <strong key={j}>{run.text}</strong>
                ) : (
                  // biome-ignore lint/suspicious/noArrayIndexKey: runs have a fixed order
                  <span key={j}>{run.text}</span>
                ),
              )}
            </p>
          ) : null}
          {joined ? null : code}
          {part.unknown ? (
            <Row label="Not in tables">
              <span style={MONO}>{part.unknown}</span>
              <span className="muted"> Nothing is guessed.</span>
            </Row>
          ) : null}
          {part.rows.map((r) => (
            <Row key={`${r.label}/${r.value}`} label={r.label}>
              {r.value}
            </Row>
          ))}
        </div>
      ))}
    </>
  );
}

function MorphologyTab({ query }: { query: ReturnType<typeof useMorphology> }) {
  if (query.isError)
    return (
      <Banner tone="danger" title="Could not read the morphology tables">
        {toIpcError(query.error).message}
      </Banner>
    );
  if (!query.data)
    return (
      <p className="muted" role="status">
        Loading…
      </p>
    );
  return (
    <>
      {query.data.map((m, i) => (
        <div key={m.code} style={i > 0 ? { marginTop: 20 } : undefined}>
          {m.kind === "expanded" ? <Expanded m={m} /> : <Unknown code={m.code} reason={m.reason} />}
        </div>
      ))}
    </>
  );
}

/** Says why a Hebrew verb's number can stand twice on one word, as in "stolen, stolen". */
function RepeatedVerb({
  word,
  viewing,
  codes,
}: {
  word: PickedWord;
  viewing: string | null;
  codes: string[];
}) {
  const times = viewing ? word.repeated?.[viewing] : undefined;
  const verb = codes.some((c) => c.startsWith("strongMorph:"));
  if (!viewing?.startsWith("H") || !times || !verb || writtenAndRead(word)) return null;
  return (
    <Banner
      title={`This version tags ${shortNumber(viewing)} ${times === 2 ? "twice" : `${times} times`} here`}
      className="mb-3"
    >
      Hebrew often repeats a verb for emphasis.
    </Banner>
  );
}

const STEP = "STEP Bible (CC BY 4.0)";

/** Where the code and, for a matched one, the text it was read in come from. */
function morphLines(morph: string | null, matched: boolean): (string | null)[] {
  if (!matched) return [morph ? `Morphology: ${morph}.` : null];
  if (morph === STEP) return [`Text and morphology: ${STEP}.`];
  return [`Text: ${STEP}.`, morph ? `Morphology: ${morph}.` : null];
}

/** Why the version's own code is not what is shown. The KJV has some codes, the BSB none. */
const noCode = (version: string) =>
  version === "BSB" ? "The BSB has no grammar codes." : `The ${version} gives this word no code.`;

/** A matched code says so wherever it is shown. */
const labelled = (parsing: string | null, from: string | null) =>
  parsing && from ? `${parsing} (from the ${from} text)` : parsing;

/** The line that says where the words come from. */
function Sources({
  tab,
  entry,
  morph,
  matched,
}: {
  /** The list of verses is not from a lexicon, so it has no such line. */
  tab: PanelTab;
  entry: LexiconEntry | undefined;
  morph: string | null;
  /** The code was matched from STEP Bible's Hebrew or Greek text. */
  matched: boolean;
}) {
  const installed = entry?.meaningSource ?? (entry?.senses ? null : entry?.moduleName);
  const parts = [
    entry?.senses ? `Lexicon: ${entry.moduleName}.` : null,
    installed
      ? `${entry?.senses ? "Meaning" : "Lexicon"}: ${installed}, installed in Library.`
      : null,
    entry?.headwordSource
      ? `${entry.number.startsWith("H") ? "Hebrew headword" : "Headword"}: ${entry.headwordSource}.`
      : null,
    ...morphLines(morph, matched),
  ].filter(Boolean);
  if (parts.length === 0 || tab === "verses") return null;
  return (
    <p className="muted" style={{ fontSize: 12.5, marginTop: 14 }}>
      {parts.join(" ")}
    </p>
  );
}

/** The part of speech, as a chip: what the code says first of the word, not of its prefixes. */
function partOfSpeech(data: Morphology[] | undefined): string | null {
  const first = data?.find((m) => m.kind === "expanded");
  if (first?.kind !== "expanded") return null;
  const word = first.parts.find((p) => p.label === "Word") ?? first.parts[0];
  return word?.rows[0]?.value ?? null;
}

/** The code and what it says in one line, for the Lexicon tab. */
export function parsingLine(data: Morphology[] | undefined): string | null {
  const lines = (data ?? []).flatMap((m) =>
    m.kind === "expanded"
      ? [
          `${bareCode(m.code)}: ${m.parts
            .map((p) => p.summary ?? p.unknown)
            .filter(Boolean)
            .join(" · ")}`,
        ]
      : [],
  );
  return lines.length > 0 ? lines.join("; ") : null;
}

/** Where the morphology came from, in words. The built-in tables are credited by name (CC BY). */
function morphSource(data: Morphology[] | undefined): string | null {
  const sources = (data ?? []).flatMap((m) => (m.kind === "expanded" ? [m.source] : []));
  if (sources.length === 0) return null;
  const module = sources.find((s) => !["table", "table+oshm", "openscriptures"].includes(s));
  if (module) return `the ${module} module`;
  const scriptures = sources.includes("openscriptures");
  if (sources.includes("table+oshm") || (scriptures && sources.includes("table")))
    return "STEP Bible and Open Scriptures (CC BY 4.0)";
  return scriptures ? "Open Scriptures (CC BY 4.0)" : "STEP Bible (CC BY 4.0)";
}

/** A word with no code has no Morphology tab, and one with no number no Verses. */
function tabsFor(morphology: boolean, number: boolean): { id: PanelTab; label: string }[] {
  const tabs: { id: PanelTab; label: string }[] = [{ id: "lexicon", label: "Lexicon" }];
  if (morphology) tabs.push({ id: "morphology", label: "Morphology" });
  if (number) tabs.push({ id: "verses", label: "Verses" });
  return tabs;
}

/** The word itself: its headword, its numbers and the search for the number on show. */
function Head({
  word,
  title,
  stacked,
  entry: e,
  headword,
  numbers,
  viewing,
  pos,
  searchable,
  onAddNote,
}: {
  onAddNote: () => void;
  word: PickedWord;
  title: string;
  stacked: boolean;
  entry: LexiconEntry | undefined;
  headword: string;
  numbers: string[];
  viewing: string | null;
  pos: string | null;
  /** The number's verses have been counted, so the Search screen can list them. */
  searchable: boolean;
}) {
  const greek = !!e?.headword && e.number.startsWith("G");
  const hebrew = !!e?.headword && e.number.startsWith("H");
  const side = stacked ? "px-5" : "px-6";
  return (
    <div
      className={cn("pb-3", side, !stacked && "w-[400px] flex-none overflow-y-auto border-r")}
      style={stacked ? undefined : { borderColor: "var(--hairline)" }}
    >
      {stacked ? null : (
        <p className="muted" style={{ fontSize: 13.5, marginBottom: 2 }}>
          {tapped(word, title)}
        </p>
      )}
      <p
        lang={greek ? "grc" : undefined}
        style={{
          font: `400 ${stacked ? 36 : 40}px/${stacked ? 48 : 52}px var(--font-original)`,
          color: "var(--ink)",
          overflowWrap: "anywhere",
        }}
      >
        <Headword text={headword} hebrew={hebrew} />
      </p>
      <div
        style={{
          display: "flex",
          flexWrap: "wrap",
          alignItems: "center",
          gap: 8,
          marginTop: 6,
        }}
      >
        {e?.headword && e.transliteration ? (
          <span className="muted" style={{ fontSize: 15 }}>
            {e.transliteration}
          </span>
        ) : null}
        {numbers.length === 1 ? (
          <span className="ml-chip ml-chip--warn">{shortNumber(numbers[0] ?? "")}</span>
        ) : null}
        {pos ? <span className="ml-chip ml-chip--muted">{pos}</span> : null}
      </div>
      <div className="flex flex-wrap gap-2" style={{ marginTop: 10 }}>
        {viewing && searchable ? (
          <Link
            to={searchPath({ q: shortNumber(viewing), mode: "strongs", in: word.group })}
            className="ml-btn ml-btn--primary"
          >
            <Icon name="search" size={18} />
            Search {shortNumber(viewing)}
          </Link>
        ) : null}
        {/* A word of a heading is in no verse. */}
        {word.verse > 0 ? (
          <Button icon="note" onClick={onAddNote}>
            Add note
          </Button>
        ) : null}
      </div>
    </div>
  );
}

function Content({
  word,
  title,
  stacked,
  viewing,
  onView,
  onAddNote,
  onVerse,
  onPlace,
  initialTab,
  initialScroll,
  onScrolled,
}: {
  onAddNote: (word: PickedWord) => void;
  onVerse: (target: string) => void;
  /** Show a verse of the Verses tab, keeping that tab. */
  onPlace: (place: Place, scroll: number) => void;
  initialTab: PanelTab;
  initialScroll: number;
  onScrolled: () => void;
  word: PickedWord;
  title: string;
  stacked: boolean;
  /** The entry on show: the word's own number, or one that an entry sent the person to. */
  viewing: string | null;
  onView: (number: string) => void;
}) {
  const [chosen, setTab] = useState<PanelTab>(initialTab);
  const entry = useLexiconEntry(viewing);
  // The KJV's verb codes belong to the verb: with several numbers, only the verb's tab shows them.
  const written = writtenAndRead(word);
  // A code matched from the Hebrew or Greek belongs to one number, so each tab has its own.
  const matched = word.matched?.find((m) => m.strongs === viewing);
  const own = word.matched?.length ? (matched?.code ? [matched.code] : []) : word.morph;
  const codes = [
    ...new Set(
      word.strongs.length > 1 && !entry.data?.hebrewVerb
        ? own.filter((c) => !c.startsWith("strongMorph:"))
        : own,
    ),
  ].filter((c) => !(written && WRITTEN_READ.test(c)));
  const from = matched?.code ? (viewing?.startsWith("H") ? "Hebrew" : "Greek") : null;
  const tabs = tabsFor(codes.length > 0, viewing !== null);
  const tab = tabs.some((t) => t.id === chosen) ? chosen : "lexicon";
  const morph = useMorphology(codes);
  const count = useCountStrongs(word.group, viewing);
  const e = entry.data;
  const headword = e?.headword ?? e?.transliteration ?? word.text;
  const greek = !!e?.headword && e.number.startsWith("G");
  const lookup = lookupWord(word, own, viewing, greek ? headword : null);
  const side = stacked ? "px-5" : "px-6";
  return (
    <>
      <Head
        word={word}
        title={title}
        stacked={stacked}
        entry={e}
        headword={headword}
        numbers={shownNumbers(word, viewing)}
        viewing={viewing}
        pos={partOfSpeech(morph.data)}
        searchable={count.data?.state === "ready"}
        onAddNote={() => onAddNote(word)}
      />

      <div className={cn(!stacked && "min-w-0 flex-1 overflow-y-auto")}>
        <Tabs.Root
          value={tab}
          onValueChange={(d) => setTab(d.value as PanelTab)}
          lazyMount
          unmountOnExit
        >
          <div className={side}>
            <Tabs.List
              className="ml-tabs"
              aria-label="Word study sections"
              style={{ width: "100%" }}
            >
              {tabs.map((t) => (
                <Tabs.Trigger
                  key={t.id}
                  value={t.id}
                  className="ml-tabs__tab"
                  style={{ flex: 1, justifyContent: "center" }}
                >
                  {t.label}
                </Tabs.Trigger>
              ))}
            </Tabs.List>
          </div>

          <div className={side} style={{ paddingBlock: "16px 22px" }}>
            <Tabs.Content value="lexicon">
              <LexiconTab
                entry={entry}
                parsing={labelled(parsingLine(morph.data), from)}
                sense={matched?.sense}
                count={count.data}
                number={viewing}
                onVerse={onVerse}
                lookup={lookup}
                onOpen={onView}
              />
            </Tabs.Content>
            <Tabs.Content value="morphology">
              <RepeatedVerb word={word} viewing={viewing} codes={codes} />
              {from && viewing ? (
                <Banner title={`From the ${from} text`} className="mb-3">
                  {noCode(word.group)} This one is shown because every {shortNumber(viewing)} in{" "}
                  {word.verse > 0 ? place(word, title) : `the title of ${title}`} has the same code.
                </Banner>
              ) : null}
              <MorphologyTab query={morph} />
            </Tabs.Content>
            <Tabs.Content value="verses">
              {viewing ? (
                <VersesTab
                  module={word.group}
                  number={viewing}
                  onPlace={onPlace}
                  scroll={initialScroll}
                  onScrolled={onScrolled}
                />
              ) : null}
            </Tabs.Content>
            <Sources
              tab={tab}
              entry={e}
              morph={codes.length > 0 ? morphSource(morph.data) : null}
              matched={!!from}
            />
          </div>
        </Tabs.Root>
      </div>
    </>
  );
}

/** Where in the text the word stands: `John 3:3`, or `John 3` for a word of a heading. */
const place = (word: PickedWord, title: string) =>
  word.verse > 0 ? `${title}:${word.verse}` : title;

const tapped = (word: PickedWord, title: string) =>
  word.listedFrom
    ? `A word of ${place(word, title)}`
    : `Tapped in ${place(word, title)}: “${word.text}”`;

/**
 * The word study: what the lexicon and the morphology tables say of the word the person chose.
 * It is docked under the text, in the column of the text, and can be made taller or shorter. Under
 * about 960 px it is one column, so it reads the same on a phone. The same word is shown until the
 * person closes it or chooses another.
 */
export function WordPanel({
  word,
  title,
  stacked,
  byKeyboard,
  viewing,
  onView,
  onVerse,
  onPlace,
  initialTab,
  initialScroll,
  onScrolled,
  notice,
  onClose,
  onAddNote,
}: {
  /** Write a note on the verse the word was tapped in. */
  onAddNote: (word: PickedWord) => void;
  onVerse: (target: string) => void;
  onPlace: (place: Place, scroll: number) => void;
  initialTab: PanelTab;
  initialScroll: number;
  onScrolled: () => void;
  /** What to tell the person about the last thing they pressed. */
  notice: string | null;
  word: PickedWord;
  viewing: string | null;
  onView: (number: string) => void;
  /** The passage the text is from, as it is named in the bar (`John 3`). */
  title: string;
  /** One column: the name of the word and its sections follow each other. */
  stacked: boolean;
  /** Opened with the keyboard: the focus moves into the panel. */
  byKeyboard: boolean;
  onClose: () => void;
}) {
  return (
    <Dock
      label="Word study"
      focusKey={word.key}
      focus={byKeyboard}
      // A list closes as its word is chosen, so the panel takes the focus for each one.
      chosen={word.listedFrom ? word : null}
      onClose={onClose}
    >
      <div
        className={cn(
          "flex flex-none items-center gap-2 pt-3",
          stacked ? "pr-3 pl-5" : "pr-4 pl-6",
        )}
      >
        {stacked ? (
          <p className="muted min-w-0 flex-1" style={{ fontSize: 13 }}>
            {word.listedFrom ? tapped(word, title) : `“${word.text}” in ${place(word, title)}`}
          </p>
        ) : (
          <span className="label flex-1">Word study</span>
        )}
        <IconButton icon="x" label={stacked ? "Close" : "Close panel"} onClick={onClose} />
      </div>
      {notice ? (
        <p role="status" className={cn("flex-none", stacked ? "px-5" : "px-6")}>
          {notice}
        </p>
      ) : null}
      <Numbers
        numbers={shownNumbers(word, viewing)}
        viewing={viewing}
        onView={onView}
        stacked={stacked}
      >
        <Content
          key={word.key}
          word={word}
          title={title}
          stacked={stacked}
          viewing={viewing}
          onView={onView}
          onAddNote={onAddNote}
          onVerse={onVerse}
          onPlace={onPlace}
          initialTab={initialTab}
          initialScroll={initialScroll}
          onScrolled={onScrolled}
        />
      </Numbers>
    </Dock>
  );
}
