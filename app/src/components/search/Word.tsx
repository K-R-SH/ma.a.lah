import { Combobox, createListCollection } from "@ark-ui/react/combobox";
import { useEffect, useMemo, useRef, useState } from "react";
import { Button, IconButton } from "@/components/ds/Button";
import { Card } from "@/components/ds/Card";
import { Icon } from "@/components/ds/Icon";
import { shortNumber } from "@/components/reader/words";
import { FIELD } from "@/components/search/Controls";
import { useSuggestions, useWord } from "@/hooks/search";
import type { WordGroupKind, WordLanguage, WordRow } from "@/ipc/types";

/** How many rows a group starts with, and how many "Show more" raises it to. */
const FIRST_ROWS = 10;
const MORE_ROWS = 50;
const MORE = "more";

const GROUPS: Record<WordGroupKind, string> = {
  hebrew: "Hebrew words",
  greek: "Greek words",
  names: "Names",
};

export const LANGUAGES: Record<WordLanguage, string> = {
  english: "English",
  hebrew: "Hebrew",
  greek: "Greek",
};

const PLACEHOLDER: Record<WordLanguage, string> = {
  english: "A meaning or a name, such as love",
  hebrew: "A Hebrew word, such as hesed or H2617",
  greek: "A Greek word, such as agape or G26",
};

const langOf = (number: string) => (number.startsWith("G") ? "grc" : "he");

const many = (n: number, word: string) => `${n.toLocaleString("en")} ${word}${n === 1 ? "" : "s"}`;

/** The numbers a search of the word asks for. */
export const numbersOf = (row: WordRow) => row.forms.map((f) => f.number);

/** How the word is written in the field and in a list: `tov etc.` when it has other forms. */
export function wordLabel(row: WordRow): string {
  const own = row.forms[0]?.transliteration ?? "";
  return row.forms.length > 1 ? `${own} etc.` : own;
}

/** The meaning, with what kind of name it is: `Tob · place`. */
function meaning(row: WordRow): string {
  const gloss = row.forms[0]?.gloss ?? "";
  const plain = row.wordType === "word" || row.wordType === "verb" || !row.wordType;
  return plain ? gloss : `${gloss} · ${row.wordType}`;
}

interface Option {
  value: string;
  label: string;
  row?: WordRow;
}

/** The field of a word search: the words that match are listed as the user types. */
export function WordField({
  language,
  module,
  chosen,
  searched,
  onChoose,
  onClear,
}: {
  language: WordLanguage;
  /** The Bible the verses are counted in. */
  module: string;
  /** The word being searched, shown until something else is typed. */
  chosen: string;
  /** Which word that is: when it changes, what was half typed goes. */
  searched: string;
  onChoose: (row: WordRow) => void;
  onClear: () => void;
}) {
  // Null until the user types: the field then shows the word searched.
  const [typed, setTyped] = useState<string | null>(null);
  const [open, setOpen] = useState(false);
  const [limit, setLimit] = useState(FIRST_ROWS);
  const [was, setWas] = useState(searched);
  if (was !== searched) {
    setWas(searched);
    setTyped(null);
  }
  const text = typed?.trim() ?? "";
  const found = useSuggestions(text, language, module, limit);
  const groups = (text ? (found.data?.groups ?? []) : []).map((g) => ({
    kind: g.kind,
    items: g.rows.map(
      (row, i): Option => ({
        value: `${g.kind}:${i}`,
        label: wordLabel(row),
        row,
      }),
    ),
  }));
  const more: Option[] =
    found.data?.more && limit < MORE_ROWS && groups.length > 0
      ? [{ value: MORE, label: "Show more" }]
      : [];
  const items = [...groups.flatMap((g) => g.items), ...more];
  // The same list until an answer changes it: a new one makes the field redo its text.
  // biome-ignore lint/correctness/useExhaustiveDependencies: the items are made from these
  const collection = useMemo(() => createListCollection({ items }), [found.data, text, limit]);
  const shown = open && items.length > 0;
  const rows = groups.flatMap((g) => g.items.flatMap((i) => i.row ?? []));
  const nothing = text && found.data && !found.isPlaceholderData && found.data.groups.length === 0;
  // Too short to be looked up is not "nothing matches".
  const long = text.length >= 2 || /[^\p{Script=Latin}\d\s]/u.test(text);

  const choose = (value: string | undefined) => {
    if (value === MORE) return setLimit(MORE_ROWS);
    const row = items.find((i) => i.value === value)?.row;
    if (!row) return;
    setOpen(false);
    setTyped(null);
    onChoose(row);
  };

  return (
    <>
      <Combobox.Root
        collection={collection}
        inputValue={typed ?? chosen}
        value={[]}
        onOpenChange={(d) => setOpen(d.open)}
        onInputValueChange={(d) => {
          if (d.reason !== "input-change") return;
          setTyped(d.inputValue);
          setLimit(FIRST_ROWS);
          setOpen(true);
        }}
        onValueChange={(d) => choose(d.value[0])}
        allowCustomValue
        inputBehavior="autohighlight"
        selectionBehavior="preserve"
        closeOnSelect={false}
        positioning={{ sameWidth: true }}
        lazyMount
        unmountOnExit
      >
        <Combobox.Label className="sr-only">Search for</Combobox.Label>
        <Combobox.Control className={FIELD} style={{ minHeight: 56 }}>
          <Icon name="search" size={20} />
          <Combobox.Input
            placeholder={PLACEHOLDER[language]}
            autoComplete="off"
            spellCheck={false}
          />
          {typed || chosen ? (
            <IconButton
              icon="x"
              label="Clear"
              size="sm"
              onClick={() => {
                setTyped(null);
                setOpen(false);
                onClear();
              }}
            />
          ) : null}
        </Combobox.Control>
        <Combobox.Positioner>
          <Combobox.Content
            className="ml-menu ml-menu--list"
            style={{ maxWidth: 640, ...(items.length === 0 ? { display: "none" } : {}) }}
          >
            {groups.map((g) => (
              <Combobox.ItemGroup key={g.kind}>
                <Combobox.ItemGroupLabel className="label" style={{ padding: "10px 12px 4px" }}>
                  {GROUPS[g.kind]}
                </Combobox.ItemGroupLabel>
                {g.items.map((item) =>
                  item.row ? <Suggestion key={item.value} item={item} row={item.row} /> : null,
                )}
              </Combobox.ItemGroup>
            ))}
            {more.map((item) => (
              <Combobox.Item key={item.value} item={item} className="ml-menu__item underline">
                <Combobox.ItemText>{item.label}</Combobox.ItemText>
              </Combobox.Item>
            ))}
          </Combobox.Content>
        </Combobox.Positioner>
      </Combobox.Root>
      <div role="status" className="muted text-[13px]">
        {nothing && long ? (
          <p className="mt-2">
            {language === "english" ? "No word" : `No ${LANGUAGES[language]} word`} matches “{text}
            ”. Try fewer letters, or another spelling.
          </p>
        ) : null}
        {shown && rows.some((r) => r.verses === undefined) ? (
          <p className="mt-2">No verse counts for {module} yet, or it has no Strong's numbers.</p>
        ) : null}
      </div>
    </>
  );
}

