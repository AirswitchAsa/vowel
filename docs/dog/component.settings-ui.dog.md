# Component: SettingsUI

## Description

Svelte settings and onboarding surface for configuring v0.1 voice input.

## State

`#SettingsUI` displays App, History, and Model tabs, edits `&AppSettings`, shows `&PipelineState`, and renders permission setup from `&PermissionSnapshot`.

## Events

- Saves settings through `#AppShell`.
- Starts or stops a test recording state.
- Lets `@User` choose Dictate, Translate, or Command mode.
- Lets `@User` choose a Translate target from a common language list.
- Lets `@User` enable, disable, or clear local history.
- Lets `@User` configure provider identity and API key from the Model tab.
- Shows Keychain-backed API key entry placeholder for `!StoreAPIKey`.

## Notes

`#SettingsUI` follows the local Spicadust design-system language: flat surfaces, hairline borders, compact rows, tabs, segmented controls, switches, and quiet operational chrome. v0.1 must not expose model selection or output mode settings.
