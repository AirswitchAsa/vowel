# Component: OutputInserter

## Description

Inserts final text into the active application by using clipboard paste simulation with clipboard restoration.

## State

`#OutputInserter` consumes final text, selected-text replacement intent, and platform clipboard services.

## Events

- Runs `!AutoPasteOutput`.
- Replaces selected text for `!CommandSelectedText` when selection context exists.
- Verifies macOS Accessibility trust before simulating copy or paste keystrokes.
- Restores the previous clipboard after paste attempts.

## Notes

Vowel does not expose Auto-paste or Copy-only settings in v0.1. Clipboard behavior should feel invisible to `@User`. Synthetic keystrokes are dropped silently when Accessibility access is missing, so `#OutputInserter` must check that permission up front and surface the actionable "Grant Accessibility access" error through `!HandlePipelineError` instead of relying on a failure return value.
