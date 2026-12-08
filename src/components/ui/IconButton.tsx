import type { ButtonHTMLAttributes } from "react";

import { cn } from "../../lib/cn";
import type { IconName } from "../../lib/icons";
import { Icon } from "../../lib/icons";
import { Spinner } from "./Spinner";

export interface IconButtonProps
  extends Omit<ButtonHTMLAttributes<HTMLButtonElement>, "children"> {
  icon: IconName;
  label: string;
  size?: "sm" | "md" | "lg";
  variant?: "ghost" | "solid" | "outline";
  loading?: boolean;
  active?: boolean;
}

export function IconButton({
  icon,
  label,
  size = "md",
  variant = "ghost",
  loading = false,
  active = false,
  className,
  disabled,
  type = "button",
  ...rest
}: IconButtonProps) {
  const glyph = size === "sm" ? 14 : size === "lg" ? 19 : 16;
  return (
    <button
      type={type}
      className={cn("ui-icon-btn", className)}
      data-size={size}
      data-variant={variant}
      data-active={active || undefined}
      aria-label={label}
      title={label}
      disabled={disabled || loading}
      {...rest}
    >
      {loading ? <Spinner size={glyph} /> : <Icon name={icon} size={glyph} />}
    </button>
  );
}
