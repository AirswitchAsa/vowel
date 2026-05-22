// Pure helpers for parsing and formatting hotkey shortcut labels.

export function shortcutParts(shortcut: string): string[] {
  return shortcut
    .split("+")
    .map((part) => part.trim())
    .filter(Boolean);
}

const KEY_ALIASES: Record<string, string> = {
  " ": "Space",
  ArrowUp: "Up",
  ArrowRight: "Right",
  ArrowDown: "Down",
  ArrowLeft: "Left",
  Escape: "Esc",
};

export function readableShortcutKey(key: string): string {
  if (KEY_ALIASES[key]) return KEY_ALIASES[key];
  if (key.length === 1) return key.toUpperCase();
  return key;
}

/** The subset of `KeyboardEvent` needed to derive a shortcut label. */
export interface ModifierEvent {
  metaKey: boolean;
  altKey: boolean;
  ctrlKey: boolean;
  shiftKey: boolean;
  key: string;
}

export function shortcutFromEvent(event: ModifierEvent): string {
  const keys: string[] = [];
  if (event.metaKey) keys.push("Command");
  if (event.altKey) keys.push("Option");
  if (event.ctrlKey) keys.push("Control");
  if (event.shiftKey) keys.push("Shift");

  if (!["Meta", "Alt", "Control", "Shift"].includes(event.key)) {
    keys.push(readableShortcutKey(event.key));
  }

  return keys.join("+");
}

/** Whether any of the given shortcut labels binds the macOS fn key. */
export function containsFnKey(labels: string[]): boolean {
  return labels.some((label) =>
    shortcutParts(label).some((part) => part.toLowerCase() === "fn"),
  );
}
