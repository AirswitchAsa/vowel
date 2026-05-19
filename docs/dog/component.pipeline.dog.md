# Component: Pipeline

## Description

Coordinates the voice input flow without knowing provider-specific or macOS-specific details.

## State

`#Pipeline` owns request-scoped `&PipelineState` transitions.

## Events

- Runs `!HoldToTalkDictation`.
- Runs `!TranslateSpeech`.
- Calls `#AudioRecorder`, `#ProviderGateway`, `#PromptLibrary`, and `#OutputInserter`.

## Notes

`#Pipeline` should preserve user meaning and never invent facts. It should surface actionable errors through `!HandlePipelineError`.
