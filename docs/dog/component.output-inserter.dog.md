# Component: OutputInserter

## Description

Inserts final text into the active application by using clipboard paste simulation with clipboard restoration.

## State

`#OutputInserter` consumes final text, selected-text replacement intent, and platform clipboard services.

## Events

- Runs `!AutoPasteOutput`.
- Replaces selected text for `!CommandSelectedText` when selection context exists.
- Restores the previous clipboard after paste attempts.

## Notes

Vowel does not expose Auto-paste or Copy-only settings in v0.1. Clipboard behavior should feel invisible to `@User`.
