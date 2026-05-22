// Pure logic behind the dashboard Status panel and the pipeline status pill.

import type { PermissionSnapshot, PipelineStatus } from "./types";

export type SetupIssueId =
  | "apiKey"
  | "microphone"
  | "accessibility"
  | "inputMonitoring"
  | "shortcuts";

export interface SetupIssue {
  id: SetupIssueId;
  title: string;
  hint: string;
  fixLabel?: string;
}

export interface SetupInput {
  runningInTauri: boolean;
  apiKeyConfigured: boolean;
  permissions: PermissionSnapshot;
  registeredModes: string[];
}

/** The unmet setup requirements, in the order they should be shown. */
export function computeSetupIssues(input: SetupInput): SetupIssue[] {
  if (!input.runningInTauri) return [];

  const issues: SetupIssue[] = [];

  if (!input.apiKeyConfigured) {
    issues.push({
      id: "apiKey",
      title: "OpenAI API key not set",
      hint: "Vowel needs your key to transcribe and transform speech.",
      fixLabel: "Add key",
    });
  }
  if (input.permissions.microphone !== "granted") {
    issues.push({
      id: "microphone",
      title: "Microphone access not granted",
      hint: "Required to record your voice.",
      fixLabel: "Open settings",
    });
  }
  if (input.permissions.accessibility !== "granted") {
    issues.push({
      id: "accessibility",
      title: "Accessibility access not granted",
      hint: "Required to paste results into the active app.",
      fixLabel: "Open settings",
    });
  }
  if (input.permissions.inputMonitoring !== "granted") {
    issues.push({
      id: "inputMonitoring",
      title: "Input Monitoring access not granted",
      hint: "Required for the fn-key trigger to be detected.",
      fixLabel: "Open settings",
    });
  }
  // Some triggers registered but not all three: a partial failure worth a nudge.
  if (input.registeredModes.length > 0 && input.registeredModes.length < 3) {
    issues.push({
      id: "shortcuts",
      title: "Some triggers could not be registered",
      hint: "Open the Triggers section and pick a supported shortcut.",
    });
  }

  return issues;
}

/** The microphone and accessibility permissions both being granted. */
export function permissionsReady(permissions: PermissionSnapshot): boolean {
  return (
    permissions.microphone === "granted" && permissions.accessibility === "granted"
  );
}

/** The status-pill state token (drives its color via `data-status`). */
export function computeStatusDot(
  status: PipelineStatus,
  permissionsReady: boolean,
  apiKeyConfigured: boolean,
): string {
  if (status === "recording") return "recording";
  if (status === "idle" && (!permissionsReady || !apiKeyConfigured)) return "pending";
  return status;
}

/** The human-readable status-pill label. */
export function computeStatusLabel(
  status: PipelineStatus,
  permissionsReady: boolean,
  apiKeyConfigured: boolean,
): string {
  if (status === "idle") {
    if (permissionsReady) return apiKeyConfigured ? "Ready" : "Pending provider";
    return apiKeyConfigured ? "Pending permissions" : "Pending";
  }
  if (status === "recording") return "Recording";
  if (status === "transcribing") return "Transcribing";
  if (status === "transforming") return "Transforming";
  if (status === "pasting") return "Pasting";
  return "Needs attention";
}
