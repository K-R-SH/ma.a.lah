import { Dialog } from "@ark-ui/react/dialog";
import { Menu } from "@ark-ui/react/menu";
import { Portal } from "@ark-ui/react/portal";
import { useEffect, useRef } from "react";
import { Icon } from "@/components/ds/Icon";
import type { IconName } from "@/components/ds/icons";
import { PHONE, useMediaQuery } from "@/hooks/media";
import type { HighlightColour } from "@/ipc/types";

export const COLOURS: readonly HighlightColour[] = ["yellow", "green", "blue", "pink"];

/** One entry of the menu. Word study adds its own to the list. */
export type VerseMenuItem =
  | { id: string; label: string; icon: IconName; onSelect: () => void }
  | {
      id: "highlight";
      current: HighlightColour | undefined;
      /** `null` takes the highlight away. */
      onChoose: (colour: HighlightColour | null) => void;
    };

interface Props {
  /** The verse, as `John 3:9`. */
  title: string;
  /** The verse number that was pressed; the menu opens beside it. */
  anchor: HTMLElement;
  items: VerseMenuItem[];
  onClose: () => void;
}

/** What can be done with a verse: a menu beside its number, or on a phone a sheet. */
export function VerseMenu(props: Props) {
  const phone = useMediaQuery(PHONE);
  const { anchor } = props;
  useEffect(() => {
    anchor.setAttribute("aria-expanded", "true");
    return () => anchor.setAttribute("aria-expanded", "false");
  }, [anchor]);
  return phone ? <Sheet {...props} /> : <Popup {...props} />;
}

function Popup({ title, anchor, items, onClose }: Props) {
  // Back to the number first, so that what the choice opens returns the focus there too.
  const close = () => {
    anchor.focus();
    onClose();
  };
  const choose = (action: () => void) => () => {
    close();
    action();
  };
  return (
    <Menu.Root
      open
      onOpenChange={(e) => {
        if (!e.open) close();
      }}
      positioning={{
        placement: "bottom-start",
        getAnchorRect: () => anchor.getBoundingClientRect(),
      }}
    >
      {/* No portal: in the page, the menu stays inside the main landmark. */}
      <Menu.Positioner>
        <Menu.Content className="ml-menu ml-menu--list" aria-label={title}>
          <p className="label" style={{ padding: "8px 12px 4px" }}>
            {title}
          </p>
          {items.map((item) =>
            "onChoose" in item ? (
              <Menu.ItemGroup key={item.id}>
                <Menu.ItemGroupLabel className="ml-sws__label">Highlight</Menu.ItemGroupLabel>
                <div className="ml-sws">
                  {COLOURS.map((colour) => (
                    <Menu.Item
                      key={colour}
                      value={colour}
                      // A radio of the set: the one in use is checked.
                      role="menuitemradio"
                      aria-checked={item.current === colour}
                      aria-label={`Highlight ${colour}`}
                      className={`ml-swatch ml-hl--${colour}`}
                      onSelect={choose(() => item.onChoose(colour))}
                    />
                  ))}
                  <Menu.Item
                    value="no-highlight"
                    aria-label="Remove highlight"
                    className="ml-swatch ml-swatch--none"
                    disabled={!item.current}
                    onSelect={choose(() => item.onChoose(null))}
                  >
                    <Icon name="x" size={16} />
                  </Menu.Item>
                </div>
              </Menu.ItemGroup>
            ) : (
              <Menu.Item
                key={item.id}
                value={item.id}
                className="ml-menu__item"
                onSelect={choose(item.onSelect)}
              >
                <Icon name={item.icon} size={18} />
                <span>{item.label}</span>
              </Menu.Item>
            ),
          )}
        </Menu.Content>
      </Menu.Positioner>
    </Menu.Root>
  );
}

function Sheet({ title, anchor, items, onClose }: Props) {
  const ref = useRef<HTMLDivElement>(null);
  const choose = (action: () => void) => () => {
    anchor.focus();
    onClose();
    action();
  };
  return (
    <Dialog.Root
      open
      onOpenChange={(e) => {
        if (!e.open) onClose();
      }}
      initialFocusEl={() => ref.current}
      finalFocusEl={() => anchor}
    >
      <Portal>
        <Dialog.Positioner
          className="ml-overlay ml-overlay--sheet"
          style={{ pointerEvents: "auto" }}
        >
          <Dialog.Content className="ml-sheet" ref={ref} style={{ padding: "0 12px 16px" }}>
            <span className="ml-sheet__grab" aria-hidden="true" />
            <Dialog.Title className="label" style={{ padding: "12px 12px 4px" }}>
              {title}
            </Dialog.Title>
            {items.map((item) =>
              "onChoose" in item ? (
                <fieldset key={item.id} className="m-0 border-0 p-0">
                  <legend className="ml-sws__label">Highlight</legend>
                  <div className="ml-sws">
                    {COLOURS.map((colour) => (
                      <button
                        key={colour}
                        type="button"
                        aria-pressed={item.current === colour}
                        aria-label={`Highlight ${colour}`}
                        className={`ml-swatch ml-hl--${colour}`}
                        onClick={choose(() => item.onChoose(colour))}
                      />
                    ))}
                    <button
                      type="button"
                      aria-label="Remove highlight"
                      className="ml-swatch ml-swatch--none"
                      disabled={!item.current}
                      onClick={choose(() => item.onChoose(null))}
                    >
                      <Icon name="x" size={16} />
                    </button>
                  </div>
                </fieldset>
              ) : (
                <button
                  key={item.id}
                  type="button"
                  className="ml-menu__item"
                  onClick={choose(item.onSelect)}
                >
                  <Icon name={item.icon} size={18} />
                  <span>{item.label}</span>
                </button>
              ),
            )}
          </Dialog.Content>
        </Dialog.Positioner>
      </Portal>
    </Dialog.Root>
  );
}
