import { motion } from "motion/react";
import { useId } from "react";

import { cn } from "../../lib/cn";

export interface SegmentOption<T extends string> {
  value: T;
  label: string;
  count?: number;
}

/**
 * A filter switch, not a tab strip: the buttons toggle a value rather than
 * swapping panels, so they expose `aria-pressed` instead of tab semantics.
 */
export function Segmented<T extends string>({
  options,
  value,
  onChange,
  label,
  className,
}: {
  options: Array<SegmentOption<T>>;
  value: T;
  onChange: (value: T) => void;
  label: string;
  className?: string;
}) {
  const groupId = useId();
  return (
    <div className={cn("ui-segmented", className)} role="group" aria-label={label}>
      {options.map((option) => {
        const active = option.value === value;
        return (
          <button
            key={option.value}
            type="button"
            aria-pressed={active}
            className="ui-segmented__item"
            data-active={active || undefined}
            onClick={() => onChange(option.value)}
          >
            {active && (
              <motion.span
                layoutId={`segmented-active-${groupId}`}
                className="ui-segmented__active"
                transition={{ type: "spring", stiffness: 480, damping: 40 }}
              />
            )}
            <span className="ui-segmented__label">{option.label}</span>
            {option.count != null && (
              <span className="ui-segmented__count">{option.count}</span>
            )}
          </button>
        );
      })}
    </div>
  );
}
