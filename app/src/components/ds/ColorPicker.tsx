import { ColorPicker as Ark, parseColor } from "@ark-ui/react/color-picker";
import { useEffect, useState } from "react";
import { cssOf, faintOn, SWATCHES } from "./colour";

/** The colour as `#rrggbb` for the picker's area: a swatch's value on this page. */
function hexNow(colour: string): string {
  if (colour.startsWith("#")) return colour;
  const name = colour === "ink" ? "--ink" : `--gram-${colour}`;
  const value = getComputedStyle(document.documentElement).getPropertyValue(name).trim();
  return /^#[\da-f]{6}$/i.test(value) ? value : "#26231c";
}

/**
 * Chooses a line's colour: the tested swatches first, then any other by area, hue or hex.
 * `value` is a swatch's name or `#rrggbb`.
 */
export function ColorPicker({
  label,
  value,
  onChange,
}: {
  label: string;
  value: string;
  onChange: (colour: string) => void;
}) {
  const name = SWATCHES.find((s) => s.id === value)?.name ?? value;
  const warning = faintOn(value);
  // The area follows the pointer here; the choice is saved when it is let go.
  const [color, setColor] = useState(() => parseColor(hexNow(value)));
  useEffect(() => setColor(parseColor(hexNow(value))), [value]);
  return (
    <Ark.Root
      value={color}
      onValueChange={(d) => setColor(d.value)}
      onValueChangeEnd={(d) => onChange(d.value.toString("hex").toLowerCase())}
      positioning={{ placement: "bottom-end" }}
      lazyMount
      unmountOnExit
    >
      <Ark.Label className="sr-only">{label}</Ark.Label>
      <Ark.Control>
        <Ark.Trigger className="ml-select__trigger min-w-[150px]" aria-label={name}>
          <span aria-hidden="true" className="ml-colour" style={{ background: cssOf(value) }} />
          <span className="truncate">{name}</span>
        </Ark.Trigger>
      </Ark.Control>
      <Ark.Positioner>
        <Ark.Content className="ml-menu ml-colours">
          <fieldset className="m-0 grid grid-cols-4 gap-2 border-0 p-0">
            <legend className="sr-only">Tested colours</legend>
            {SWATCHES.map((s) => (
              <button
                key={s.id}
                type="button"
                className="ml-colour ml-colour--pick"
                aria-label={s.name}
                title={s.name}
                aria-pressed={value === s.id}
                style={{ background: cssOf(s.id) }}
                onClick={() => onChange(s.id)}
              />
            ))}
          </fieldset>
          <Ark.Area className="ml-colours__area">
            <Ark.AreaBackground className="ml-colours__fill" />
            <Ark.AreaThumb className="ml-colours__thumb" />
          </Ark.Area>
          <Ark.ChannelSlider channel="hue" className="ml-colours__hue">
            <Ark.ChannelSliderTrack className="ml-colours__fill" />
            <Ark.ChannelSliderThumb className="ml-colours__thumb" />
          </Ark.ChannelSlider>
          <div className="ml-field">
            <Ark.ChannelInput channel="hex" aria-label="Hex colour" />
          </div>
          {warning ? (
            <p role="status" className="m-0 text-[13px] text-[var(--danger)]">
              {warning}
            </p>
          ) : null}
        </Ark.Content>
      </Ark.Positioner>
    </Ark.Root>
  );
}
