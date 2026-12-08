import { useEffect } from "react";

interface HotkeyOptions {
  enabled?: boolean;
  /** Fire even while a text field is focused (disallowed by default). */
  allowInInput?: boolean;
}

function isTypingTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  const tag = target.tagName;
  return (
    tag === "INPUT" ||
    tag === "TEXTAREA" ||
    tag === "SELECT" ||
    target.isContentEditable
  );
}

/**
 * Binds a single shortcut, e.g. "mod+k", "escape", "mod+shift+d".
 * `mod` maps to ⌘ on macOS and Ctrl elsewhere.
 */
export function useHotkey(
  combo: string,
  handler: (event: KeyboardEvent) => void,
  { enabled = true, allowInInput = false }: HotkeyOptions = {},
) {
  useEffect(() => {
    if (!enabled) return;

    const parts = combo.toLowerCase().split("+");
    const key = parts[parts.length - 1];
    const needsMod = parts.includes("mod");
    const needsShift = parts.includes("shift");
    const needsAlt = parts.includes("alt");

    const listener = (event: KeyboardEvent) => {
      const typing = isTypingTarget(event.target);
      if (typing && !allowInInput) return;

      const modifier = event.metaKey || event.ctrlKey;
      if (needsMod !== modifier) return;
      if (needsShift !== event.shiftKey) return;
      if (needsAlt !== event.altKey) return;

      const pressed = event.key.toLowerCase();
      const matches =
        pressed === key ||
        (key === "escape" && pressed === "esc") ||
        (key === "enter" && pressed === "return");
      if (!matches) return;

      event.preventDefault();
      handler(event);
    };

    window.addEventListener("keydown", listener);
    return () => window.removeEventListener("keydown", listener);
  }, [allowInInput, combo, enabled, handler]);
}
