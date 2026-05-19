# Component: SettingsUI

## Description

Svelte settings and onboarding surface for configuring v0.1 voice input.

## State

`#SettingsUI` displays and edits `&AppSettings`, shows `&PipelineState`, and renders permission setup from `&PermissionSnapshot`.

## Events

- Saves settings through `#AppShell`.
- Starts or stops a test recording state.
- Lets `@User` choose Dictate, Translate, or Command mode.
- Lets `@User` choose a Translate target from a common language list.
- Lets `@User` enable, disable, or clear local history.
- Shows Keychain-backed API key entry placeholder for `!StoreAPIKey`.

## Notes

`#SettingsUI` follows the local Spicadust design-system language: flat surfaces, hairline borders, compact rows, segmented controls, switches, and quiet operational chrome. v0.1 must not expose model selection or output mode settings.
