# Component: RecordingOverlay

## Description

Minimal visible feedback surface for recording and processing state, and the fallback surface for a result that could not be pasted.

## State

`#RecordingOverlay` renders `&PipelineState`, the live input level while recording, and any unpasted result text.

## Events

- Shows recording immediately when hotkey capture begins.
- Shows transcribing, transforming, pasting, and error states as the request progresses.
- Replaces the recording indicator with a live input-level meter while recording, so a dead or muted microphone is immediately visible.
- Presents the final text with copy and dismiss controls when `#Pipeline` cannot paste it into the focused app.

## Notes

The overlay is a separate frameless, transparent, always-on-top window parked at the bottom-centre of the primary display. `#AppShell` shows it for every non-idle pipeline state and hides it on idle, so a hotkey-driven request always has on-screen feedback even when the settings window is closed. The status pill stays small and operational, matching the Typeless-style loop. The fallback card is a contained exception: `#AppShell` enlarges the same window to present an unpasted result without taking focus from `@User`'s app, and shrinks it back to the pill once the result is dismissed or a new request begins.
