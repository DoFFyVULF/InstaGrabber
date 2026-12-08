import { cn } from "../../lib/cn";

export function Logo({ size = 20, className }: { size?: number; className?: string }) {
  return (
    <svg
      viewBox="0 0 24 24"
      width={size}
      height={size}
      fill="none"
      className={cn("logo-mark", className)}
      aria-hidden="true"
      focusable="false"
    >
      <path
        d="M12 2.9 21.1 12 12 21.1 2.9 12Z"
        stroke="currentColor"
        strokeWidth="1.35"
        strokeLinejoin="round"
        opacity="0.55"
      />
      <path
        d="M12 7.1v7.4"
        stroke="currentColor"
        strokeWidth="1.5"
        strokeLinecap="round"
      />
      <path
        d="m8.9 11.4 3.1 3.1 3.1-3.1"
        stroke="currentColor"
        strokeWidth="1.5"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}
