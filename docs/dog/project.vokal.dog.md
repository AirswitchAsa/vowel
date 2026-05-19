# Project: Vokal

## Description

Vokal is a local-first macOS voice input app. It lets `@User` hold a hotkey, speak naturally, and insert polished text into the active app without login, subscription requirements, telemetry by default, or an app-owned backend.

## Actors

- `@User`
- `@Contributor`
- `@AIProvider`

## Behaviors

- `!FirstTimeSetup`
- `!StoreAPIKey`
- `!HoldToTalkDictation`
- `!TranslateSpeech`
- `!AutoPasteOutput`
- `!ClipboardOnlyOutput`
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

## Notes

v0.1 uses Tauri 2, Rust, Svelte, OpenAI behind vendor-neutral interfaces, Apache-2.0 licensing, Dictate and Translate modes only, history off, and clipboard plus paste simulation output.
