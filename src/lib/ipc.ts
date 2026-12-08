import { Channel, invoke } from "@tauri-apps/api/core";

import type {
  ActiveDownload,
  AppInfo,
  CachedMedia,
  CacheStats,
  ClearCacheResult,
  DownloadBatchRequest,
  DownloadEvent,
  FetchedTarget,
  Post,
  PostsPage,
  Profile,
  ResolvedInput,
  SessionStatus,
  SettingsPatch,
  SettingsUpdateResult,
  SettingsView,
} from "./types";

export * from "./types";

/**
 * Thin typed wrapper around the Rust command surface. UI code should depend on
 * this module rather than calling `invoke` directly, so a second interface
 * (or theme) can reuse the same contracts.
 */
export const ipc = {
  resolveInput(input: string) {
    return invoke<ResolvedInput>("resolve_input", { input });
  },

  fetchTarget(input: string, refresh = false) {
    return invoke<FetchedTarget>("fetch_target", { input, refresh });
  },

  fetchProfile(input: string, refresh = false) {
    return invoke<Profile>("fetch_profile", { input, refresh });
  },

  fetchProfilePosts(input: string, cursor?: string, refresh = false) {
    return invoke<PostsPage>("fetch_profile_posts", {
      input,
      cursor,
      refresh,
    });
  },

  fetchPost(input: string, refresh = false) {
    return invoke<Post>("fetch_post", { input, refresh });
  },

  /**
   * Fetches remote media into the local image cache and returns a filesystem
   * path. Convert it with `convertFileSrc` before using it in an `<img>`.
   */
  cacheImage(url: string) {
    return invoke<CachedMedia>("cache_image", { url });
  },

  getCacheStats() {
    return invoke<CacheStats>("get_cache_stats");
  },

  clearCache() {
    return invoke<ClearCacheResult>("clear_cache");
  },

  /**
   * Starts a download batch. Returns the job id immediately; progress arrives
   * through `onEvent`.
   */
  startDownload(
    request: DownloadBatchRequest,
    onEvent: (event: DownloadEvent) => void,
  ) {
    const channel = new Channel<DownloadEvent>();
    channel.onmessage = onEvent;
    return invoke<string>("start_download", { request, onEvent: channel });
  },

  cancelDownload(jobId: string) {
    return invoke<boolean>("cancel_download", { jobId });
  },

  activeDownloads() {
    return invoke<ActiveDownload[]>("active_downloads");
  },

  getSettings() {
    return invoke<SettingsView>("get_settings");
  },

  updateSettings(patch: SettingsPatch) {
    return invoke<SettingsUpdateResult>("update_settings", { patch });
  },

  getDefaultDownloadDir() {
    return invoke<string>("get_default_download_dir");
  },

  pickDownloadDirectory() {
    return invoke<string | null>("pick_download_directory");
  },

  /** Pass `null` to forget the in-memory Instagram session. */
  setInstagramSession(sessionId: string | null) {
    return invoke<SessionStatus>("set_instagram_session", { sessionId });
  },

  sessionStatus() {
    return invoke<SessionStatus>("session_status");
  },

  appInfo() {
    return invoke<AppInfo>("app_info");
  },
};
