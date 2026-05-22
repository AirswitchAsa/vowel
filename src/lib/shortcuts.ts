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

// `KeyboardEvent.code` names a physical key, independent of layout and of the
// modifiers held. `KeyboardEvent.key`, by contrast, is the *resolved*
// character: on macOS the Option modifier rewrites it (Option+D -> "∂"), which
// produces a label the Rust shortcut parser cannot read. Mapping from `code`
// keeps every captured combo round-trippable.
const CODE_TO_TOKEN: Record<string, string> = {
  Space: "Space",
  Enter: "Enter",
  Tab: "Tab",
  Backspace: "Backspace",
  ArrowUp: "Up",
  ArrowDown: "Down",
  ArrowLeft: "Left",
  ArrowRight: "Right",
  Home: "Home",
  End: "End",
  PageUp: "PageUp",
  PageDown: "PageDown",
  Minus: "-",
  Equal: "=",
  Period: ".",
  Comma: ",",
  Slash: "/",
  Backslash: "\\",
  Semicolon: ";",
  Quote: "'",
  BracketLeft: "[",
  BracketRight: "]",
};

/** The Rust-parseable key token for a `KeyboardEvent.code`, or null if none. */
export function keyTokenFromCode(code: string): string | null {
  if (/^Key[A-Z]$/.test(code)) return code.slice(3);
  if (/^Digit[0-9]$/.test(code)) return code.slice(5);
  if (/^F([1-9]|1[0-9]|20)$/.test(code)) return code;
  return CODE_TO_TOKEN[code] ?? null;
}

/** The subset of `KeyboardEvent` needed to derive a shortcut label. */
export interface ModifierEvent {
  metaKey: boolean;
  altKey: boolean;
  ctrlKey: boolean;
  shiftKey: boolean;
  code: string;
}

export function shortcutFromEvent(event: ModifierEvent): string {
  const keys: string[] = [];
  if (event.metaKey) keys.push("Command");
  if (event.altKey) keys.push("Option");
  if (event.ctrlKey) keys.push("Control");
  if (event.shiftKey) keys.push("Shift");

  const keyToken = keyTokenFromCode(event.code);
  if (keyToken) keys.push(keyToken);

  return keys.join("+");
}

/** Whether any of the given shortcut labels binds the macOS fn key. */
export function containsFnKey(labels: string[]): boolean {
  return labels.some((label) =>
    shortcutParts(label).some((part) => part.toLowerCase() === "fn"),
  );
}
