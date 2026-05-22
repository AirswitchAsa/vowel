import { describe, expect, it } from "vitest";

import { microphoneOptions } from "./audio";

describe("microphoneOptions", () => {
  it("always leads with an Auto-detect entry", () => {
    const [first] = microphoneOptions([], null);
    expect(first).toEqual({ value: null, label: "Auto-detect", unavailable: false });
  });

  it("lists every detected device after Auto-detect", () => {
    const options = microphoneOptions(
      [{ name: "MacBook Mic" }, { name: "USB Mic" }],
      null,
    );
    expect(options.map((o) => o.value)).toEqual([null, "MacBook Mic", "USB Mic"]);
    expect(options.every((o) => !o.unavailable)).toBe(true);
  });

  it("does not duplicate a selected device that is still present", () => {
    const options = microphoneOptions([{ name: "USB Mic" }], "USB Mic");
    expect(options).toHaveLength(2);
    expect(options.filter((o) => o.value === "USB Mic")).toHaveLength(1);
  });

  it("appends an unavailable entry for a selected device that disappeared", () => {
    const options = microphoneOptions([{ name: "MacBook Mic" }], "Unplugged Mic");
    const last = options[options.length - 1];
    expect(last).toEqual({
      value: "Unplugged Mic",
      label: "Unplugged Mic (unavailable)",
      unavailable: true,
    });
  });

  it("treats auto-detect (null selection) as needing no extra entry", () => {
    const options = microphoneOptions([{ name: "MacBook Mic" }], null);
    expect(options).toHaveLength(2);
  });
});
