import { convertFileSrc } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";

import { ipc } from "./ipc";

/**
 * Local-first image loading.
 *
 * Remote CDN URLs are rendered immediately so the grid never waits, while the
 * Rust cache fetches a local copy in the background. Once the file exists the
 * component swaps to the asset-protocol URL, which makes repeat visits instant
 * and lets the gallery work with the cache instead of the network.
 */

const MAX_CONCURRENT = 4;
const results = new Map<string, string>();
const failures = new Set<string>();
const pending = new Map<string, Promise<string>>();

interface QueueEntry {
  url: string;
  resolve: (src: string) => void;
  reject: (cause: unknown) => void;
}

const queue: QueueEntry[] = [];
let active = 0;

function safeAssetSrc(path: string): string {
  try {
    return convertFileSrc(path);
  } catch {
    return path;
  }
}

function pump() {
  while (active < MAX_CONCURRENT && queue.length > 0) {
    const entry = queue.shift();
    if (!entry) break;
    active += 1;
    ipc
      .cacheImage(entry.url)
      .then((media) => {
        const src = safeAssetSrc(media.path);
        results.set(entry.url, src);
        entry.resolve(src);
      })
      .catch((cause: unknown) => {
        failures.add(entry.url);
        entry.reject(cause);
      })
      .finally(() => {
        pending.delete(entry.url);
        active -= 1;
        pump();
      });
  }
}

function enqueue(url: string): Promise<string> {
  const cached = results.get(url);
  if (cached) return Promise.resolve(cached);
  const inFlight = pending.get(url);
  if (inFlight) return inFlight;
  if (failures.has(url)) return Promise.reject(new Error("cache failed"));

  const promise = new Promise<string>((resolve, reject) => {
    queue.push({ url, resolve, reject });
    pump();
  });
  pending.set(url, promise);
  return promise;
}

export function primeCachedImage(url: string | undefined) {
  if (!url || results.has(url) || failures.has(url)) return;
  void enqueue(url).catch(() => undefined);
}

export function useCachedImage(
  url: string | undefined,
  enabled = true,
): string | undefined {
  const [src, setSrc] = useState<string | undefined>(() =>
    url ? results.get(url) : undefined,
  );

  useEffect(() => {
    if (!url) {
      setSrc(undefined);
      return;
    }
    const existing = results.get(url);
    setSrc(existing);
    if (!enabled || existing) return;

    let alive = true;
    enqueue(url)
      .then((value) => {
        if (alive) setSrc(value);
      })
      .catch(() => undefined);
    return () => {
      alive = false;
    };
  }, [enabled, url]);

  return src;
}
