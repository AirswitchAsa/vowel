# Component: OutputInserter

## Description

Copies final text to the clipboard and optionally simulates paste into the active application.

## State

`#OutputInserter` consumes final text and output behavior from `&AppSettings`.

## Events

- Runs `!AutoPasteOutput`.
- Falls back to clipboard-only output when paste simulation fails.

## Notes

v0.1 does not need to restore the previous clipboard contents after paste.
