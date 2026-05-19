# Behavior: AutoPasteOutput

## Condition

`#Pipeline` has final output text from `!HoldToTalkDictation`, `!TranslateSpeech`, or `!CommandSelectedText`.

## Description

`#OutputInserter` asks `#PlatformMacOS` to snapshot the current clipboard, copy the final text, simulate paste into the active application, and restore the previous clipboard contents.

## Outcome

The active app receives the final text and the previous clipboard is restored. If paste fails, `@User` receives an actionable error and the final text remains recoverable from local history when history is enabled.

## Notes

Clipboard use is an implementation detail, not a user-facing output mode.
