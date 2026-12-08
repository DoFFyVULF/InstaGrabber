import type { MediaKind, Post, PostType } from "./types";

const compact = new Intl.NumberFormat(undefined, {
  notation: "compact",
  maximumFractionDigits: 1,
});

const integer = new Intl.NumberFormat(undefined, { maximumFractionDigits: 0 });

export function compactNumber(value: number | undefined | null): string {
  if (value == null || !Number.isFinite(value)) return "n/a";
  if (Math.abs(value) < 1000) return integer.format(value);
  return compact.format(value);
}

export function fullNumber(value: number | undefined | null): string {
  if (value == null || !Number.isFinite(value)) return "n/a";
  return integer.format(value);
}

export function formatBytes(bytes: number | undefined | null): string {
  if (bytes == null || !Number.isFinite(bytes) || bytes <= 0) return "0 B";
  const units = ["B", "KB", "MB", "GB", "TB"];
  const exponent = Math.min(
    units.length - 1,
    Math.floor(Math.log(bytes) / Math.log(1024)),
  );
  const value = bytes / 1024 ** exponent;
  const digits = value >= 100 || exponent === 0 ? 0 : value >= 10 ? 1 : 2;
  return `${value.toFixed(digits)} ${units[exponent]}`;
}

const relative = new Intl.RelativeTimeFormat(undefined, { numeric: "auto" });
const dateFormat = new Intl.DateTimeFormat(undefined, {
  day: "numeric",
  month: "short",
  year: "numeric",
});
const shortDateFormat = new Intl.DateTimeFormat(undefined, {
  day: "numeric",
  month: "short",
});

export function relativeDate(iso: string | undefined | null): string {
  if (!iso) return "";
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return "";
  const diffMs = date.getTime() - Date.now();
  const abs = Math.abs(diffMs);
  const minute = 60_000;
  const hour = 60 * minute;
  const day = 24 * hour;
  if (abs < minute) return "just now";
  if (abs < hour) return relative.format(Math.round(diffMs / minute), "minute");
  if (abs < day) return relative.format(Math.round(diffMs / hour), "hour");
  if (abs < 7 * day) return relative.format(Math.round(diffMs / day), "day");
  if (abs < 365 * day) return shortDateFormat.format(date);
  return dateFormat.format(date);
}

export function absoluteDate(iso: string | undefined | null): string {
  if (!iso) return "";
  const date = new Date(iso);
  return Number.isNaN(date.getTime()) ? "" : dateFormat.format(date);
}

export function formatClock(timestamp: number): string {
  return new Intl.DateTimeFormat(undefined, {
    hour: "2-digit",
    minute: "2-digit",
  }).format(new Date(timestamp));
}

export function resolution(width?: number, height?: number): string {
  if (!width || !height) return "Original";
  return `${integer.format(width)} × ${integer.format(height)}`;
}

export function mediaKindLabel(kind: MediaKind): string {
  return kind === "video" ? "Video" : "Photo";
}

export function postTypeLabel(type: PostType): string {
  switch (type) {
    case "carousel":
      return "Carousel";
    case "reel":
      return "Reel";
    case "video":
      return "Video";
    default:
      return "Photo";
  }
}

export function mediaCountLabel(post: Post): string {
  const count = post.media.length;
  if (count <= 1) return resolution(post.media[0]?.width, post.media[0]?.height);
  return `${count} items`;
}

export function shortcodeLabel(shortcode: string): string {
  return shortcode.length > 16 ? `${shortcode.slice(0, 15)}…` : shortcode;
}

export function pathTail(path: string, segments = 3): string {
  const parts = path.split(/[\\/]/).filter(Boolean);
  if (parts.length <= segments) return path;
  return `…/${parts.slice(-segments).join("/")}`;
}

/** Removes Instagram tracking params from a media URL for display purposes. */
export function prettyHost(url: string): string {
  try {
    return new URL(url).host.replace(/^www\./, "");
  } catch {
    return url;
  }
}

export function guessFileName(input: {
  username?: string;
  shortcode?: string;
  index?: number;
  kind: MediaKind;
}): string {
  const user = input.username?.replace(/[^\w.-]+/g, "_") || "instagram";
  const code = input.shortcode?.replace(/[^\w-]+/g, "") || "media";
  const index = String((input.index ?? 0) + 1).padStart(2, "0");
  return `${user}_${code}_${index}.${input.kind === "video" ? "mp4" : "jpg"}`;
}

export function plural(count: number, one: string, many = `${one}s`): string {
  return `${integer.format(count)} ${count === 1 ? one : many}`;
}
