# Component: RecordingOverlay

## Description

Minimal visible feedback surface for recording and processing state.

## State

`#RecordingOverlay` renders `&PipelineState`.

## Events

- Shows recording immediately when hotkey capture begins.
- Shows transcribing, transforming, pasting, and error states as the request progresses.

## Notes

The overlay is a separate frameless, transparent, always-on-top window parked at the bottom-centre of the primary display. `#AppShell` shows it for every non-idle pipeline state and hides it on idle, so a hotkey-driven request always has on-screen feedback even when the settings window is closed. It should stay small and operational, matching the Typeless-style loop rather than becoming a large modal.
