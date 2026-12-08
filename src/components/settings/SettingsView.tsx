import { useEffect, useRef, useState, type ReactNode } from "react";

import { useToast } from "../../hooks/useToasts";
import { toAppError, type AppError } from "../../lib/errors";
import { formatBytes } from "../../lib/format";
import { Icon } from "../../lib/icons";
import { ipc } from "../../lib/ipc";
import type {
  AppInfo,
  CacheStats,
  SessionStatus,
  SettingsPatch,
  SettingsUpdateResult,
  SettingsView,
} from "../../lib/types";
import { Badge } from "../ui/Badge";
import { Button } from "../ui/Button";
import { ErrorNotice } from "../ui/ErrorNotice";
import { ProgressBar } from "../ui/ProgressBar";
import { Spinner } from "../ui/Spinner";

export function SettingsView(props: {
  settings: SettingsView | null;
  cache: CacheStats | null;
  loading: boolean;
  error: AppError | null;
  session: SessionStatus | null;
  appInfo: AppInfo | null;
  onSave: (patch: SettingsPatch) => Promise<SettingsUpdateResult>;
  onPickFolder: () => Promise<string | null>;
  onResetFolder: () => Promise<string>;
  onClearCache: () => Promise<unknown>;
  onReload: () => void;
  onRefreshCache: () => Promise<void>;
  onSessionChange: (status: SessionStatus) => void;
}) {
  const {
    settings,
    cache,
    loading,
    error,
    session,
    appInfo,
    onSave,
    onPickFolder,
    onResetFolder,
    onClearCache,
    onReload,
    onRefreshCache,
    onSessionChange,
  } = props;
  const toast = useToast();

  const [busyAction, setBusyAction] = useState<string | null>(null);
  const [saved, setSaved] = useState(false);
  const [sessionValue, setSessionValue] = useState("");
  const [sessionBusy, setSessionBusy] = useState(false);
  const [confirmClear, setConfirmClear] = useState(false);
  const savedTimer = useRef<number | undefined>(undefined);
  const confirmTimer = useRef<number | undefined>(undefined);

  useEffect(
    () => () => {
      window.clearTimeout(savedTimer.current);
      window.clearTimeout(confirmTimer.current);
    },
    [],
  );

  function flashSaved() {
    setSaved(true);
    window.clearTimeout(savedTimer.current);
    savedTimer.current = window.setTimeout(() => setSaved(false), 1800);
  }

  async function commit(patch: SettingsPatch) {
    setBusyAction("save");
    try {
      await onSave(patch);
      flashSaved();
    } catch (cause) {
      const next = toAppError(cause);
      toast({ tone: "error", title: next.title, message: next.message });
    } finally {
      setBusyAction(null);
    }
  }

  async function chooseFolder() {
    setBusyAction("folder");
    try {
      const directory = await onPickFolder();
      if (directory) {
        flashSaved();
        toast({ tone: "success", title: "Folder updated", message: directory });
      }
    } catch (cause) {
      const next = toAppError(cause);
      toast({ tone: "error", title: next.title, message: next.message });
    } finally {
      setBusyAction(null);
    }
  }

  async function resetFolder() {
    setBusyAction("reset");
    try {
      await onResetFolder();
      flashSaved();
    } catch (cause) {
      const next = toAppError(cause);
      toast({ tone: "error", title: next.title, message: next.message });
    } finally {
      setBusyAction(null);
    }
  }

  function requestClearCache() {
    if (!confirmClear) {
      setConfirmClear(true);
      window.clearTimeout(confirmTimer.current);
      confirmTimer.current = window.setTimeout(() => setConfirmClear(false), 4000);
      return;
    }
    setConfirmClear(false);
    setBusyAction("cache");
    void onClearCache()
      .then(() => {
        toast({
          tone: "success",
          title: "Cache cleared",
          message: "Cached thumbnails and avatars were removed.",
        });
        void onRefreshCache();
      })
      .catch((cause: unknown) => {
        const next = toAppError(cause);
        toast({ tone: "error", title: next.title, message: next.message });
      })
      .finally(() => setBusyAction(null));
  }

  async function saveSession() {
    if (!sessionValue.trim()) return;
    setSessionBusy(true);
    try {
      const status = await ipc.setInstagramSession(sessionValue.trim());
      onSessionChange(status);
      setSessionValue("");
      toast({
        tone: "success",
        title: "Session connected",
        message: "Instagram requests use this cookie until you quit.",
      });
    } catch (cause) {
      const next = toAppError(cause);
      toast({ tone: "error", title: next.title, message: next.message });
    } finally {
      setSessionBusy(false);
    }
  }

  async function forgetSession() {
    setSessionBusy(true);
    try {
      const status = await ipc.setInstagramSession(null);
      onSessionChange(status);
      toast({ tone: "info", title: "Session forgotten" });
    } catch (cause) {
      const next = toAppError(cause);
      toast({ tone: "error", title: next.title, message: next.message });
    } finally {
      setSessionBusy(false);
    }
  }

  const cacheLimitBytes = Math.max(
    1,
    (settings?.mediaCacheMaxMb ?? 512) * 1024 * 1024,
  );
  const cachePercent = Math.min(
    100,
    ((cache?.bytes ?? 0) / cacheLimitBytes) * 100,
  );

  return (
    <div className="view settings">
      <div className="view__toolbar">
        <p className="view__sub">Preferences live on this device.</p>
        {busyAction || sessionBusy ? (
          <span className="settings__saved">
            <Spinner size={9} />
            Saving
          </span>
        ) : saved ? (
          <span className="settings__saved" data-done>
            <Icon name="check" size={11} />
            Saved
          </span>
        ) : null}
      </div>

      {error && <ErrorNotice error={error} onRetry={onReload} />}

      {loading && !settings ? (
        <div className="settings__loading" aria-busy="true">
          <span className="skeleton" style={{ height: 92 }} />
          <span className="skeleton" style={{ height: 92 }} />
        </div>
      ) : settings ? (
        <div className="settings__groups">
          <section className="sgroup" aria-labelledby="set-files">
            <h3 className="sgroup__title" id="set-files">
              Files
            </h3>
            <div className="spanel">
              <SetRow
                label="Download folder"
                hint="Every file is written here."
              >
                <div className="setpath">
                  <Icon name="folder" size={13} />
                  <span title={settings.downloadDir}>{settings.downloadDir}</span>
                </div>
                <div className="setrow__actions">
                  <Button
                    size="sm"
                    variant="secondary"
                    icon="folder"
                    loading={busyAction === "folder"}
                    onClick={() => void chooseFolder()}
                  >
                    Choose
                  </Button>
                  <Button
                    size="sm"
                    variant="ghost"
                    loading={busyAction === "reset"}
                    onClick={() => void resetFolder()}
                  >
                    Reset
                  </Button>
                </div>
              </SetRow>

              <SetRow
                label="Parallel transfers"
                hint="More connections are faster but Instagram rate-limits."
              >
                <Stepper
                  value={settings.downloadConcurrency}
                  min={1}
                  max={12}
                  label="Parallel transfers"
                  onCommit={(value) => void commit({ downloadConcurrency: value })}
                />
              </SetRow>
            </div>
          </section>

          <section className="sgroup" aria-labelledby="set-cache">
            <h3 className="sgroup__title" id="set-cache">
              Media cache
            </h3>
            <div className="spanel">
              <SetRow
                label="Usage"
                hint={`${cache?.files ?? 0} files cached for instant reloads.`}
              >
                <div className="setmeter">
                  <ProgressBar
                    value={cachePercent}
                    tone={cachePercent > 92 ? "danger" : "ice"}
                    label="Cache usage"
                  />
                  <span className="setmeter__label">
                    {formatBytes(cache?.bytes ?? 0)} of {settings.mediaCacheMaxMb} MB
                  </span>
                </div>
              </SetRow>

              <SetRow label="Ceiling" hint="Applies on the next launch.">
                <Stepper
                  value={settings.mediaCacheMaxMb}
                  min={128}
                  max={8192}
                  step={128}
                  unit="MB"
                  label="Cache ceiling"
                  onCommit={(value) => void commit({ mediaCacheMaxMb: value })}
                />
              </SetRow>

              <SetRow label="Clean up" hint="Removes every cached image.">
                <Button
                  size="sm"
                  variant={confirmClear ? "danger" : "secondary"}
                  icon="trash"
                  loading={busyAction === "cache"}
                  onClick={requestClearCache}
                >
                  {confirmClear
                    ? `Confirm, free ${formatBytes(cache?.bytes ?? 0)}`
                    : "Clear cache"}
                </Button>
              </SetRow>
            </div>
          </section>

          <section className="sgroup" aria-labelledby="set-session">
            <h3 className="sgroup__title" id="set-session">
              Instagram session
              {session?.configured ? (
                <Badge tone="success" icon="check">
                  Connected
                </Badge>
              ) : (
                <Badge>Not connected</Badge>
              )}
            </h3>
            <div className="spanel">
              <SetRow
                label="Session cookie"
                hint="Without one, Instagram returns only the newest posts."
              >
                <form
                  className="setsession"
                  onSubmit={(event) => {
                    event.preventDefault();
                    void saveSession();
                  }}
                >
                  <span className="setinput">
                    <Icon name="lock" size={12} />
                    <input
                      type="password"
                      value={sessionValue}
                      onChange={(event) => setSessionValue(event.target.value)}
                      placeholder="sessionid cookie value"
                      autoComplete="off"
                      spellCheck={false}
                      aria-label="Instagram sessionid cookie"
                    />
                  </span>
                  <Button
                    size="sm"
                    variant="primary"
                    type="submit"
                    loading={sessionBusy}
                    disabled={!sessionValue.trim()}
                  >
                    Save
                  </Button>
                  {session?.configured && (
                    <Button
                      size="sm"
                      variant="ghost"
                      icon="x"
                      disabled={sessionBusy}
                      onClick={() => void forgetSession()}
                    >
                      Forget
                    </Button>
                  )}
                </form>
              </SetRow>
              <SetRow
                label="Storage"
                hint="Held in memory for this run. Never written to disk."
              >
                <span className="setnote">
                  <Icon name="shield" size={12} />
                  Set <code>INSTAGRAM_SESSION_ID</code> before launch instead, if
                  you prefer.
                </span>
              </SetRow>
            </div>
          </section>

          <section className="sgroup" aria-labelledby="set-about">
            <h3 className="sgroup__title" id="set-about">
              About
            </h3>
            <div className="spanel">
              <dl className="setabout">
                <div>
                  <dt>Application</dt>
                  <dd>{appInfo?.name ?? "InstaGrabber"}</dd>
                </div>
                <div>
                  <dt>Version</dt>
                  <dd>{appInfo?.version ?? "dev"}</dd>
                </div>
                <div>
                  <dt>Tauri</dt>
                  <dd>{appInfo?.tauriVersion ?? "unknown"}</dd>
                </div>
                <div>
                  <dt>Platform</dt>
                  <dd>{appInfo?.platform ?? "unknown"}</dd>
                </div>
              </dl>
            </div>
          </section>
        </div>
      ) : null}
    </div>
  );
}

