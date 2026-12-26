import type { ReactNode } from "react";
import { Icon } from "./Icon";
import type { IconName } from "./icons";

export function EmptyState({
  icon = "read",
  title,
  children,
  actions,
}: {
  icon?: IconName;
  title: string;
  children?: ReactNode;
  actions?: ReactNode;
}) {
  return (
    <div className="ml-empty">
      <span className="ml-empty__tile">
        <Icon name={icon} size={28} />
      </span>
      <h2 className="ml-empty__title">{title}</h2>
      {children ? <p className="ml-empty__text">{children}</p> : null}
      {actions ? <div className="flex flex-wrap justify-center gap-2">{actions}</div> : null}
    </div>
  );
}
