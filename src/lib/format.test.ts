import { describe, expect, it } from "vitest";
import { formatHistoryTime, modeLabel, truncateText } from "./format";

describe("truncateText", () => {
  it("leaves text shorter than the limit untouched", () => {
    expect(truncateText("hello", 60)).toBe("hello");
  });

  it("leaves text exactly at the limit untouched", () => {
    expect(truncateText("abc", 3)).toBe("abc");
  });

  it("truncates and appends an ellipsis past the limit", () => {
    expect(truncateText("abcd", 3)).toBe("abc…");
  });

  it("collapses runs of whitespace to single spaces", () => {
    expect(truncateText("a\n\n b   c", 60)).toBe("a b c");
  });

  it("collapses whitespace before measuring length", () => {
    // 8 raw chars collapse to 3, which is within the limit.
    expect(truncateText("a       b", 5)).toBe("a b");
  });

  it("truncates long single-word text", () => {
    const long = "x".repeat(70);
    expect(truncateText(long, 60)).toBe("x".repeat(60) + "…");
  });
});

describe("modeLabel", () => {
  it("labels each mode", () => {
    expect(modeLabel("dictate")).toBe("Dictate");
    expect(modeLabel("translate")).toBe("Translate");
    expect(modeLabel("command")).toBe("Command");
  });
});

describe("formatHistoryTime", () => {
  it("formats an ISO timestamp as an hour:minute string", () => {
    const formatted = formatHistoryTime("2026-01-01T13:30:00Z");
    expect(formatted).toMatch(/\d/);
    expect(formatted).toContain(":");
  });

  it("returns a non-empty string for a valid timestamp", () => {
    expect(formatHistoryTime("2026-05-22T09:05:00Z").length).toBeGreaterThan(0);
  });
});
