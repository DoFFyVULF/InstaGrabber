import { AnimatePresence } from "motion/react";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";

import { CommandPalette, type CommandAction } from "./components/command/CommandPalette";
import { DownloadsView } from "./components/downloads/DownloadsView";
import { HomeView } from "./components/home/HomeView";
import { PostInspector } from "./components/post/PostInspector";
import { PostView } from "./components/post/PostView";
import { ProfileSkeleton } from "./components/profile/ProfileSkeleton";
import { ProfileView, type PostFilter } from "./components/profile/ProfileView";
import { SettingsView } from "./components/settings/SettingsView";
import { Sidebar } from "./components/shell/Sidebar";
import { WorkspaceBar, type WorkspaceStatus } from "./components/shell/WorkspaceBar";
import { Button } from "./components/ui/Button";
import { ErrorNotice } from "./components/ui/ErrorNotice";
import { useHotkey } from "./hooks/useHotkeys";
import { useRecentLinks } from "./hooks/useRecentLinks";
import { useAppSettings } from "./hooks/useSettings";
import { useTheme } from "./hooks/useTheme";
import { useToast } from "./hooks/useToasts";
import { copyText, readClipboard } from "./lib/clipboard";
import { isActive, startBatch, useDownloads } from "./lib/downloads";
import { toAppError, type AppError } from "./lib/errors";
import { formatBytes } from "./lib/format";
import { ipc } from "./lib/ipc";
import type { AppView } from "./lib/navigation";
import type {
  AppInfo,
  DownloadItem,
  Post,
  Profile,
  SessionStatus,
} from "./lib/types";

import "./components/ui/ui.css";
import "./components/shell/shell.css";
import "./components/home/home.css";
import "./components/profile/profile.css";
import "./components/post/post.css";
import "./components/downloads/downloads.css";
import "./components/settings/settings.css";
import "./components/command/command.css";

interface BusyState {
  stage: string;
}

function profileUrl(username: string): string {
  return `https://www.instagram.com/${username}/`;
}

