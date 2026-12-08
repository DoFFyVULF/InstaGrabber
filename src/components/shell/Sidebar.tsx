import type { IconName } from "../../lib/icons";
import { Icon } from "../../lib/icons";
import { formatBytes } from "../../lib/format";
import type { AppView } from "../../lib/navigation";
import type { RecentLink } from "../../hooks/useRecentLinks";
import { MediaImage } from "../ui/MediaImage";
import { Logo } from "./Logo";

interface NavEntry {
  view: AppView;
  label: string;
  icon: IconName;
  matches: AppView[];
}

const NAV: NavEntry[] = [
  {
    view: "discover",
    label: "Library",
    icon: "layers",
    matches: ["discover", "profile", "post"],
  },
  { view: "downloads", label: "Downloads", icon: "download", matches: ["downloads"] },
  { view: "settings", label: "Settings", icon: "settings", matches: ["settings"] },
];

export function Sidebar({
  view,
  sessionConfigured,
  cacheBytes,
  cacheFiles,
  cacheLimitMb,
  activeDownloads,
  version,
  recents,
  onNavigate,
  onOpenRecent,
  onRemoveRecent,
  onClearRecents,
}: {
  view: AppView;
  sessionConfigured: boolean;
  cacheBytes: number;
  cacheFiles: number;
  cacheLimitMb: number;
  activeDownloads: number;
  version?: string;
  recents: RecentLink[];
  onNavigate: (view: AppView) => void;
  onOpenRecent: (input: string) => void;
  onRemoveRecent: (input: string) => void;
  onClearRecents: () => void;
}) {
  const limitBytes = Math.max(1, cacheLimitMb * 1024 * 1024);
  const ratio = Math.min(1, cacheBytes / limitBytes);

  return (
    <aside className="sidebar" aria-label="Application">
      {/* The traffic lights sit here on macOS; the strip also drags the window. */}
      <div className="sidebar__chrome" data-tauri-drag-region />

      <div className="sidebar__brand">
        <Logo size={16} />
        <span className="sidebar__name">InstaGrabber</span>
      </div>

      <nav className="sidebar__nav" aria-label="Views">
        {NAV.map((entry) => {
          const active = entry.matches.includes(view);
          return (
            <button
              key={entry.view}
              type="button"
              className="navitem"
              data-active={active || undefined}
              aria-current={active ? "page" : undefined}
              onClick={() => onNavigate(entry.view)}
            >
              <span className="navitem__icon">
                <Icon name={entry.icon} size={15} />
              </span>
              <span className="navitem__label">{entry.label}</span>
              {entry.view === "downloads" && activeDownloads > 0 && (
                <span className="navitem__count" aria-label={`${activeDownloads} running`}>
                  {activeDownloads}
                </span>
              )}
            </button>
          );
        })}
      </nav>

      {recents.length > 0 && (
        <div className="sidebar__section">
          <div className="sidebar__section-head">
            <span>Recent</span>
            <button
              type="button"
              className="sidebar__section-action"
              onClick={onClearRecents}
            >
              Clear
            </button>
          </div>
          <div className="sidebar__recents">
            {recents.map((link) => (
              <div key={link.input} className="recent-item">
                {link.avatarUrl ? (
                  <MediaImage
                    url={link.avatarUrl}
                    alt=""
                    className="recent-item__avatar"
                    eager
                  />
                ) : (
                  <span className="recent-item__glyph" aria-hidden>
                    <Icon name={link.kind === "profile" ? "user" : "grid"} size={10} />
                  </span>
                )}
                <button
                  type="button"
                  className="recent-item__open"
                  onClick={() => onOpenRecent(link.input)}
                  title={link.input}
                >
                  <span className="t-truncate">
                    {link.kind === "profile"
                      ? `@${link.username ?? "profile"}`
                      : link.shortcode ?? "Post"}
                  </span>
                </button>
                <button
                  type="button"
                  className="recent-item__remove"
                  aria-label={`Forget ${link.input}`}
                  onClick={() => onRemoveRecent(link.input)}
                >
                  <Icon name="x" size={10} />
                </button>
              </div>
            ))}
          </div>
        </div>
      )}

      <div className="sidebar__foot">
        <button
          type="button"
          className="sidebar__row"
          data-on={sessionConfigured || undefined}
          onClick={() => onNavigate("settings")}
          title={
            sessionConfigured
              ? "A session cookie is loaded. It is held in memory only."
              : "Without a session Instagram returns the newest posts only."
          }
        >
          <span className="sidebar__dot" />
          <span className="sidebar__row-label">
            {sessionConfigured ? "Session on" : "No session"}
          </span>
        </button>

        <button
          type="button"
          className="sidebar__row"
          data-high={ratio > 0.92 || undefined}
          onClick={() => onNavigate("settings")}
          title={`${cacheFiles} cached files, ${formatBytes(cacheBytes)} of ${cacheLimitMb} MB`}
        >
          <span className="sidebar__meter" aria-hidden>
            <span style={{ width: `${Math.round(ratio * 100)}%` }} />
          </span>
          <span className="sidebar__row-label">Cache</span>
          <span className="sidebar__row-value">{formatBytes(cacheBytes)}</span>
        </button>

        <div className="sidebar__row" aria-hidden>
          <span className="sidebar__row-label" style={{ paddingLeft: 14 }}>
            {version ? `Version ${version}` : "Development build"}
          </span>
        </div>
      </div>
    </aside>
  );
}
