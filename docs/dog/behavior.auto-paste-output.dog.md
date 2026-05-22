# Behavior: AutoPasteOutput

## Condition

`#Pipeline` has final output text from `!HoldToTalkDictation`, `!TranslateSpeech`, or `!CommandSelectedText`.

## Description

`#Pipeline` asks `#PlatformMacOS` whether the focused element can accept text. When it can, `#OutputInserter` snapshots the current clipboard, copies the final text, simulates paste into the active application, and restores the previous clipboard contents. When it cannot, `#Pipeline` skips paste and presents the final text in the `#RecordingOverlay` fallback card, which offers copy and dismiss controls without taking focus from `@User`'s app.

## Outcome

When a text field is focused, the active app receives the final text and the previous clipboard is restored. When none is, the result is not lost: it appears in the overlay fallback card for `@User` to copy. If paste itself fails, `@User` receives an actionable error and the final text remains recoverable from local history when history is enabled.

## Notes

Clipboard use during paste is an implementation detail, not a user-facing output mode. The fallback card's copy action intentionally replaces the clipboard rather than restoring it, because `@User` explicitly asked for the result there. The fallback appears only when insertion cannot happen — a successful paste shows nothing extra.
