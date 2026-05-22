# Component: AudioRecorder

## Description

Controls microphone recording lifecycle and produces temporary audio files.

## State

`#AudioRecorder` emits `&Recording` and participates in `&PipelineState` transitions.

## Events

- Starts recording when `#PlatformMacOS` receives the hold-to-talk trigger.
- Stops recording when the hotkey is released.
- Finalizes temporary audio for `#Pipeline`.
- Exposes a live input level, sampled in the capture callback, for the `#RecordingOverlay` meter.

## Notes

v0.1 should start recording quickly and avoid retaining raw audio after the request is complete. The input level is a cheap, throttled signal derived from the captured buffer, not retained audio.
