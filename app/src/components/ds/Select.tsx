import { Select as ArkSelect, createListCollection } from "@ark-ui/react/select";
import { Fragment } from "react";
import { cn } from "@/lib/utils";
import { Icon } from "./Icon";

export interface SelectOption {
  value: string;
  label: string;
  disabled?: boolean;
  /** A line above it, which starts a new group of choices. */
  separated?: boolean;
}

/** A menu that says its choice, drawn by the app so that it looks the same as the rest of it. */
export function Select({
  label,
  value,
  onChange,
  options,
  chip,
  disabled,
  className,
}: {
  label: string;
  value: string;
  onChange: (value: string) => void;
  options: SelectOption[];
  /** The smaller form, as a phone shows it. */
  chip?: boolean;
  disabled?: boolean;
  className?: string;
}) {
  const chosen = options.find((o) => o.value === value);
  return (
    <ArkSelect.Root
      className={cn(chip ? "min-w-0 max-w-full" : "min-w-[170px]", className)}
      collection={createListCollection({ items: options })}
      value={[value]}
      onValueChange={(d) => {
        const next = d.value[0];
        if (next !== undefined) onChange(next);
      }}
      disabled={disabled ?? false}
      positioning={{ sameWidth: false }}
      lazyMount
      unmountOnExit
    >
      <ArkSelect.Label className="sr-only">{label}</ArkSelect.Label>
      <ArkSelect.Control>
        <ArkSelect.Trigger className={cn("ml-select__trigger", chip && "ml-select__trigger--chip")}>
          <span className="truncate">{chosen?.label}</span>
          <Icon name="down" size={18} />
        </ArkSelect.Trigger>
      </ArkSelect.Control>
      <ArkSelect.Positioner>
        <ArkSelect.Content className="ml-menu ml-menu--list">
          {options.map((o) => (
            <Fragment key={o.value}>
              {o.separated ? <div aria-hidden="true" className="ml-menu__sep" /> : null}
              <ArkSelect.Item item={o} className="ml-menu__item">
                <ArkSelect.ItemText>{o.label}</ArkSelect.ItemText>
                <ArkSelect.ItemIndicator className="ml-menu__check">
                  <Icon name="check" size={16} />
                </ArkSelect.ItemIndicator>
              </ArkSelect.Item>
            </Fragment>
          ))}
        </ArkSelect.Content>
      </ArkSelect.Positioner>
    </ArkSelect.Root>
  );
}
