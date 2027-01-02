import { Portal } from "@ark-ui/react/portal";
import { useState } from "react";
import { Button } from "@/components/ds/Button";
import { Dialog } from "@/components/ds/Dialog";
import { Icon } from "@/components/ds/Icon";
import { SegmentedControl } from "@/components/ds/SegmentedControl";
import { DEFAULT_STYLE } from "@/components/reader/grammarSets";
import {
  GreekColours,
  GreekLines,
  HebrewColours,
  HebrewLines,
  Nouns,
  VoiceAndSwap,
} from "@/components/reader/MarkRows";
import { MarksPreview } from "@/components/reader/MarksPreview";
import { SetBar } from "@/components/reader/SetBar";
import { PHONE, useMediaQuery } from "@/hooks/media";
import { useSettings, useUpdateSettings } from "@/hooks/queries";
import type { GrammarStyle } from "@/ipc/types";

type Language = "greek" | "hebrew" | "nouns";
/** A phone shows one Greek list at a time; a wide window shows two, and voice by itself. */
type View = "lines" | "colours" | "voice";

const LANGUAGES: { value: Language; label: string }[] = [
  { value: "greek", label: "Greek" },
  { value: "hebrew", label: "Hebrew" },
  { value: "nouns", label: "Nouns" },
];

const VIEWS: { value: View; label: string }[] = [
  { value: "lines", label: "Lines" },
  { value: "colours", label: "Colours" },
  { value: "voice", label: "Voice" },
];

function Lists({
  language,
  view,
  phone,
  style,
  onChange,
}: {
  language: Language;
  view: View;
  phone: boolean;
  style: GrammarStyle;
  onChange: (next: GrammarStyle) => void;
}) {
  const props = { style, onChange };
  if (language === "nouns") return <Nouns {...props} />;
  if (view === "voice") return <VoiceAndSwap {...props} />;
  if (phone && language === "greek") {
    return view === "lines" ? <GreekLines {...props} /> : <GreekColours {...props} />;
  }
  if (phone) {
    return (
      <>
        <HebrewColours {...props} />
        <HebrewLines {...props} />
      </>
    );
  }
  return (
    <div className="grid grid-cols-2 items-start gap-3">
      {language === "greek" ? (
        <>
          <GreekLines {...props} />
          <GreekColours {...props} />
        </>
      ) : (
        <>
          <HebrewLines {...props} />
          <HebrewColours {...props} />
        </>
      )}
    </div>
  );
}

function Editor({ onClose }: { onClose: () => void }) {
  const phone = useMediaQuery(PHONE);
  const settings = useSettings().data;
  const { update, error } = useUpdateSettings();
  const [language, setLanguage] = useState<Language>("greek");
  const [view, setView] = useState<View>("lines");
  if (!settings) return null;
  const style = settings.grammarStyle;
  const voice = view === "voice";
  return (
    <Dialog
      title="Grammar marks"
      width={760}
      sheet={phone}
      onClose={onClose}
      actions={
        <div className="flex w-full items-center gap-3 max-sm:px-4 max-sm:py-3">
          <Button variant="ghost" onClick={() => update({ grammarStyle: DEFAULT_STYLE })}>
            Reset to default
          </Button>
          <span className="flex-1" />
          {!phone && language !== "nouns" ? (
            <Button onClick={() => setView(voice ? "lines" : "voice")}>
              {voice ? "Lines and colours" : "Voice and swap…"}
            </Button>
          ) : null}
          <Button variant="primary" onClick={onClose}>
            Done
          </Button>
        </div>
      }
    >
      <div className="flex min-h-0 flex-1 flex-col gap-3 max-sm:overflow-y-auto max-sm:p-4 [&>*]:shrink-0">
        {error ? (
          <p role="alert" className="m-0 text-[var(--danger)]">
            That change was not saved: {error.message}
          </p>
        ) : null}
        <SetBar settings={settings} onChange={update} />
        <MarksPreview style={style} language={language} />
        <SegmentedControl
          label="What to mark"
          options={LANGUAGES}
          value={language}
          onChange={setLanguage}
          fill
        />
        {phone && language === "greek" ? (
          <SegmentedControl label="Greek" options={VIEWS} value={view} onChange={setView} fill />
        ) : null}
        <Lists
          language={language}
          // Voice belongs to the Greek tabs on a phone; it must not hide the Hebrew lists.
          view={phone && language === "hebrew" ? "lines" : view}
          phone={phone}
          style={style}
          onChange={(grammarStyle) => update({ grammarStyle })}
        />
      </div>
    </Dialog>
  );
}

/** What opens the Grammar marks screen: the key's button, or a row in Settings. */
export function ChangeMarks({ className, row }: { className?: string; row?: boolean }) {
  const [open, setOpen] = useState(false);
  const show = () => setOpen(true);
  return (
    <>
      {row ? (
        <button
          type="button"
          className="ml-row ml-row--link w-full cursor-pointer border-0 bg-transparent text-left"
          onClick={show}
        >
          <span className="ml-row__body">
            <span className="ml-row__title block">Grammar marks</span>
            <span className="ml-row__meta block">Change lines and colours</span>
          </span>
          <span className="ml-row__trail">
            <Icon name="right" size={18} />
          </span>
        </button>
      ) : (
        <Button size="sm" {...(className ? { className } : {})} onClick={show}>
          Change marks
        </Button>
      )}
      {open ? (
        // Out of the sticky bar, which would keep the dialog under the tab bar.
        <Portal>
          <Editor onClose={() => setOpen(false)} />
        </Portal>
      ) : null}
    </>
  );
}
