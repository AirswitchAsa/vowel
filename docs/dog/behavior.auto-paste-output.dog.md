# Behavior: AutoPasteOutput

## Condition

`#Pipeline` has final output text and output behavior in `&AppSettings` is `auto_paste`.

## Description

`#OutputInserter` copies the final text to the clipboard and asks `#PlatformMacOS` to simulate paste into the active application.

## Outcome

The active app receives the final text. If paste fails, the result remains on the clipboard and `@User` receives an actionable error.

## Notes

v0.1 does not restore the previous clipboard after paste.
