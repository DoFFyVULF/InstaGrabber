import type { ReactNode } from "react";

import { cn } from "../../lib/cn";
import { Icon, type IconName } from "../../lib/icons";

export function Badge({
  children,
  tone = "neutral",
  icon,
  className,
}: {
  children: ReactNode;
  tone?: "neutral" | "ice" | "success" | "warning" | "danger";
  icon?: IconName;
  className?: string;
}) {
  return (
    <span className={cn("ui-badge", className)} data-tone={tone}>
      {icon && <Icon name={icon} size={11} />}
      {children}
    </span>
  );
}

export function Kbd({ children }: { children: ReactNode }) {
  return <kbd className="ui-kbd">{children}</kbd>;
}
