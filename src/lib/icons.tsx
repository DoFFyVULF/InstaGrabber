import type { SVGProps } from "react";

import { cn } from "../lib/cn";

/**
 * A hand-tuned 24px icon set. Every glyph is stroke-based with round joins so
 * the chrome stays quiet next to the photography.
 */
const paths = {
  search: (
    <>
      <circle cx="10.75" cy="10.75" r="6.75" />
      <path d="M15.75 15.75 20.5 20.5" />
    </>
  ),
  discover: (
    <>
      <circle cx="12" cy="12" r="8.75" />
      <path d="m15.6 8.4-2.1 5.1-5.1 2.1 2.1-5.1z" />
    </>
  ),
  download: (
    <>
      <path d="M12 3.5v11.25" />
      <path d="m7.5 10.5 4.5 4.5 4.5-4.5" />
      <path d="M4.75 19.5h14.5" />
    </>
  ),
  image: (
    <>
      <rect x="3.25" y="4.25" width="17.5" height="15.5" rx="3" />
      <circle cx="8.6" cy="9.6" r="1.5" />
      <path d="m20.75 15.4-4.9-4.9-9.6 9.2" />
    </>
  ),
  video: (
    <>
      <rect x="3.25" y="4.75" width="17.5" height="14.5" rx="3" />
      <path d="m10.4 9.5 4.6 2.7-4.6 2.7z" fill="currentColor" stroke="none" />
    </>
  ),
  carousel: (
    <>
      <rect x="6.75" y="6.75" width="14.5" height="12.5" rx="2.5" />
      <path d="M3.5 16.25V6.5a2 2 0 0 1 2-2h11" />
    </>
  ),
  settings: (
    <>
      <path d="M4 7.25h6.5M15.25 7.25H20" />
      <path d="M4 16.75h3.5M12.25 16.75H20" />
      <circle cx="12.9" cy="7.25" r="2.35" />
      <circle cx="9.9" cy="16.75" r="2.35" />
    </>
  ),
  check: <path d="m4.75 12.5 4.7 4.7 9.8-10.4" />,
  "check-circle": (
    <>
      <circle cx="12" cy="12" r="8.75" />
      <path d="m8.4 12.2 2.4 2.4 4.8-5.1" />
    </>
  ),
  x: <path d="M6 6l12 12M18 6 6 18" />,
  "x-circle": (
    <>
      <circle cx="12" cy="12" r="8.75" />
      <path d="m9.25 9.25 5.5 5.5M14.75 9.25l-5.5 5.5" />
    </>
  ),
  refresh: (
    <>
      <path d="M19.5 12a7.5 7.5 0 1 1-2.35-5.42" />
      <path d="M19.75 4.5v4.25H15.5" />
    </>
  ),
  link: (
    <>
      <path d="M10.2 13.8a3.75 3.75 0 0 0 5.3 0l3-3a3.75 3.75 0 0 0-5.3-5.3l-1.4 1.4" />
      <path d="M13.8 10.2a3.75 3.75 0 0 0-5.3 0l-3 3a3.75 3.75 0 0 0 5.3 5.3l1.4-1.4" />
    </>
  ),
  "arrow-up-right": (
    <>
      <path d="M7.5 16.5 16.5 7.5" />
      <path d="M9.25 7.5h7.25v7.25" />
    </>
  ),
  "arrow-down-left": (
    <>
      <path d="M16.5 7.5 7.5 16.5" />
      <path d="M14.75 16.5H7.5V9.25" />
    </>
  ),
  "arrow-left": (
    <>
      <path d="M19 12H5.5" />
      <path d="m11 5.5-6 6.5 6 6.5" />
    </>
  ),
  "arrow-right": (
    <>
      <path d="M5 12h13.5" />
      <path d="m13 5.5 6 6.5-6 6.5" />
    </>
  ),
  folder: (
    <>
      <path d="M3.5 7.5A2.5 2.5 0 0 1 6 5h3.1c.6 0 1.2.22 1.65.62l1.1.98c.44.4 1.02.62 1.63.62H18a2.5 2.5 0 0 1 2.5 2.5v6.78A2.5 2.5 0 0 1 18 19H6a2.5 2.5 0 0 1-2.5-2.5z" />
    </>
  ),
  database: (
    <>
      <ellipse cx="12" cy="6.4" rx="7.25" ry="2.9" />
      <path d="M4.75 6.4v11.2c0 1.6 3.25 2.9 7.25 2.9s7.25-1.3 7.25-2.9V6.4" />
      <path d="M4.75 12c0 1.6 3.25 2.9 7.25 2.9s7.25-1.3 7.25-2.9" />
    </>
  ),
  trash: (
    <>
      <path d="M4.75 6.75h14.5" />
      <path d="M9.25 4.25h5.5l.75 2.5h-7z" />
      <path d="M6.75 6.75 7.6 19a1.5 1.5 0 0 0 1.5 1.35h5.8A1.5 1.5 0 0 0 16.4 19l.85-12.25" />
      <path d="M10.5 10.5v6M13.5 10.5v6" />
    </>
  ),
  lock: (
    <>
      <rect x="4.75" y="10.25" width="14.5" height="10" rx="2.5" />
      <path d="M8 10.25V7.5a4 4 0 0 1 8 0v2.75" />
      <path d="M12 14.5v1.75" />
    </>
  ),
  key: (
    <>
      <circle cx="8.5" cy="15.5" r="3.25" />
      <path d="m10.9 13.1 7.6-7.6M15.75 8.25l2 2M18 6l2 2" />
    </>
  ),
  alert: (
    <>
      <path d="M12 4.25 21 19.75H3z" />
      <path d="M12 9.5v4.75M12 17.1v.15" />
    </>
  ),
  info: (
    <>
      <circle cx="12" cy="12" r="8.75" />
      <path d="M12 11v5.25M12 7.9v.15" />
    </>
  ),
  sun: (
    <>
      <circle cx="12" cy="12" r="4.1" />
      <path d="M12 3.1v1.9M12 19v1.9M4.8 4.8l1.35 1.35M17.85 17.85l1.35 1.35M3.1 12h1.9M19 12h1.9M4.8 19.2l1.35-1.35M17.85 6.15 19.2 4.8" />
    </>
  ),
  moon: (
    <path d="M20.1 14.2A8.4 8.4 0 0 1 9.8 3.9a8.6 8.6 0 1 0 10.3 10.3Z" />
  ),
  eye: (
    <>
      <path d="M2.75 12S6.25 5.75 12 5.75 21.25 12 21.25 12 17.75 18.25 12 18.25 2.75 12 2.75 12Z" />
      <circle cx="12" cy="12" r="2.9" />
    </>
  ),
  "chevron-down": <path d="m6.5 9.5 5.5 5.5 5.5-5.5" />,
  "chevron-right": <path d="m9.5 6.5 5.5 5.5-5.5 5.5" />,
  "chevron-left": <path d="m14.5 6.5-5.5 5.5 5.5 5.5" />,
  plus: <path d="M12 5v14M5 12h14" />,
  minus: <path d="M5 12h14" />,
  "more-horizontal": (
    <>
      <circle cx="5.5" cy="12" r="1.35" fill="currentColor" stroke="none" />
      <circle cx="12" cy="12" r="1.35" fill="currentColor" stroke="none" />
      <circle cx="18.5" cy="12" r="1.35" fill="currentColor" stroke="none" />
    </>
  ),
  copy: (
    <>
      <rect x="8.75" y="8.75" width="11.5" height="11.5" rx="2.25" />
      <path d="M15.25 8.75v-2A2.5 2.5 0 0 0 12.75 4.25h-6A2.5 2.5 0 0 0 4.25 6.75v6a2.5 2.5 0 0 0 2.5 2.5h2" />
    </>
  ),
  clipboard: (
    <>
      <rect x="5.25" y="4.75" width="13.5" height="16" rx="2.75" />
      <path d="M9.25 4.75v-1.5h5.5v1.5" />
      <path d="M9 11h6M9 14.5h4" />
    </>
  ),
  play: (
    <path
      d="M8.75 6.2c0-.85.92-1.38 1.66-.96l8.1 4.67c.74.43.74 1.5 0 1.93l-8.1 4.67c-.74.42-1.66-.11-1.66-.96z"
      fill="currentColor"
      stroke="none"
    />
  ),
  heart: (
    <path d="M12 20.1S3.9 15.4 3.9 9.6A4.1 4.1 0 0 1 12 7.15a4.1 4.1 0 0 1 8.1 2.45c0 5.8-8.1 10.5-8.1 10.5Z" />
  ),
  comment: (
    <path d="M20.5 12.2c0 4.1-3.8 7.4-8.5 7.4a9.8 9.8 0 0 1-2.6-.35L4.5 20.6l1.2-3.55A7 7 0 0 1 3.5 12.2c0-4.1 3.8-7.4 8.5-7.4s8.5 3.3 8.5 7.4Z" />
  ),
  stop: <rect x="7" y="7" width="10" height="10" rx="1.75" />,
  clock: (
    <>
      <circle cx="12" cy="12" r="8.75" />
      <path d="M12 7.5V12l3 1.9" />
    </>
  ),
  grid: (
    <>
      <rect x="4" y="4" width="6.5" height="6.5" rx="1.6" />
      <rect x="13.5" y="4" width="6.5" height="6.5" rx="1.6" />
      <rect x="4" y="13.5" width="6.5" height="6.5" rx="1.6" />
      <rect x="13.5" y="13.5" width="6.5" height="6.5" rx="1.6" />
    </>
  ),
  layers: (
    <>
      <path d="m12 3.75 8.25 4.4L12 12.55 3.75 8.15z" />
      <path d="m4.25 12.3 7.75 4.15 7.75-4.15" />
      <path d="m4.25 16.2 7.75 4.15 7.75-4.15" />
    </>
  ),
  "external-link": (
    <>
      <path d="M13.5 4.75h5.75V10.5" />
      <path d="m19.25 4.75-8.5 8.5" />
      <path d="M18.5 14.25v3.5a2.5 2.5 0 0 1-2.5 2.5H6.5a2.5 2.5 0 0 1-2.5-2.5V8a2.5 2.5 0 0 1 2.5-2.5h3.5" />
    </>
  ),
  shield: (
    <>
      <path d="M12 3.5c2 1.25 4.25 1.9 6.5 2.05v5.4c0 4.1-2.6 7.3-6.5 9.55-3.9-2.25-6.5-5.45-6.5-9.55v-5.4c2.25-.15 4.5-.8 6.5-2.05Z" />
      <path d="m9.4 12.1 1.9 1.9 3.6-3.9" />
    </>
  ),
  camera: (
    <>
      <path d="M3.5 8.75A2.75 2.75 0 0 1 6.25 6h1.2l1.1-1.75h6.9L16.55 6h1.2a2.75 2.75 0 0 1 2.75 2.75v8A2.75 2.75 0 0 1 17.75 19.5H6.25a2.75 2.75 0 0 1-2.75-2.75z" />
      <circle cx="12" cy="12.6" r="3.6" />
    </>
  ),
  user: (
    <>
      <circle cx="12" cy="8" r="3.9" />
      <path d="M4.9 20.1c.7-3.5 3.55-5.6 7.1-5.6s6.4 2.1 7.1 5.6" />
    </>
  ),
  "arrow-down-tray": (
    <>
      <path d="M12 4v10.5" />
      <path d="m7.75 10.25 4.25 4.25 4.25-4.25" />
      <path d="M4.5 19.5h15" />
    </>
  ),
  command: (
    <>
      <path d="M9 6.5a2.5 2.5 0 1 0-2.5 2.5H9m0-2.5V9m0-2.5h6M9 9h6m0-2.5A2.5 2.5 0 1 1 17.5 9H15m0 0v6m0-6H9m6 6v2.5A2.5 2.5 0 1 0 17.5 15H15m0 0H9m0 0v2.5A2.5 2.5 0 1 1 6.5 15H9" />
    </>
  ),
} as const;

export type IconName = keyof typeof paths;

interface IconProps extends Omit<SVGProps<SVGSVGElement>, "name"> {
  name: IconName;
  size?: number;
  strokeWidth?: number;
}

export function Icon({
  name,
  size = 18,
  strokeWidth = 1.6,
  className,
  ...rest
}: IconProps) {
  return (
    <svg
      viewBox="0 0 24 24"
      width={size}
      height={size}
      fill="none"
      stroke="currentColor"
      strokeWidth={strokeWidth}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      focusable="false"
      className={cn("icon", className)}
      {...rest}
    >
      {paths[name]}
    </svg>
  );
}
