export type AppMode = "dictate" | "translate" | "command";
export type RecordingBehavior = "holdToTalk" | "toggle";
export type HistorySetting = "enabled" | "disabled";
export type TargetLanguage =
  | "English"
  | "Spanish"
  | "French"
  | "German"
  | "Italian"
  | "Portuguese"
  | "Chinese"
  | "Japanese"
  | "Korean";
export type PipelineStatus =
  | "idle"
  | "recording"
  | "transcribing"
  | "transforming"
  | "pasting"
  | "error";

export type PermissionState = "notRequested" | "granted" | "denied" | "unknown";

export interface AppSettings {
  defaultMode: AppMode;
  targetLanguage: TargetLanguage;
  hotkeyLabel: string;
  commandHotkeyLabel: string;
  recordingBehavior: RecordingBehavior;
  history: HistorySetting;
  providerId: string;
}

export interface PermissionSnapshot {
  microphone: PermissionState;
  accessibility: PermissionState;
  inputMonitoring: PermissionState;
}

export interface BootstrapState {
  settings: AppSettings;
  status: PipelineStatus;
  permissions: PermissionSnapshot;
}
