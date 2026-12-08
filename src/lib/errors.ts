import type { CommandError } from "./types";

export interface AppError {
  code: string;
  title: string;
  message: string;
  hint?: string;
  retryable: boolean;
  retryAfterMs?: number;
}

function isCommandError(value: unknown): value is CommandError {
  return (
    typeof value === "object" &&
    value !== null &&
    "code" in value &&
    typeof (value as CommandError).code === "string"
  );
}

/**
 * Maps the backend's stable error codes onto human copy. The raw message is
 * kept as a secondary line so technical users can still see what happened.
 */
export function toAppError(cause: unknown): AppError {
  if (!isCommandError(cause)) {
    const message =
      cause instanceof Error
        ? cause.message
        : typeof cause === "string"
          ? cause
          : "The request could not be completed.";
    return {
      code: "unknown",
      title: "Something went wrong",
      message,
      retryable: true,
    };
  }

  const base = {
    code: cause.code,
    retryable: cause.retryable,
    retryAfterMs: cause.retryAfterMs,
  };

  switch (cause.code) {
    case "invalid_input":
    case "unsupported_url":
      return {
        ...base,
        title: "That link doesn't look right",
        message:
          "Paste a full Instagram profile, post or reel URL, or a bare @username.",
        hint: cause.message,
      };
    case "profile_not_found":
    case "not_found":
      return {
        ...base,
        title: "Profile not found",
        message:
          "Instagram didn't return this account. Check the spelling and try again.",
        hint: cause.message,
      };
    case "post_not_found":
      return {
        ...base,
        title: "Post not found",
        message: "This post may have been deleted or moved to a private account.",
        hint: cause.message,
      };
    case "auth_required":
      return {
        ...base,
        title: "Instagram wants a sign-in",
        message:
          "Pagination and private content need a session cookie. Add one in Settings. It stays in memory only.",
        hint: cause.message,
      };
    case "rate_limited": {
      const seconds = cause.retryAfterMs
        ? Math.ceil(cause.retryAfterMs / 1000)
        : undefined;
      return {
        ...base,
        title: "Instagram is slowing us down",
        message: seconds
          ? `Too many requests. Try again in about ${seconds}s.`
          : "Too many requests. Wait a moment, then retry.",
        hint: cause.message,
      };
    }
    case "http_status":
      return {
        ...base,
        title: "Instagram refused the request",
        message: "The server rejected this fetch. Retrying often helps.",
        hint: cause.message,
      };
    case "network":
      return {
        ...base,
        title: "Couldn't reach Instagram",
        message: "Check your connection and try again.",
        hint: cause.message,
      };
    case "parse":
    case "json":
      return {
        ...base,
        title: "Instagram changed its response",
        message:
          "The page could not be parsed. Try again, or refresh the link with a session.",
        hint: cause.message,
      };
    case "io":
    case "cache":
      return {
        ...base,
        title: "Local storage problem",
        message: "InstaGrabber couldn't read or write its cache folder.",
        hint: cause.message,
      };
    case "cancelled":
      return {
        ...base,
        title: "Cancelled",
        message: "The operation was cancelled.",
        hint: cause.message,
      };
    default:
      return {
        ...base,
        title: "Something went wrong",
        message: cause.message || "An unexpected error occurred.",
      };
  }
}

export function errorTitle(cause: unknown): string {
  return toAppError(cause).title;
}
