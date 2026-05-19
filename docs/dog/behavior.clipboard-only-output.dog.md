# Behavior: ClipboardOnlyOutput

## Condition

`#Pipeline` has final output text and output behavior in `&AppSettings` is `clipboard_only`.

## Description

`#OutputInserter` copies the final text to the clipboard without simulating paste.

## Outcome

`@User` can manually paste the result.

## Notes

Clipboard-only output is also the fallback when accessibility permission or paste simulation fails.
