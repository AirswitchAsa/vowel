# Component: SettingsUI

## Description

Svelte settings and onboarding surface for configuring v0.1 voice input.

## State

`#SettingsUI` displays App, History, and Model sections directly in the left sidebar, edits `&AppSettings`, shows `&PipelineState`, renders permission setup from `&PermissionSnapshot`, and surfaces a dashboard Status panel listing any unmet setup requirements.

## Events

- Persists settings immediately through `#AppShell` after each change.
- Starts or stops a Dictate test recording from the Play control.
- Lets `@User` choose a Translate target from a common language list.
- Lets `@User` choose the microphone input device, kept in sync with the menu bar tray.
- Lets `@User` record pill-chip shortcut combinations for primary and Command triggers.
- Lets `@User` enable, disable, view a table for, or clear local history.
- Lets `@User` enter an OpenAI API key from the Model section.
- Lets `@User` pick the Transform and Command engine models, choose each slot's backend, and toggle Command web grounding.
- Shows Keychain-backed API key entry placeholder for `!StoreAPIKey`.
- Surfaces unmet setup requirements — API key and macOS permissions — in a dashboard Status panel for `!FirstTimeSetup`.

## Notes

`#SettingsUI` follows a flat, operational design-system language: flat surfaces, compact rows, sidebar navigation, segmented controls, pill shortcut chips, rectangle switches, and quiet operational chrome. The Model section exposes per-slot engine backend and model selection; the Local backend appears as a disabled "coming soon" option and the Transcription model stays internal. v0.1 must not expose a save button, recording-behavior selection, output mode settings, or a recording overlay preview.
