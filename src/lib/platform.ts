/** Platform helpers used for shortcut glyphs and the macOS traffic-light inset. */
export const isMac =
  typeof navigator !== "undefined" &&
  /Mac|iPhone|iPad|iPod/.test(navigator.userAgent);

export const modLabel = isMac ? "⌘" : "Ctrl";

export function shortcut(...keys: string[]): string {
  return keys
    .map((key) => {
      switch (key) {
        case "mod":
          return modLabel;
        case "shift":
          return isMac ? "⇧" : "Shift";
        case "alt":
          return isMac ? "⌥" : "Alt";
        case "enter":
          return "↵";
        default:
          return key.toUpperCase();
      }
    })
    .join(isMac ? "" : "+");
}
