import { cn } from "../../lib/cn";

export function ProgressBar({
  value,
  indeterminate = false,
  tone = "ice",
  className,
  label,
}: {
  /** 0 to 100 */
  value?: number;
  indeterminate?: boolean;
  tone?: "ice" | "success" | "danger";
  className?: string;
  label?: string;
}) {
  const clamped = Math.min(100, Math.max(0, value ?? 0));
  return (
    <div
      className={cn("ui-progress", className)}
      data-tone={tone}
      data-indeterminate={indeterminate || undefined}
      role="progressbar"
      aria-label={label}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={indeterminate ? undefined : Math.round(clamped)}
    >
      <span
        className="ui-progress__fill"
        style={indeterminate ? undefined : { width: `${clamped}%` }}
      />
    </div>
  );
}
