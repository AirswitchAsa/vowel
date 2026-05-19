# Component: PromptLibrary

## Description

Stores built-in prompts and mode-specific instructions.

## State

`#PromptLibrary` owns `&PromptVersion` entries for Dictate, Translate, and Command.

## Events

- Provides dictation prompt for `!HoldToTalkDictation`.
- Provides translation prompt for `!TranslateSpeech`.
- Provides command prompt for `!CommandSelectedText`.

## Notes

Prompts must instruct the model to return only final output text. The Dictate prompt must include auto-organization rules for paragraphs, bullets, lists, notes, and short messages.