export default function App() {
  const toast = useToast();
  const recents = useRecentLinks();
  const settingsApi = useAppSettings();
  const downloads = useDownloads();
  const { theme, toggle: toggleTheme } = useTheme();

  const [view, setView] = useState<AppView>("discover");
  const [profile, setProfile] = useState<Profile | null>(null);
  const [profileInput, setProfileInput] = useState("");
  const [post, setPost] = useState<Post | null>(null);
  const [inspectorPost, setInspectorPost] = useState<Post | null>(null);
  const [busy, setBusy] = useState<BusyState | null>(null);
  const [error, setError] = useState<AppError | null>(null);
  const [appInfo, setAppInfo] = useState<AppInfo | null>(null);
  const [session, setSession] = useState<SessionStatus | null>(null);
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [filter, setFilter] = useState<PostFilter>("all");
  const [selectMode, setSelectMode] = useState(false);
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [loadingMore, setLoadingMore] = useState(false);
  const [refreshing, setRefreshing] = useState(false);
  const [lastInput, setLastInput] = useState("");

  const addRecent = recents.add;

  /* Bootstrap ----------------------------------------------------------- */

  useEffect(() => {
    let alive = true;
    ipc
      .appInfo()
      .then((info) => {
        if (alive) setAppInfo(info);
      })
      .catch(() => undefined);
    ipc
      .sessionStatus()
      .then((status) => {
        if (alive) setSession(status);
      })
      .catch(() => undefined);
    return () => {
      alive = false;
    };
  }, []);

  /* Fetching ------------------------------------------------------------ */

  const fetchInput = useCallback(
    async (raw: string, options?: { refresh?: boolean; silent?: boolean }) => {
      const input = raw.trim();
      if (!input) return;

      setError(null);
      setLastInput(input);
      if (options?.silent) {
        setRefreshing(true);
      } else {
        setBusy({ stage: "Reading the link" });
      }

      try {
        const resolved = await ipc.resolveInput(input);

        if (resolved.target.kind === "profile") {
          const username = resolved.target.username;
          setBusy({ stage: `Loading @${username}` });
          setProfileInput(input);

          if (!options?.silent) {
            setProfile(null);
            setPost(null);
            setInspectorPost(null);
            setView("profile");
            setFilter("all");
            setSelectMode(false);
            setSelected(new Set());
          }

          const nextProfile = await ipc.fetchProfile(
            input,
            options?.refresh ?? false,
          );
          setProfile(nextProfile);
          addRecent({
            input,
            kind: "profile",
            username: nextProfile.username,
            fullName: nextProfile.fullName,
            avatarUrl: nextProfile.profilePicUrl,
          });
        } else {
          setBusy({ stage: "Loading the post" });
          const nextPost = await ipc.fetchPost(input, options?.refresh ?? false);
          setPost(nextPost);
          setInspectorPost(null);
          setView("post");
          addRecent({
            input,
            kind: "post",
            username: nextPost.owner.username,
            fullName: nextPost.owner.fullName,
            shortcode: nextPost.shortcode,
            avatarUrl: nextPost.owner.avatarUrl,
          });
        }
      } catch (cause) {
        const next = toAppError(cause);
        setError(next);
        if (options?.silent) {
          toast({ tone: "error", title: next.title, message: next.message });
        }
      } finally {
        setBusy(null);
        setRefreshing(false);
      }
    },
    [addRecent, toast],
  );

  const refreshProfile = useCallback(() => {
    if (!profileInput) return;
    void fetchInput(profileInput, { refresh: true, silent: true });
  }, [fetchInput, profileInput]);

  /* Navigation ---------------------------------------------------------- */

  const goHome = useCallback(() => {
    setView("discover");
    setInspectorPost(null);
    setSelectMode(false);
    setSelected(new Set());
  }, []);

  const navigate = useCallback(
    (next: AppView) => {
      if (next === "discover") {
        goHome();
        return;
      }
      if (next === "profile") {
        setView(profile ? "profile" : "discover");
        return;
      }
      if (next === "post") {
        setView(post ? "post" : "discover");
        return;
      }
      setView(next);
      setInspectorPost(null);
    },
    [goHome, post, profile],
  );

  /* Selection ----------------------------------------------------------- */

  const toggleSelect = useCallback((postId: string) => {
    setSelected((current) => {
      const next = new Set(current);
      if (next.has(postId)) next.delete(postId);
      else next.add(postId);
      return next;
    });
  }, []);

  const selectAll = useCallback((ids: string[]) => setSelected(new Set(ids)), []);
  const clearSelection = useCallback(() => setSelected(new Set()), []);

  const toggleSelectMode = useCallback(() => {
    setSelectMode((current) => !current);
    setSelected(new Set());
  }, []);

  const changeFilter = useCallback((next: PostFilter) => {
    setFilter(next);
    setSelected(new Set());
  }, []);

  /* Pagination ---------------------------------------------------------- */

  const loadMore = useCallback(async () => {
    if (!profile || loadingMore || !profile.postsPage.endCursor) return;
    setLoadingMore(true);
    try {
      const page = await ipc.fetchProfilePosts(
        profileInput,
        profile.postsPage.endCursor,
      );
      setProfile((current) => {
        if (!current) return current;
        const seen = new Set(current.posts.map((item) => item.id));
        return {
          ...current,
          posts: [
            ...current.posts,
            ...page.posts.filter((item) => !seen.has(item.id)),
          ],
          postsPage: page.pageInfo,
        };
      });
    } catch (cause) {
      const next = toAppError(cause);
      toast({ tone: "error", title: next.title, message: next.message });
    } finally {
      setLoadingMore(false);
    }
  }, [loadingMore, profile, profileInput, toast]);

  /* Downloads ----------------------------------------------------------- */

  const downloadPosts = useCallback(
    (posts: Post[]) => {
      const items: DownloadItem[] = posts.flatMap((target) =>
        target.media.map((media, index) => ({
          mediaId: media.id,
          url: media.url,
          kind: media.kind,
          width: media.width,
          height: media.height,
          index,
          shortcode: target.shortcode,
          username: target.owner.username,
        })),
      );
      if (items.length === 0) return;

      const username = posts[0]?.owner.username;
      const single = posts.length === 1;
      startBatch(
        { items, username, groupByPost: !single },
        {
          title: single ? `@${username} · ${posts[0].shortcode}` : `@${username}`,
          subtitle: single
            ? `${items.length} ${items.length === 1 ? "item" : "items"} from one post`
            : `${posts.length} posts`,
          username,
        },
      );
      toast({
        tone: "success",
        title: "Download started",
        message: `${items.length} ${items.length === 1 ? "file" : "files"} queued. Progress is in Downloads.`,
      });
    },
    [toast],
  );

  const downloadMedia = useCallback(
    (target: Post, mediaIndex?: number) => {
      if (mediaIndex == null) {
        downloadPosts([target]);
        return;
      }
      const media = target.media[mediaIndex];
      if (!media) return;
      startBatch(
        {
          items: [
            {
              mediaId: media.id,
              url: media.url,
              kind: media.kind,
              width: media.width,
              height: media.height,
              index: mediaIndex,
              shortcode: target.shortcode,
              username: target.owner.username,
            },
          ],
          username: target.owner.username,
          shortcode: target.shortcode,
          groupByPost: false,
        },
        {
          title: `@${target.owner.username}`,
          subtitle: `${media.kind === "video" ? "Video" : "Photo"} ${mediaIndex + 1} of ${target.media.length}`,
          username: target.owner.username,
        },
      );
      toast({ tone: "success", title: "Download started" });
    },
    [downloadPosts, toast],
  );

  const copyLink = useCallback(
    async (url: string, label: string) => {
      const ok = await copyText(url);
      toast(
        ok
          ? { tone: "success", title: `${label} copied`, message: url }
          : { tone: "error", title: "Couldn't copy the link" },
      );
    },
    [toast],
  );

  /* Completion toasts --------------------------------------------------- */

  const seenFinished = useRef<Set<string> | null>(null);
  if (seenFinished.current === null) {
    seenFinished.current = new Set(
      downloads.jobs.filter((job) => !isActive(job)).map((job) => job.id),
    );
  }

  useEffect(() => {
    const seen = seenFinished.current;
    if (!seen) return;
    for (const job of downloads.jobs) {
      if (isActive(job) || seen.has(job.id)) continue;
      seen.add(job.id);
      if (job.status === "completed") {
        toast({
          tone: "success",
          title: "Download finished",
          message: `${job.completed} ${job.completed === 1 ? "file" : "files"}, ${formatBytes(job.totalBytes)}`,
        });
      } else if (job.status === "failed") {
        toast({
          tone: "error",
          title: "Download failed",
          message: job.error ?? "The batch could not be completed.",
        });
      }
    }
  }, [downloads.jobs, toast]);

  /* Palette ------------------------------------------------------------- */

  const copyDownloadFolder = useCallback(async () => {
    const directory = settingsApi.settings?.downloadDir;
    if (!directory) {
      toast({ tone: "info", title: "The download folder isn't loaded yet" });
      return;
    }
    const ok = await copyText(directory);
    toast(
      ok
        ? { tone: "success", title: "Folder path copied", message: directory }
        : { tone: "error", title: "Couldn't copy the folder path" },
    );
  }, [settingsApi.settings, toast]);

  const clearMediaCache = useCallback(async () => {
    try {
      await settingsApi.clearCache();
      toast({ tone: "success", title: "Media cache cleared" });
    } catch (cause) {
      const next = toAppError(cause);
      toast({ tone: "error", title: next.title, message: next.message });
    }
  }, [settingsApi, toast]);

  const pasteAndFetch = useCallback(async () => {
    const text = await readClipboard();
    if (!text) {
      toast({
        tone: "info",
        title: "The clipboard is empty",
        message: "Copy an Instagram link first.",
      });
      return;
    }
    await fetchInput(text);
  }, [fetchInput, toast]);

  const actions = useMemo<CommandAction[]>(() => {
    const list: CommandAction[] = [
      {
        id: "home",
        title: "Go to the library",
        group: "Navigate",
        icon: "layers",
        keywords: "home fetch link",
        run: goHome,
      },
      {
        id: "downloads",
        title: "Open downloads",
        group: "Navigate",
        icon: "download",
        run: () => setView("downloads"),
      },
      {
        id: "settings",
        title: "Open settings",
        group: "Navigate",
        icon: "settings",
        shortcut: ",",
        run: () => setView("settings"),
      },
      {
        id: "theme",
        title: `Switch to the ${theme === "dark" ? "light" : "dark"} theme`,
        group: "Appearance",
        icon: theme === "dark" ? "sun" : "moon",
        run: toggleTheme,
      },
      {
        id: "paste",
        title: "Paste a link and fetch it",
        group: "Actions",
        icon: "clipboard",
        keywords: "clipboard url",
        run: () => void pasteAndFetch(),
      },
      {
        id: "copy-folder",
        title: "Copy the download folder path",
        group: "Actions",
        icon: "folder",
        run: () => void copyDownloadFolder(),
      },
      {
        id: "clear-cache",
        title: "Clear the media cache",
        group: "Actions",
        icon: "trash",
        keywords: "storage thumbnails",
        run: () => void clearMediaCache(),
      },
    ];

    if (profile) {
      list.push(
        {
          id: "refresh-profile",
          title: "Reload this profile",
          group: "Profile",
          icon: "refresh",
          run: refreshProfile,
        },
        {
          id: "download-all",
          title: "Download every loaded post",
          group: "Profile",
          icon: "download",
          run: () => downloadPosts(profile.posts),
        },
        {
          id: "copy-profile",
          title: "Copy the profile link",
          group: "Profile",
          icon: "copy",
          run: () => void copyLink(profileUrl(profile.username), "Profile link"),
        },
      );
    }

    if (post && view === "post") {
      list.push({
        id: "download-post",
        title: "Download this post",
        group: "Post",
        icon: "download",
        run: () => downloadPosts([post]),
      });
    }

    if (inspectorPost) {
      list.push({
        id: "close-post",
        title: "Close the post preview",
        group: "Post",
        icon: "x",
        run: () => setInspectorPost(null),
      });
    }

    return list;
  }, [
    clearMediaCache,
    copyDownloadFolder,
    copyLink,
    downloadPosts,
    goHome,
    inspectorPost,
    pasteAndFetch,
    post,
    profile,
    refreshProfile,
    theme,
    toggleTheme,
    view,
  ]);

  /* Shortcuts ----------------------------------------------------------- */

  useHotkey("mod+k", () => setPaletteOpen((open) => !open), { allowInInput: true });
  useHotkey("mod+,", () => setView("settings"), { allowInInput: true });
  useHotkey("mod+1", goHome, { allowInInput: true });
  useHotkey("mod+2", () => setView("downloads"), { allowInInput: true });
  useHotkey("mod+3", () => setView("settings"), { allowInInput: true });

  useHotkey(
    "escape",
    () => {
      if (inspectorPost) {
        setInspectorPost(null);
        return;
      }
      if (selectMode) {
        setSelectMode(false);
        setSelected(new Set());
      }
    },
    { enabled: !paletteOpen },
  );

  /* Derived shell state ------------------------------------------------- */

  const activeDownloads = downloads.jobs.filter(isActive).length;
  const sessionConfigured = session?.configured ?? false;

  const status: WorkspaceStatus = busy
    ? { tone: "busy", label: busy.stage }
    : { tone: "idle", label: "Ready" };

  const title =
    view === "downloads"
      ? "Downloads"
      : view === "settings"
        ? "Settings"
        : view === "post"
          ? "Post"
          : "Library";

  const subtitle =
    view === "profile" && profile
      ? `@${profile.username}`
      : view === "post" && post
        ? `${post.owner.username} · ${post.media.length} ${post.media.length === 1 ? "item" : "items"}`
        : view === "downloads" && activeDownloads > 0
          ? `${activeDownloads} running`
          : undefined;

  const profileError =
    view === "profile" && !profile && !busy && error ? error : null;
  const showInspector = Boolean(inspectorPost) && view === "profile";

  return (
    <div className="app">
      <Sidebar
        view={view}
        sessionConfigured={sessionConfigured}
        cacheBytes={settingsApi.cache?.bytes ?? 0}
        cacheFiles={settingsApi.cache?.files ?? 0}
        cacheLimitMb={settingsApi.settings?.mediaCacheMaxMb ?? 512}
        activeDownloads={activeDownloads}
        version={appInfo?.version}
        recents={recents.recents}
        onNavigate={navigate}
        onOpenRecent={(input) => void fetchInput(input)}
        onRemoveRecent={recents.remove}
        onClearRecents={recents.clear}
      />

      <div className="workspace">
        <WorkspaceBar
          title={title}
          subtitle={subtitle}
          status={status}
          theme={theme}
          onToggleTheme={toggleTheme}
          onOpenPalette={() => setPaletteOpen(true)}
        />

        <main className="workspace__scroll">
          {view === "discover" && (
            <HomeView
              busyStage={busy?.stage ?? null}
              error={error}
              lastInput={lastInput}
              sessionConfigured={sessionConfigured}
              downloadDir={settingsApi.settings?.downloadDir}
              onFetch={(input) => void fetchInput(input)}
              onOpenSettings={() => setView("settings")}
              onClipboardUnavailable={() =>
                toast({
                  tone: "info",
                  title: "The clipboard is unavailable",
                  message: "Press ⌘V inside the field instead.",
                })
              }
            />
          )}

          {view === "profile" &&
            (profile ? (
              <ProfileView
                profile={profile}
                filter={filter}
                refreshing={refreshing}
                loadingMore={loadingMore}
                selectMode={selectMode}
                selected={selected}
                onFilterChange={changeFilter}
                onOpenPost={setInspectorPost}
                onDownloadPosts={downloadPosts}
                onSelectAll={selectAll}
                onClearSelection={clearSelection}
                onToggleSelectMode={toggleSelectMode}
                onToggleSelect={toggleSelect}
                onRefresh={refreshProfile}
                onCopyLink={() =>
                  void copyLink(profileUrl(profile.username), "Profile link")
                }
                onLoadMore={() => void loadMore()}
                onOpenSettings={() => setView("settings")}
              />
            ) : busy ? (
              <ProfileSkeleton />
            ) : (
              <div className="view">
                <header className="view__head">
                  <div className="view__heading">
                    <h2 className="view__title">Nothing loaded</h2>
                    <p className="view__sub">The last request did not finish.</p>
                  </div>
                </header>
                {profileError && (
                  <ErrorNotice
                    error={profileError}
                    onRetry={
                      lastInput ? () => void fetchInput(lastInput) : undefined
                    }
                    onOpenSettings={() => setView("settings")}
                  />
                )}
                <div className="view__actions" style={{ marginTop: 16 }}>
                  <Button variant="ghost" icon="arrow-left" onClick={goHome}>
                    Back to the library
                  </Button>
                </div>
              </div>
            ))}

          {view === "post" && post && (
            <PostView
              post={post}
              onDownload={downloadMedia}
              onCopyLink={(target) => void copyLink(target.permalink, "Post link")}
              onBack={goHome}
            />
          )}

          {view === "downloads" && <DownloadsView onBrowse={goHome} />}

          {view === "settings" && (
            <SettingsView
              settings={settingsApi.settings}
              cache={settingsApi.cache}
              loading={settingsApi.loading}
              error={settingsApi.error}
              session={session}
              appInfo={appInfo}
              onSave={settingsApi.save}
              onPickFolder={settingsApi.pickFolder}
              onResetFolder={settingsApi.resetFolder}
              onClearCache={settingsApi.clearCache}
              onReload={settingsApi.reload}
              onRefreshCache={settingsApi.refreshCache}
              onSessionChange={setSession}
            />
          )}
        </main>

        <AnimatePresence initial={false}>
          {showInspector && inspectorPost && (
            <PostInspector
              key={inspectorPost.id}
              post={inspectorPost}
              onClose={() => setInspectorPost(null)}
              onDownload={downloadMedia}
              onCopyLink={(target) => void copyLink(target.permalink, "Post link")}
            />
          )}
        </AnimatePresence>
      </div>

      <CommandPalette
        open={paletteOpen}
        actions={actions}
        onClose={() => setPaletteOpen(false)}
      />
    </div>
  );
}