function SetRow({
  label,
  hint,
  children,
}: {
  label: string;
  hint?: string;
  children: ReactNode;
}) {
  return (
    <div className="setrow">
      <div className="setrow__label">
        <span>{label}</span>
        {hint && <span className="setrow__hint">{hint}</span>}
      </div>
      <div className="setrow__control">{children}</div>
    </div>
  );
}

function Stepper({
  value,
  min,
  max,
  step = 1,
  unit,
  label,
  onCommit,
}: {
  value: number;
  min: number;
  max: number;
  step?: number;
  unit?: string;
  label: string;
  onCommit: (value: number) => void;
}) {
  const [local, setLocal] = useState(value);
  useEffect(() => setLocal(value), [value]);

  function change(next: number) {
    const clamped = Math.min(max, Math.max(min, next));
    if (clamped === local) return;
    setLocal(clamped);
    onCommit(clamped);
  }

  return (
    <div className="stepper" role="group" aria-label={label}>
      <button
        type="button"
        className="stepper__btn"
        onClick={() => change(local - step)}
        disabled={local <= min}
        aria-label={`Decrease ${label}`}
      >
        <Icon name="minus" size={11} />
      </button>
      <span className="stepper__value">
        {local}
        {unit && <span className="stepper__unit">{unit}</span>}
      </span>
      <button
        type="button"
        className="stepper__btn"
        onClick={() => change(local + step)}
        disabled={local >= max}
        aria-label={`Increase ${label}`}
      >
        <Icon name="plus" size={11} />
      </button>
    </div>
  );
}
