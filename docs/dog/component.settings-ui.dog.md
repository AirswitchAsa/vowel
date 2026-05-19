# Component: SettingsUI

## Description

Svelte settings and onboarding surface for configuring v0.1 voice input.

## State

`#SettingsUI` displays App, History, and Model sections directly in the left sidebar, edits `&AppSettings`, shows `&PipelineState`, and renders permission setup from `&PermissionSnapshot`.

## Events

- Persists settings immediately through `#AppShell` after each change.
- Starts or stops a test recording state.
- Lets `@User` choose Dictate, Translate, or Command mode.
- Lets `@User` choose a Translate target from a common language list.
- Lets `@User` record pill-chip shortcut combinations for primary and Command triggers.
- Lets `@User` enable, disable, view a table for, or clear local history.
- Lets `@User` enter an OpenAI API key from the Model section.
- Shows Keychain-backed API key entry placeholder for `!StoreAPIKey`.

## Notes

`#SettingsUI` follows the local Spicadust design-system language: flat surfaces, compact rows, sidebar navigation, segmented controls, pill shortcut chips, rectangle switches, and quiet operational chrome. v0.1 must not expose a save button, model selection, provider selection, recording-behavior selection, output mode settings, or a recording overlay preview.
