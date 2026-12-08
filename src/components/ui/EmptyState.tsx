import type { ReactNode } from "react";

import type { IconName } from "../../lib/icons";
import { Icon } from "../../lib/icons";
import { Button } from "./Button";

export function EmptyState({
  icon,
  title,
  message,
  action,
  children,
}: {
  icon: IconName;
  title: string;
  message?: string;
  action?: { label: string; icon?: IconName; onClick: () => void };
  children?: ReactNode;
}) {
  return (
    <div className="ui-empty">
      <span className="ui-empty__icon">
        <Icon name={icon} size={22} />
      </span>
      <h2 className="ui-empty__title">{title}</h2>
      {message && <p className="ui-empty__message">{message}</p>}
      {action && (
        <Button variant="secondary" icon={action.icon} onClick={action.onClick}>
          {action.label}
        </Button>
      )}
      {children}
    </div>
  );
}
