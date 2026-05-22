import { describe, expect, it } from "vitest";
import {
  containsFnKey,
  readableShortcutKey,
  shortcutFromEvent,
  shortcutParts,
  type ModifierEvent,
} from "./shortcuts";

function modifierEvent(overrides: Partial<ModifierEvent>): ModifierEvent {
  return {
    metaKey: false,
    altKey: false,
    ctrlKey: false,
    shiftKey: false,
    key: "a",
    ...overrides,
  };
}

describe("shortcutParts", () => {
  it("splits a modifier combo into trimmed parts", () => {
    expect(shortcutParts("Command+A")).toEqual(["Command", "A"]);
  });

  it("trims surrounding whitespace around each part", () => {
    expect(shortcutParts(" Command + Option + K ")).toEqual(["Command", "Option", "K"]);
  });

  it("returns a single part for a modifier-only label", () => {
    expect(shortcutParts("fn")).toEqual(["fn"]);
  });

  it("returns an empty array for an empty or blank label", () => {
    expect(shortcutParts("")).toEqual([]);
    expect(shortcutParts("   ")).toEqual([]);
  });

  it("drops empty segments from doubled separators", () => {
    expect(shortcutParts("A++B")).toEqual(["A", "B"]);
  });
});

describe("readableShortcutKey", () => {
  it("maps the space key to a readable label", () => {
    expect(readableShortcutKey(" ")).toBe("Space");
  });

  it("maps arrow keys to short names", () => {
    expect(readableShortcutKey("ArrowUp")).toBe("Up");
    expect(readableShortcutKey("ArrowDown")).toBe("Down");
    expect(readableShortcutKey("ArrowLeft")).toBe("Left");
    expect(readableShortcutKey("ArrowRight")).toBe("Right");
  });

  it("maps Escape to Esc", () => {
    expect(readableShortcutKey("Escape")).toBe("Esc");
  });

  it("uppercases a single character", () => {
    expect(readableShortcutKey("a")).toBe("A");
    expect(readableShortcutKey("5")).toBe("5");
  });

  it("leaves multi-character non-aliased keys unchanged", () => {
    expect(readableShortcutKey("Enter")).toBe("Enter");
    expect(readableShortcutKey("F5")).toBe("F5");
  });
});

describe("shortcutFromEvent", () => {
  it("returns the bare key when no modifiers are held", () => {
    expect(shortcutFromEvent(modifierEvent({ key: "a" }))).toBe("A");
  });

  it("prefixes a single modifier", () => {
    expect(shortcutFromEvent(modifierEvent({ metaKey: true, key: "a" }))).toBe("Command+A");
  });

  it("orders modifiers Command, Option, Control, Shift", () => {
    expect(
      shortcutFromEvent(
        modifierEvent({
          metaKey: true,
          altKey: true,
          ctrlKey: true,
          shiftKey: true,
          key: " ",
        }),
      ),
    ).toBe("Command+Option+Control+Shift+Space");
  });

  it("yields a modifier-only label when the key itself is a modifier", () => {
    expect(shortcutFromEvent(modifierEvent({ shiftKey: true, key: "Shift" }))).toBe("Shift");
    expect(shortcutFromEvent(modifierEvent({ metaKey: true, key: "Meta" }))).toBe("Command");
  });

  it("translates a named key through readableShortcutKey", () => {
    expect(shortcutFromEvent(modifierEvent({ key: "ArrowUp" }))).toBe("Up");
  });
});

describe("containsFnKey", () => {
  it("detects a bare fn label", () => {
    expect(containsFnKey(["fn"])).toBe(true);
  });

  it("detects fn inside a modifier combo", () => {
    expect(containsFnKey(["Option+fn"])).toBe(true);
  });

  it("is case-insensitive", () => {
    expect(containsFnKey(["Shift+FN"])).toBe(true);
  });

  it("detects fn in any of several labels", () => {
    expect(containsFnKey(["Command+A", "Shift+fn"])).toBe(true);
  });

  it("returns false when no label binds fn", () => {
    expect(containsFnKey(["Command+Space", "F5"])).toBe(false);
  });

  it("does not treat the word 'function' as the fn key", () => {
    expect(containsFnKey(["function"])).toBe(false);
  });

  it("returns false for an empty list", () => {
    expect(containsFnKey([])).toBe(false);
  });
});
