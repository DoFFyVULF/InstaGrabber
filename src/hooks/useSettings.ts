import { useCallback, useEffect, useState } from "react";

import { toAppError, type AppError } from "../lib/errors";
import { ipc } from "../lib/ipc";
import type {
  CacheStats,
  SettingsPatch,
  SettingsUpdateResult,
  SettingsView,
} from "../lib/types";

/**
 * Owns the persisted settings and the media-cache stats. The status bar and the
 * settings view share the same instance so cache numbers never disagree.
 */
export function useAppSettings() {
  const [settings, setSettings] = useState<SettingsView | null>(null);
  const [cache, setCache] = useState<CacheStats | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<AppError | null>(null);

  const load = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const [nextSettings, nextCache] = await Promise.all([
        ipc.getSettings(),
        ipc.getCacheStats(),
      ]);
      setSettings(nextSettings);
      setCache(nextCache);
    } catch (cause) {
      setError(toAppError(cause));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  const save = useCallback(
    async (patch: SettingsPatch): Promise<SettingsUpdateResult> => {
      const result = await ipc.updateSettings(patch);
      setSettings(result.settings);
      return result;
    },
    [],
  );

  const refreshCache = useCallback(async () => {
    try {
      setCache(await ipc.getCacheStats());
    } catch {
      /* Cache stats are informational. */
    }
  }, []);

  const pickFolder = useCallback(async () => {
    const directory = await ipc.pickDownloadDirectory();
    if (!directory) return null;
    const result = await save({ downloadDir: directory });
    return result.settings.downloadDir;
  }, [save]);

  const resetFolder = useCallback(async () => {
    const result = await save({ resetDownloadDir: true });
    return result.settings.downloadDir;
  }, [save]);

  const clearCache = useCallback(async () => {
    const result = await ipc.clearCache();
    setCache(result.media);
    return result;
  }, []);

  return {
    settings,
    cache,
    loading,
    error,
    reload: load,
    save,
    pickFolder,
    resetFolder,
    clearCache,
    refreshCache,
  };
}
