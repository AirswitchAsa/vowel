# Behavior: CommandSelectedText

## Condition

`@User` activates Command mode while text is selected or the cursor is in a writable field.

## Description

`#Pipeline` captures the spoken instruction, asks `#PlatformMacOS` for selected text when available, gets Command instructions from `#PromptLibrary`, and asks `#ProviderGateway` to transform the selected text or generate replacement text.

## Outcome

`#OutputInserter` replaces the selected text with the command result, restores the previous clipboard, and records a local `&HistoryEntry` when history is enabled.

## Notes

Command mode may use Accessibility APIs first and temporary clipboard copy as a fallback for selected text. v0.1 must not execute destructive actions, shell commands, external API calls, or autonomous multi-step workflows.
