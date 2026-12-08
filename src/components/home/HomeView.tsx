import type { AppError } from "../../lib/errors";
import { modLabel } from "../../lib/platform";
import { pathTail } from "../../lib/format";
import { ErrorNotice } from "../ui/ErrorNotice";
import { Kbd } from "../ui/Badge";
import { FetchBar } from "./FetchBar";

/**
 * The starting screen. Not a landing page: the one field that matters, and the
 * two settings that decide what Instagram will hand back.
 */
export function HomeView({
  busyStage,
  error,
  lastInput,
  sessionConfigured,
  downloadDir,
  onFetch,
  onOpenSettings,
  onClipboardUnavailable,
}: {
  busyStage: string | null;
  error: AppError | null;
  lastInput?: string;
  sessionConfigured: boolean;
  downloadDir?: string;
  onFetch: (input: string) => void;
  onOpenSettings: () => void;
  onClipboardUnavailable: () => void;
}) {
  const busy = busyStage != null;

  return (
    <div className="home">
      <section className="home__start" aria-labelledby="home-heading">
        <h2 className="home__title" id="home-heading">
          Open a profile or a post
        </h2>
        <p className="home__lede">
          Paste a link, or type a handle. InstaGrabber keeps the largest
          rendition Instagram serves and writes it to your folder.
        </p>

        <FetchBar
          busy={busy}
          autoFocus
          onFetch={onFetch}
          onClipboardFailure={onClipboardUnavailable}
        />

        <p className="home__hint">
          <Kbd>{modLabel}</Kbd>
          <Kbd>V</Kbd>
          pastes from the clipboard
          <span className="home__hint-sep" />
          a bare <span className="home__code">@handle</span> is enough
        </p>

        {error && (
          <div className="home__error">
            <ErrorNotice
              error={error}
              onRetry={lastInput && !busy ? () => onFetch(lastInput) : undefined}
              onOpenSettings={onOpenSettings}
            />
          </div>
        )}
      </section>

      <aside className="home__side" aria-labelledby="home-setup">
        <h3 className="home__section" id="home-setup">
          This device
        </h3>

        <div className="setupcard">
          <button type="button" className="setuprow" onClick={onOpenSettings}>
            <span className="setuprow__top">
              <span className="setuprow__label">Session</span>
              <span
                className="setuprow__value"
                data-on={sessionConfigured || undefined}
              >
                <span className="setuprow__dot" />
                {sessionConfigured ? "Connected" : "Not connected"}
              </span>
            </span>
            <span className="setuprow__hint">
              {sessionConfigured
                ? "Full grid and pagination"
                : "Newest posts only"}
            </span>
          </button>

          <button type="button" className="setuprow" onClick={onOpenSettings}>
            <span className="setuprow__top">
              <span className="setuprow__label">Folder</span>
              <span className="setuprow__value setuprow__value--path">
                {downloadDir ? pathTail(downloadDir, 2) : "Loading"}
              </span>
            </span>
            <span className="setuprow__hint">Change in settings</span>
          </button>
        </div>

        <p className="home__note">
          Signed-out requests get the newest posts. A session cookie lets
          InstaGrabber page through the whole grid.
        </p>
      </aside>
    </div>
  );
}
