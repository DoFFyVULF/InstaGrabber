import type { ReactNode } from "react";

import type { AppError } from "../../lib/errors";
import { Icon } from "../../lib/icons";
import { Button } from "./Button";

export function ErrorNotice({
  error,
  onRetry,
  onOpenSettings,
  compact = false,
  children,
}: {
  error: AppError;
  onRetry?: () => void;
  onOpenSettings?: () => void;
  compact?: boolean;
  children?: ReactNode;
}) {
  const needsSession =
    error.code === "auth_required" || error.title.includes("sign-in");
  return (
    <div className="ui-error" data-compact={compact || undefined} role="alert">
      <span className="ui-error__icon">
        <Icon name="alert" size={compact ? 15 : 17} />
      </span>
      <div className="ui-error__body">
        <p className="ui-error__title">{error.title}</p>
        <p className="ui-error__message">{error.message}</p>
        {error.hint && !compact && (
          <p className="ui-error__hint">{error.hint}</p>
        )}
        {(onRetry || onOpenSettings) && (
          <div className="ui-error__actions">
            {onRetry && error.retryable !== false && (
              <Button size="sm" icon="refresh" onClick={onRetry}>
                Try again
              </Button>
            )}
            {(needsSession || onOpenSettings) && onOpenSettings && (
              <Button size="sm" variant="ghost" icon="key" onClick={onOpenSettings}>
                {needsSession ? "Add a session" : "Open settings"}
              </Button>
            )}
          </div>
        )}
        {children}
      </div>
    </div>
  );
}
