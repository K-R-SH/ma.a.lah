import { Link } from "react-router-dom";
import { Banner } from "@/components/ds/Banner";
import { Button } from "@/components/ds/Button";
import { Card, CardHead } from "@/components/ds/Card";
import { ListRow } from "@/components/ds/ListRow";
import { RedLetter, Scripture, StrongsWord, VerseNumber } from "@/components/ds/Scripture";
import { SegmentedControl } from "@/components/ds/SegmentedControl";
import { Slider } from "@/components/ds/Slider";
import { Switch } from "@/components/ds/Switch";
import { ChangeMarks } from "@/components/reader/ChangeMarks";
import { marksOf } from "@/components/reader/grammar";
import { useSettings, useUpdateSettings } from "@/hooks/queries";
import type { Grammar, Settings as SettingsData, Theme } from "@/ipc/types";

const THEMES: { value: Theme; label: string }[] = [
  { value: "light", label: "Light" },
  { value: "dark", label: "Dark" },
  { value: "system", label: "System" },
];

export const TEXT_SIZE = { min: 14, max: 28 } as const;

function Toggle({
  title,
  meta,
  checked,
  onChange,
}: {
  title: string;
  meta: string;
  checked: boolean;
  onChange: (v: boolean) => void;
}) {
  return (
    <ListRow
      title={title}
      meta={meta}
      trailing={<Switch label={title} checked={checked} onChange={onChange} />}
    />
  );
}

/** What the reader will look like with the current settings (John 3:3, KJV, public domain). */
export function Preview({ settings }: { settings: SettingsData }) {
  const { textSize, redLetters, verseNumbers, studyMarks, headings, verseLines } = settings;
  // "born" is an aorist subjunctive passive (γεννηθῇ).
  const born: Grammar = {
    type: "greek_verb",
    tense: "aorist",
    mood: "subjunctive",
    voice: "passive",
  };
  const marks = settings.grammarMarks ? marksOf(born, settings.grammarStyle, false) : {};
  const words = (
    <>
      Verily, verily, I say unto thee, Except a man be <StrongsWord line={marks}>born</StrongsWord>{" "}
      <StrongsWord>again</StrongsWord>, he cannot see the kingdom of God.
    </>
  );
  return (
    <Card aria-label="Preview" style={{ padding: "22px 24px" }}>
      <h2 className="label" style={{ marginBottom: 12 }}>
        Preview
      </h2>
      <Scripture
        study={studyMarks}
        grammar={settings.grammarMarks}
        style={{ fontSize: textSize, lineHeight: `${Math.round(textSize * 1.68)}px` }}
      >
        {headings ? <h3 className="ml-sec">Born again</h3> : null}
        {verseNumbers ? <VerseNumber n={3} /> : null}
        Jesus answered and said unto him, {redLetters ? <RedLetter>{words}</RedLetter> : words}
        {verseLines ? <br /> : " "}
        {verseNumbers ? <VerseNumber n={4} /> : null}
        Nicodemus saith unto him, How can a man be born when he is old?
      </Scripture>
      <p className="muted" style={{ fontSize: 13, marginTop: 14 }}>
        John 3:3–4, KJV. Changes apply to the reader as you make them.
      </p>
    </Card>
  );
}

export function Settings() {
  const { data: settings, isPending, isError } = useSettings();
  const { update, error, reset } = useUpdateSettings();

  if (isPending) {
    return (
      <div className="page">
        <h1 className="page__title">Settings</h1>
        <p className="muted" role="status">
          Loading settings…
        </p>
      </div>
    );
  }
  if (isError) {
    return (
      <div className="page">
        <h1 className="page__title">Settings</h1>
        <Banner tone="danger" title="Settings could not be loaded">
          Close the app and open it again. Your settings file has not been changed.
        </Banner>
      </div>
    );
  }

  return (
    <div className="page">
      <h1 className="page__title">Settings</h1>
      {error ? (
        <Banner
          tone="danger"
          title="That change was not saved"
          className="mb-5"
          actions={
            <Button size="sm" onClick={reset}>
              Dismiss
            </Button>
          }
        >
          {error.message}
        </Banner>
      ) : null}
      <div className="page__cols">
        <div className="page__main">
          <Card flush aria-label="Appearance">
            <CardHead>Appearance</CardHead>
            <ListRow
              title="Theme"
              trailing={
                <SegmentedControl
                  label="Theme"
                  options={THEMES}
                  value={settings.theme}
                  onChange={(theme) => update({ theme })}
                />
              }
            />
            <Toggle
              title="Dyslexia-friendly font"
              meta="English text in OpenDyslexic; Greek and Hebrew keep their fonts"
              checked={settings.dyslexiaFont}
              onChange={(dyslexiaFont) => update({ dyslexiaFont })}
            />
            <div className="ml-row">
              <Slider
                className="flex-1"
                label="Text size"
                min={TEXT_SIZE.min}
                max={TEXT_SIZE.max}
                value={settings.textSize}
                format={(v) => `${v} px`}
                onChange={(textSize) => update({ textSize })}
              />
            </div>
          </Card>

          <Card flush aria-label="Reader">
            <CardHead>Reader</CardHead>
            <Toggle
              title="Red letters"
              meta="Show the words of Jesus in red"
              checked={settings.redLetters}
              onChange={(redLetters) => update({ redLetters })}
            />
            <Toggle
              title="Verse numbers"
              meta="Small numbers before each verse"
              checked={settings.verseNumbers}
              onChange={(verseNumbers) => update({ verseNumbers })}
            />
            <Toggle
              title="Headings"
              meta="Section headings above the text"
              checked={settings.headings}
              onChange={(headings) => update({ headings })}
            />
            <Toggle
              title="Verses on separate lines"
              meta="Start every verse on a new line"
              checked={settings.verseLines}
              onChange={(verseLines) => update({ verseLines })}
            />
            <Toggle
              title="Study marks"
              meta="Line below words that have Strong's data"
              checked={settings.studyMarks}
              onChange={(studyMarks) => update({ studyMarks })}
            />
            <Toggle
              title="Grammar"
              meta="The line below a verb also shows its tense and mood, or its form and stem"
              checked={settings.studyMarks && settings.grammarMarks}
              onChange={(grammarMarks) =>
                update(grammarMarks ? { grammarMarks, studyMarks: true } : { grammarMarks })
              }
            />
            <ListRow
              title="Grammar marks"
              meta="The shapes and colours of the lines, and what is marked"
              trailing={<ChangeMarks />}
            />
            <Toggle
              title="Quick lexicon"
              meta="With Study marks on, a word shows its meaning on hover or a first tap"
              checked={settings.quickLexicon}
              onChange={(quickLexicon) => update({ quickLexicon })}
            />
            <Toggle
              title="Version reference"
              meta="Interleaved view names the chapter and verse on each line; no effect in columns"
              checked={settings.versionReference}
              onChange={(versionReference) => update({ versionReference })}
            />
          </Card>

          <Card flush aria-label="Help">
            <CardHead>Help</CardHead>
            <ListRow
              title="How to use the app"
              meta="Reading, finding a passage, comparing versions, adding a Bible"
              trailing={
                <Link className="ml-btn" to="/help">
                  <span>Open help</span>
                </Link>
              }
            />
          </Card>
        </div>
        <aside className="page__aside" aria-label="Preview">
          <Preview settings={settings} />
        </aside>
      </div>
    </div>
  );
}
