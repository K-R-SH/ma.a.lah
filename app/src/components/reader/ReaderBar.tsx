import type { ReactNode } from "react";
import { Link } from "react-router-dom";
import { Button, IconButton } from "@/components/ds/Button";
import { Icon } from "@/components/ds/Icon";
import { SegmentedControl } from "@/components/ds/SegmentedControl";
import { toaster } from "@/components/ds/Toaster";
import { type ViewChoice, ViewMenu } from "@/components/reader/ViewMenu";
import { useSettings, useUpdateSettings } from "@/hooks/queries";
import { useRail } from "@/hooks/rail";
import type { Place } from "@/ipc/types";
import { searchPath } from "@/lib/search";

/** The bar above the text: turn the page, go to a passage, change version, Study marks, settings. */
export function ReaderBar({
  title,
  module,
  previous,
  next,
  go,
  onGoTo,
  onVersion,
  layout,
  noWordData,
  noGrammar,
  below,
  view,
}: {
  /** Set when no verb on show has a known code: Grammar is dimmed, and says this when pressed. */
  noGrammar?: string | undefined;
  /** What stays on screen under the bar: the grammar key. */
  below?: ReactNode;
  /** The View menu (wide windows). Left out where Parallel is not offered. */
  view?: ViewChoice | undefined;
  title: string;
  module: string;
  previous: Place | null;
  next: Place | null;
  go: (to: Place) => void;
  onGoTo: () => void;
  /** Left out beside other versions, where each pane has its own version chip. */
  onVersion?: () => void;
  /**
   * Set when nothing on show has word data: Study marks are dimmed, and say this when pressed.
   * The person's setting stays as it is.
   */
  noWordData?: string | undefined;
  /** The Single and Parallel switch (wide windows). Left out where Parallel is not offered. */
  layout?: {
    parallel: boolean;
    /** Why Parallel cannot be turned on, or `null` when it can. */
    unavailable: string | null;
    onChange: (parallel: boolean) => void;
  };
}) {
  const settings = useSettings().data;
  const { update } = useUpdateSettings();
  const rail = useRail();
  return (
    <div data-bar className="sticky top-0 z-10">
      <header className="reader-bar flex min-h-[68px] items-center gap-1.5 border-b border-b-[var(--hairline)] bg-surface px-3 py-3 sm:flex-wrap sm:gap-[10px] sm:px-6">
        <span className="hidden sm:contents">
          <IconButton
            icon="panel"
            variant="ghost"
            label={rail.hidden ? "Show sidebar" : "Hide sidebar"}
            title={rail.hidden ? "Show sidebar" : "Hide sidebar"}
            aria-expanded={!rail.hidden}
            onClick={rail.toggle}
          />
          <IconButton
            icon="left"
            variant="secondary"
            label="Previous chapter"
            disabled={!previous}
            onClick={() => previous && go(previous)}
          />
        </span>
        <button
          type="button"
          aria-label={`${title}. Go to a passage`}
          onClick={onGoTo}
          className="inline-flex min-h-11 min-w-0 cursor-pointer items-center gap-2 rounded-[var(--radius-md)] border border-[var(--control-border)] bg-[var(--surface-raised)] px-3.5 text-[17px] leading-6 font-semibold text-ink shadow-[var(--shadow-1)]"
          style={{ fontFamily: "var(--font-display)" }}
        >
          <span className="truncate">{title}</span>
          <Icon name="down" size={16} />
        </button>
        <span className="hidden sm:contents">
          <IconButton
            icon="right"
            variant="secondary"
            label="Next chapter"
            disabled={!next}
            onClick={() => next && go(next)}
          />
        </span>
        {onVersion ? (
          <button
            type="button"
            className="ml-chip shrink-0 cursor-pointer"
            aria-label={`Version ${module}. Change version`}
            onClick={onVersion}
          >
            {module} <Icon name="down" size={14} />
          </button>
        ) : null}
        <div className="ml-auto flex shrink-0 items-center gap-1.5 sm:gap-[10px]">
          {layout ? (
            <span className="hidden sm:contents">
              <SegmentedControl
                label="Layout"
                // Beside the word study card the bar is narrow: the icons say it, the names stay for screen readers.
                labelClass="@max-[760px]:sr-only"
                value={layout.parallel ? "parallel" : "single"}
                onChange={(v) => layout.onChange(v === "parallel")}
                options={[
                  { value: "single", label: "Single", icon: "single" },
                  {
                    value: "parallel",
                    label: "Parallel",
                    icon: "columns",
                    disabled: layout.unavailable !== null,
                    ...(layout.unavailable ? { title: layout.unavailable } : {}),
                  },
                ]}
              />
            </span>
          ) : null}
          {view ? (
            <span className="hidden sm:contents">
              <ViewMenu {...view} />
            </span>
          ) : null}
          {settings ? (
            <IconButton
              icon="mark"
              label="Study marks"
              title={noWordData ?? "Study marks"}
              {...(noWordData
                ? // Not `disabled`: a press has to reach it, to be told why.
                  { "aria-disabled": true }
                : { "aria-pressed": settings.studyMarks })}
              onClick={() =>
                noWordData
                  ? toaster.create({ id: "no-word-data", type: "info", title: noWordData })
                  : update({ studyMarks: !settings.studyMarks })
              }
            />
          ) : null}
          {settings ? (
            <IconButton
              icon="lines"
              label="Grammar"
              title={noGrammar ?? "Grammar"}
              {...(noGrammar
                ? { "aria-disabled": true }
                : { "aria-pressed": settings.studyMarks && settings.grammarMarks })}
              onClick={() => {
                if (noGrammar) toaster.create({ id: "no-grammar", type: "info", title: noGrammar });
                else if (settings.studyMarks && settings.grammarMarks)
                  update({ grammarMarks: false });
                // The lines are Study marks' own, so Grammar brings them with it.
                else update({ grammarMarks: true, studyMarks: true });
              }}
            />
          ) : null}
          {/* A phone has Search in the bar below, and no room for both here. */}
          <span className="hidden sm:contents">
            <Link
              to={searchPath({ in: module })}
              className="ml-btn ml-btn--icon"
              aria-label="Search this Bible"
              title="Search this Bible"
            >
              <Icon name="search" />
            </Link>
          </span>
          <Link
            to="/settings"
            className="ml-btn ml-btn--icon"
            aria-label="Text and display settings"
            title="Text and display settings"
          >
            <Icon name="type" />
          </Link>
        </div>
      </header>
      {below}
    </div>
  );
}

/** On a phone the bar has no arrows: the chapter ends with the two ways on instead. */
export function EndPager({
  previous,
  next,
  nameOf,
  onGo,
}: {
  previous: Place | null;
  next: Place | null;
  nameOf: (osis: string) => string;
  onGo: (to: Place) => void;
}) {
  if (!previous && !next) return null;
  const nameFor = (p: Place) => `${nameOf(p.book)} ${p.chapter}`;
  return (
    <nav aria-label="Chapters" className="mt-9 flex gap-3 sm:hidden">
      {previous ? (
        <Button
          variant="secondary"
          icon="left"
          className="min-w-0 flex-1 justify-center"
          onClick={() => onGo(previous)}
        >
          {nameFor(previous)}
        </Button>
      ) : (
        <span className="flex-1" />
      )}
      {next ? (
        <Button className="min-w-0 flex-1 justify-center" onClick={() => onGo(next)}>
          <span className="inline-flex items-center gap-1.5">
            {nameFor(next)}
            <Icon name="right" size={18} />
          </span>
        </Button>
      ) : (
        <span className="flex-1" />
      )}
    </nav>
  );
}
