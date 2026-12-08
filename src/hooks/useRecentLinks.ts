import { useCallback, useMemo, useState } from "react";

export interface RecentLink {
  input: string;
  kind: "profile" | "post";
  username?: string;
  fullName?: string;
  avatarUrl?: string;
  shortcode?: string;
  at: number;
}

const STORAGE_KEY = "instagrabber.recentLinks.v1";
const MAX_RECENTS = 6;

function readStorage(): RecentLink[] {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw) as unknown;
    if (!Array.isArray(parsed)) return [];
    return parsed
      .filter(
        (item): item is RecentLink =>
          typeof item === "object" &&
          item !== null &&
          typeof (item as RecentLink).input === "string",
      )
      .slice(0, MAX_RECENTS);
  } catch {
    return [];
  }
}

function writeStorage(links: RecentLink[]) {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(links));
  } catch {
    /* Recents are a convenience, never a requirement. */
  }
}

export function useRecentLinks() {
  const [recents, setRecents] = useState<RecentLink[]>(readStorage);

  const add = useCallback((link: Omit<RecentLink, "at">) => {
    setRecents((current) => {
      const next = [
        { ...link, at: Date.now() },
        ...current.filter((item) => item.input !== link.input),
      ].slice(0, MAX_RECENTS);
      writeStorage(next);
      return next;
    });
  }, []);

  const remove = useCallback((input: string) => {
    setRecents((current) => {
      const next = current.filter((item) => item.input !== input);
      writeStorage(next);
      return next;
    });
  }, []);

  const clear = useCallback(() => {
    writeStorage([]);
    setRecents([]);
  }, []);

  return useMemo(
    () => ({ recents, add, remove, clear }),
    [add, clear, recents, remove],
  );
}
