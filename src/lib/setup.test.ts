import { describe, expect, it } from "vitest";
import type { PermissionSnapshot, PermissionState } from "./types";
import {
  computeSetupIssues,
  computeStatusDot,
  computeStatusLabel,
  permissionsReady,
  type SetupInput,
} from "./setup";

function permissions(
  microphone: PermissionState,
  accessibility: PermissionState,
  inputMonitoring: PermissionState,
): PermissionSnapshot {
  return { microphone, accessibility, inputMonitoring };
}

const allGranted = permissions("granted", "granted", "granted");

function setupInput(overrides: Partial<SetupInput> = {}): SetupInput {
  return {
    runningInTauri: true,
    apiKeyConfigured: true,
    permissions: allGranted,
    registeredModes: ["dictate", "translate", "command"],
    ...overrides,
  };
}

describe("computeSetupIssues", () => {
  it("reports nothing outside the Tauri runtime", () => {
    expect(computeSetupIssues(setupInput({ runningInTauri: false, apiKeyConfigured: false }))).toEqual(
      [],
    );
  });

  it("reports nothing when fully configured", () => {
    expect(computeSetupIssues(setupInput())).toEqual([]);
  });

  it("flags a missing API key", () => {
    const issues = computeSetupIssues(setupInput({ apiKeyConfigured: false }));
    expect(issues.map((i) => i.id)).toEqual(["apiKey"]);
    expect(issues[0].fixLabel).toBe("Add key");
  });

  it("flags each ungranted permission", () => {
    expect(
      computeSetupIssues(
        setupInput({ permissions: permissions("denied", "granted", "granted") }),
      ).map((i) => i.id),
    ).toEqual(["microphone"]);
    expect(
      computeSetupIssues(
        setupInput({ permissions: permissions("granted", "notRequested", "granted") }),
      ).map((i) => i.id),
    ).toEqual(["accessibility"]);
    expect(
      computeSetupIssues(
        setupInput({ permissions: permissions("granted", "granted", "unknown") }),
      ).map((i) => i.id),
    ).toEqual(["inputMonitoring"]);
  });

  it("flags a partial trigger registration", () => {
    expect(
      computeSetupIssues(setupInput({ registeredModes: ["dictate"] })).map((i) => i.id),
    ).toEqual(["shortcuts"]);
  });

  it("does not flag triggers when none registered yet", () => {
    expect(computeSetupIssues(setupInput({ registeredModes: [] }))).toEqual([]);
  });

  it("does not flag triggers when all three registered", () => {
    expect(
      computeSetupIssues(setupInput({ registeredModes: ["dictate", "translate", "command"] })),
    ).toEqual([]);
  });

  it("orders every issue api key, mic, accessibility, input monitoring, triggers", () => {
    const issues = computeSetupIssues(
      setupInput({
        apiKeyConfigured: false,
        permissions: permissions("denied", "denied", "denied"),
        registeredModes: ["dictate"],
      }),
    );
    expect(issues.map((i) => i.id)).toEqual([
      "apiKey",
      "microphone",
      "accessibility",
      "inputMonitoring",
      "shortcuts",
    ]);
  });
});

describe("permissionsReady", () => {
  it("is true only when microphone and accessibility are both granted", () => {
    expect(permissionsReady(allGranted)).toBe(true);
  });

  it("is false when accessibility is not granted", () => {
    expect(permissionsReady(permissions("granted", "denied", "granted"))).toBe(false);
  });

  it("ignores input monitoring", () => {
    expect(permissionsReady(permissions("granted", "granted", "denied"))).toBe(true);
  });
});

describe("computeStatusDot", () => {
  it("is recording while recording regardless of readiness", () => {
    expect(computeStatusDot("recording", false, false)).toBe("recording");
  });

  it("is pending when idle but setup is incomplete", () => {
    expect(computeStatusDot("idle", false, true)).toBe("pending");
    expect(computeStatusDot("idle", true, false)).toBe("pending");
  });

  it("is idle when idle and fully set up", () => {
    expect(computeStatusDot("idle", true, true)).toBe("idle");
  });

  it("passes through active pipeline states", () => {
    expect(computeStatusDot("transcribing", true, true)).toBe("transcribing");
    expect(computeStatusDot("error", true, true)).toBe("error");
  });
});

describe("computeStatusLabel", () => {
  it("labels a ready idle state", () => {
    expect(computeStatusLabel("idle", true, true)).toBe("Ready");
  });

  it("distinguishes the missing-piece idle states", () => {
    expect(computeStatusLabel("idle", true, false)).toBe("Pending provider");
    expect(computeStatusLabel("idle", false, true)).toBe("Pending permissions");
    expect(computeStatusLabel("idle", false, false)).toBe("Pending");
  });

  it("labels each active pipeline state", () => {
    expect(computeStatusLabel("recording", true, true)).toBe("Recording");
    expect(computeStatusLabel("transcribing", true, true)).toBe("Transcribing");
    expect(computeStatusLabel("transforming", true, true)).toBe("Transforming");
    expect(computeStatusLabel("pasting", true, true)).toBe("Pasting");
  });

  it("labels the error state as needing attention", () => {
    expect(computeStatusLabel("error", true, true)).toBe("Needs attention");
  });
});
