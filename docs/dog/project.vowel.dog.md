# Project: Vowel

## Description

Vowel is a local-first macOS voice input app. It lets `@User` hold a hotkey, speak naturally, and insert polished, organized text into the active app without login, subscription requirements, telemetry by default, or an app-owned backend.

## Actors

- `@User`
- `@Contributor`
- `@AIProvider`

## Behaviors

- `!FirstTimeSetup`
- `!StoreAPIKey`
- `!HoldToTalkDictation`
- `!TranslateSpeech`
- `!CommandSelectedText`
- `!AutoPasteOutput`
- `!WriteLocalHistory`
- `!PreservePrivacy`
- `!HandlePipelineError`

## Components

- `#AppShell`
- `#SettingsUI`
- `#PlatformMacOS`
- `#AudioRecorder`
- `#ProviderGateway`
- `#Pipeline`
- `#PromptLibrary`
- `#SecretStorage`
- `#LocalConfig`
- `#OutputInserter`
- `#RecordingOverlay`

## Data

- `&AppSettings`
- `&ProviderConfig`
- `&SecretReference`
- `&PipelineState`
- `&Recording`
- `&PermissionSnapshot`
- `&PromptVersion`
- `&HistoryEntry`

## Notes

v0.1 uses Tauri 2, Rust, Svelte, OpenAI behind vendor-neutral interfaces, Apache-2.0 licensing, Dictate, Translate, and Command modes, local history on by default, hidden model selection, and clipboard-restoring paste simulation output.
