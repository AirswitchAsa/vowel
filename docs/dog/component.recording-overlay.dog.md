# Component: RecordingOverlay

## Description

Minimal visible feedback surface for recording and processing state.

## State

`#RecordingOverlay` renders `&PipelineState`.

## Events

- Shows recording immediately when hotkey capture begins.
- Shows transcribing, transforming, pasting, and error states as the request progresses.

## Notes

The overlay should stay small and operational, matching the Typeless-style loop rather than becoming a large modal.
