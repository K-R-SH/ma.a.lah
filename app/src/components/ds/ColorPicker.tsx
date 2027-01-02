import { ColorPicker as Ark, parseColor } from "@ark-ui/react/color-picker";
import { Portal } from "@ark-ui/react/portal";
import { useState } from "react";
import { PHONE, useMediaQuery } from "@/hooks/media";
import { Button } from "./Button";
import { cssOf, SWATCHES, seenOn } from "./colour";
import { Dialog } from "./Dialog";
import { Icon } from "./Icon";

export interface Swatch {
  id: string;
  name: string;
}

/** The colour as `#rrggbb` for the picker's area: a swatch's value on this page. */
function hexNow(colour: string): string {
  if (colour.startsWith("#")) return colour;
  const name = colour === "ink" ? "--ink" : `--gram-${colour}`;
  const value = getComputedStyle(document.documentElement).getPropertyValue(name).trim();
  // A built style sheet writes `#000099` as `#009`.
  const full = value.replace(/^#([\da-f])([\da-f])([\da-f])$/i, "#$1$1$2$2$3$3");
  return /^#[\da-f]{6}$/i.test(full) ? full : "#26231c";
}

/** Any colour by area, hue or hex. It is taken only when the reader says so. */
function Custom({
  from,
  use,
  onUse,
  onSwatches,
}: {
  from: string;
  use: "line" | "tint";
  onUse: (colour: string) => void;
  onSwatches: () => void;
}) {
  const [start] = useState(() => hexNow(from).toLowerCase());
  const [color, setColor] = useState(() => parseColor(start));
  const hex = color.toString("hex").toLowerCase();
  // Left as it was, a named colour keeps its own value for each theme: nothing to warn of.
  const kept = hex === start && !from.startsWith("#");
  return (
    <Ark.Root inline value={color} onValueChange={(d) => setColor(d.value)}>
      <Ark.Content className="flex flex-col gap-3">
        <Ark.Area className="ml-colours__area">
          <Ark.AreaBackground className="ml-colours__fill" />
          <Ark.AreaThumb className="ml-colours__thumb" />
        </Ark.Area>
        <Ark.ChannelSlider channel="hue" className="ml-colours__hue">
          <Ark.ChannelSliderTrack className="ml-colours__fill" />
          <Ark.ChannelSliderThumb className="ml-colours__thumb" />
        </Ark.ChannelSlider>
        <div className="flex items-end gap-3">
          <div className="ml-field min-w-0 flex-1">
            <span aria-hidden="true" className="text-[13px] text-muted">
              Hex
            </span>
            <Ark.ChannelInput channel="hex" aria-label="Hex colour" />
          </div>
          <span
            aria-hidden="true"
            className="ml-colour ml-colour--pick"
            style={{ background: hex }}
          />
        </div>
        <p role="status" className="m-0 text-[13px] text-muted">
          {kept ? "A tested colour, for light and dark pages." : seenOn(hex, use)}
        </p>
        <div className="flex justify-between gap-3">
          <Button onClick={onSwatches}>Swatches</Button>
          <Button variant="primary" onClick={() => onUse(hex === start ? from : hex)}>
            Use colour
          </Button>
        </div>
      </Ark.Content>
    </Ark.Root>
  );
}

/** The tested colours first, and a way to any other. */
function Chooser({
  title,
  value,
  swatches,
  use,
  onChoose,
  onClose,
}: {
  title: string;
  value: string;
  swatches: readonly Swatch[];
  use: "line" | "tint";
  onChoose: (colour: string) => void;
  onClose: () => void;
}) {
  const phone = useMediaQuery(PHONE);
  const [custom, setCustom] = useState(false);
  const choose = (colour: string) => {
    onChoose(colour);
    onClose();
  };
  return (
    <Dialog title={title} bottom={phone} width={390} onClose={onClose}>
      <div className="flex flex-col gap-4 max-sm:px-4 max-sm:pb-4">
        {custom ? (
          <Custom from={value} use={use} onUse={choose} onSwatches={() => setCustom(false)} />
        ) : (
          <>
            <fieldset className="m-0 grid grid-cols-4 gap-x-2 gap-y-3 border-0 p-0">
              <legend className="sr-only">Tested colours</legend>
              {swatches.map((s) => (
                <button
                  key={s.id}
                  type="button"
                  className="flex cursor-pointer flex-col items-center gap-2 border-0 bg-transparent p-0 text-[13px] text-[var(--ink)]"
                  aria-pressed={value === s.id}
                  onClick={() => choose(s.id)}
                >
                  <span
                    aria-hidden="true"
                    className="ml-colour ml-colour--pick"
                    style={{
                      background: cssOf(s.id),
                      ...(value === s.id
                        ? { outline: "3px solid var(--highlight)", outlineOffset: 2 }
                        : {}),
                    }}
                  />
                  {s.name}
                </button>
              ))}
            </fieldset>
            <Button onClick={() => setCustom(true)}>Custom colour…</Button>
          </>
        )}
      </div>
    </Dialog>
  );
}

/**
 * A colour's square, which opens the choice of another. `value` is a swatch's name or `#rrggbb`.
 */
export function ColorPicker({
  label,
  title,
  value,
  onChange,
  swatches = SWATCHES,
  use = "line",
}: {
  label: string;
  /** The heading of the chooser. */
  title: string;
  value: string;
  onChange: (colour: string) => void;
  swatches?: readonly Swatch[];
  /** A tint is behind the words, so it is judged by the text on it. */
  use?: "line" | "tint";
}) {
  const [open, setOpen] = useState(false);
  const name = swatches.find((s) => s.id === value)?.name ?? value;
  return (
    <>
      <button
        type="button"
        className="ml-select__trigger !w-[68px] shrink-0"
        aria-label={`${label}: ${name}`}
        aria-haspopup="dialog"
        onClick={() => setOpen(true)}
      >
        <span aria-hidden="true" className="ml-colour" style={{ background: cssOf(value) }} />
        <Icon name="down" size={18} />
      </button>
      {open ? (
        <Portal>
          <Chooser
            title={title}
            value={value}
            swatches={swatches}
            use={use}
            onChoose={onChange}
            onClose={() => setOpen(false)}
          />
        </Portal>
      ) : null}
    </>
  );
}
