import { Popover } from "@ark-ui/react/popover";
import type { ReactNode } from "react";
import { IconButton } from "./Button";

/** An (i) button that shows a short explanation on a click, a tap or Enter. */
export function InfoPopover({ label, children }: { label: string; children: ReactNode }) {
  return (
    <Popover.Root positioning={{ placement: "bottom-end" }} lazyMount unmountOnExit>
      <Popover.Trigger asChild>
        <IconButton icon="info" label={label} size="sm" />
      </Popover.Trigger>
      <Popover.Positioner>
        <Popover.Content className="ml-card ml-card--raised ml-popover">
          <Popover.Title className="sr-only">{label}</Popover.Title>
          <Popover.Description>{children}</Popover.Description>
        </Popover.Content>
      </Popover.Positioner>
    </Popover.Root>
  );
}
