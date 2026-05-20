export type AppMode = "dictate" | "translate" | "command";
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

export type EngineBackend = "openai" | "local";

export interface TranscriptionEngineConfig {
  backend: EngineBackend;
}

export interface TransformEngineConfig {
  backend: EngineBackend;
  model: string;
}

export interface CommandEngineConfig {
  backend: EngineBackend;
  model: string;
  webGrounding: boolean;
}

export interface AppSettings {
  defaultMode: AppMode;
  targetLanguage: TargetLanguage;
  hotkeyLabel: string;
  translateHotkeyLabel: string;
  commandHotkeyLabel: string;
  microphoneDeviceName: string | null;
  history: HistorySetting;
  transcription: TranscriptionEngineConfig;
  transform: TransformEngineConfig;
  command: CommandEngineConfig;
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
  apiKeyConfigured: boolean;
}

export interface ApiKeyStatus {
  configured: boolean;
  lastFour: string | null;
}

export interface PipelineResult {
  finalText: string;
  pasted: boolean;
  clipboardRestored: boolean;
  historyEntryId: string | null;
}

export interface HistoryEntry {
  id: string;
  createdAt: string;
  mode: AppMode;
  finalText: string;
  targetLanguage: string | null;
  status: string;
}

export interface AudioInputDevice {
  name: string;
}
