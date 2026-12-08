import { modLabel } from "../../lib/platform";
import type { Theme } from "../../hooks/useTheme";
import { Icon } from "../../lib/icons";
import { IconButton } from "../ui/IconButton";
import { Spinner } from "../ui/Spinner";

export interface WorkspaceStatus {
  tone: "idle" | "busy" | "error";
  label: string;
}

export function WorkspaceBar({
  title,
  subtitle,
  status,
  theme,
  onToggleTheme,
  onOpenPalette,
}: {
  title: string;
  subtitle?: string;
  status: WorkspaceStatus;
  theme: Theme;
  onToggleTheme: () => void;
  onOpenPalette: () => void;
}) {
  const nextTheme = theme === "dark" ? "light" : "dark";

  return (
    <header className="workspace__bar" data-tauri-drag-region>
      <div className="workspace__titles">
        <h1 className="workspace__title">{title}</h1>
        {subtitle && <span className="workspace__sub">{subtitle}</span>}
      </div>

      {status.tone !== "idle" && (
        <div
          className="workspace__status"
          data-tone={status.tone}
          role={status.tone === "error" ? "alert" : "status"}
        >
          {status.tone === "busy" && <Spinner size={9} />}
          <span className="t-truncate">{status.label}</span>
        </div>
      )}

      <div className="workspace__actions">
        <button
          type="button"
          className="ui-btn"
          data-variant="ghost"
          data-size="sm"
          onClick={onOpenPalette}
          aria-keyshortcuts="Meta+K Control+K"
          title={`Commands (${modLabel}K)`}
        >
          <Icon name="search" size={13} />
          <span className="ui-kbd">{modLabel}K</span>
        </button>
        <IconButton
          icon={nextTheme === "dark" ? "moon" : "sun"}
          label={`Use the ${nextTheme} theme`}
          size="sm"
          variant="ghost"
          onClick={onToggleTheme}
        />
      </div>
    </header>
  );
}
