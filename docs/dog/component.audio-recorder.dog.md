# Component: AudioRecorder

## Description

Controls microphone recording lifecycle and produces temporary audio files.

## State

`#AudioRecorder` emits `&Recording` and participates in `&PipelineState` transitions.

## Events

- Starts recording when `#PlatformMacOS` receives the hold-to-talk trigger.
- Stops recording when the hotkey is released.
- Finalizes temporary audio for `#Pipeline`.

## Notes

v0.1 should start recording quickly and avoid retaining raw audio after the request is complete.
