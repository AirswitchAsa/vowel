# Component: Pipeline

## Description

Coordinates the voice input flow without knowing provider-specific or macOS-specific details.

## State

`#Pipeline` owns request-scoped `&PipelineState` transitions.

## Events

- Runs `!HoldToTalkDictation`.
- Runs `!TranslateSpeech`.
- Runs `!CommandSelectedText`.
- Runs `!WriteLocalHistory` after completed outputs when enabled.
- Calls `#AudioRecorder`, `#ProviderGateway`, `#PromptLibrary`, and `#OutputInserter`.
- Checks whether the focused element can accept text before inserting, routing the result to `#OutputInserter` or to the `#RecordingOverlay` fallback.

## Notes

`#Pipeline` should preserve user meaning, support dictation auto-organization, and never invent facts. It should surface actionable errors through `!HandlePipelineError`. A completed result must never be lost: when no text field can receive it, `#Pipeline` presents it through the `#RecordingOverlay` fallback instead of pasting into nothing.
