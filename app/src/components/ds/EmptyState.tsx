import type { ReactNode } from "react";
import { Icon } from "./Icon";
import type { IconName } from "./icons";

export function EmptyState({
  icon = "read",
  title,
  children,
}: {
  icon?: IconName;
  title: string;
  children?: ReactNode;
}) {
  return (
    <div className="ml-empty">
      <span className="ml-empty__tile">
        <Icon name={icon} size={28} />
      </span>
      <h2 className="ml-empty__title">{title}</h2>
      {children ? <p className="ml-empty__text">{children}</p> : null}
    </div>
  );
}
