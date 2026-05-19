# Data: PipelineState

## Description

The current observable state of a voice input request.

## Fields

- `idle`: no active request.
- `recording`: audio capture is active.
- `transcribing`: recorded audio is being sent to a transcriber.
- `transforming`: transcript, translation, or command context is being transformed into final text.
- `pasting`: final text is being copied or pasted into the active app.
- `error`: request failed and needs user-visible recovery.

## Notes

`&PipelineState` drives `#RecordingOverlay`, menu bar status, and settings test controls.
