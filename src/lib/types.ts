export type AppMode = "dictate" | "translate";
export type RecordingBehavior = "holdToTalk" | "toggle";
export type OutputBehavior = "autoPaste" | "clipboardOnly";
export type HistorySetting = "off";
export type PipelineStatus =
  | "idle"
  | "recording"
  | "transcribing"
  | "polishing"
  | "pasting"
  | "error";

export type PermissionState = "notRequested" | "granted" | "denied" | "unknown";

export interface ModelSettings {
  transcriptionModel: string;
  polishModel: string;
}

export interface AppSettings {
  defaultMode: AppMode;
  targetLanguage: string;
  hotkeyLabel: string;
  recordingBehavior: RecordingBehavior;
  outputBehavior: OutputBehavior;
  history: HistorySetting;
  providerId: string;
  models: ModelSettings;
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