function Suggestion({ item, row }: { item: Option; row: WordRow }) {
  const own = row.forms[0];
  if (!own) return null;
  return (
    <Combobox.Item item={item} className="ml-menu__item flex-wrap" style={{ minHeight: 48 }}>
      <Combobox.ItemText>
        <i className="text-brand">{item.label}</i>
      </Combobox.ItemText>
      <span lang={langOf(own.number)} style={{ font: "400 18px/26px var(--font-original)" }}>
        {own.original}
      </span>
      {row.verses === undefined ? null : (
        <span className="muted text-[13px]">{many(row.verses, "verse")}</span>
      )}
      <span>{meaning(row)}</span>
      {row.forms.length > 1 ? (
        <span className="muted text-[13px]">{row.forms.length} forms</span>
      ) : null}
    </Combobox.Item>
  );
}

/** What is searched: the word, its forms to tick, and its related words. */
export function WordAbout({
  number,
  gloss,
  module,
  ticked,
  onTick,
  onRelated,
}: {
  number: string;
  gloss: string | null;
  module: string;
  /** The numbers searched. */
  ticked: string[];
  onTick: (numbers: string[]) => void;
  onRelated: (number: string) => void;
}) {
  const found = useWord(number, gloss, module).data;
  const own = found?.word.forms[0];
  // The related word followed, until its card has taken the focus: its button is gone by then.
  const followed = useRef<string | null>(null);
  const card = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (followed.current !== own?.number) return;
    followed.current = null;
    card.current?.focus();
  }, [own?.number]);
  if (!found || !own) return null;
  const { word, related } = found;
  return (
    <div ref={card} tabIndex={-1}>
      <Card aria-label="Word searched" className="mb-3">
        <p
          lang={langOf(own.number)}
          style={{ font: "400 28px/38px var(--font-original)", overflowWrap: "anywhere" }}
        >
          {own.original}
        </p>
        <p>{meaning(word)}</p>
        <p className="muted text-[14px]">
          {own.transliteration} · {shortNumber(own.number)}
        </p>
        {word.shared ? (
          <p className="muted mt-1 text-[13px]">
            Another name has this number too, so verses about both are listed.
          </p>
        ) : null}
        {word.forms.length > 1 ? (
          <fieldset className="m-0 mt-3 border-0 p-0">
            <legend className="label">
              Forms ({word.forms.filter((f) => ticked.includes(f.number)).length} of{" "}
              {word.forms.length} chosen)
            </legend>
            {word.forms.map((f) => (
              <label key={f.number} className="flex min-h-11 items-center gap-2">
                <input
                  type="checkbox"
                  checked={ticked.includes(f.number)}
                  onChange={(e) =>
                    onTick(
                      word.forms
                        .map((o) => o.number)
                        .filter((n) => (n === f.number ? e.target.checked : ticked.includes(n))),
                    )
                  }
                />
                <span>{f.reason ? `${f.reason}: ${f.gloss}` : f.gloss}</span>
                <span className="muted text-[13px]">
                  {shortNumber(f.number)}
                  {f.verses === undefined ? "" : ` · ${f.verses.toLocaleString("en")}`}
                </span>
              </label>
            ))}
          </fieldset>
        ) : null}
        {related.length > 0 ? (
          <>
            <h2 className="label mt-3 mb-2">Related words</h2>
            <div className="flex flex-wrap gap-2">
              {related.map((r) => (
                <Button
                  key={r.number}
                  size="sm"
                  onClick={() => {
                    followed.current = r.number;
                    onRelated(r.number);
                  }}
                >
                  {r.gloss} · {shortNumber(r.number)}
                </Button>
              ))}
            </div>
          </>
        ) : null}
      </Card>
    </div>
  );
}
