# Component: AppShell

## Description

Owns Tauri app lifecycle, window routing, menu bar behavior, and command registration.

## State

`#AppShell` keeps shared access to `&AppSettings`, `&PipelineState`, and `&PermissionSnapshot`.

## Events

- Receives frontend commands from `#SettingsUI`.
- Starts test recording flow for onboarding.
- Shows, hides, resizes, and routes events for the `#RecordingOverlay` window, including its level meter and fallback result card.
- Routes future menu bar events.

## Notes

`#AppShell` should not contain provider-specific API logic or macOS implementation details.
