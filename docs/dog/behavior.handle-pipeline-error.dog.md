# Behavior: HandlePipelineError

## Condition

Any step in `!HoldToTalkDictation`, `!TranslateSpeech`, `!CommandSelectedText`, `!AutoPasteOutput`, or `!WriteLocalHistory` fails.

## Description

`#Pipeline` transitions to error state and returns a plain-English message that explains what happened and how `@User` can recover.

## Outcome

`#SettingsUI`, `#RecordingOverlay`, or menu bar status can show an actionable error without exposing sensitive data.

## Notes

Expected errors include missing API key, invalid API key, microphone denial, accessibility denial, paste failure, network failure, provider timeout, provider rate limit, unsupported audio format, empty transcription, and malformed model response. A focused element that cannot accept text is not an error: `!AutoPasteOutput` presents the result in the `#RecordingOverlay` fallback card instead.
