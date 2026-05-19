# Component: PromptLibrary

## Description

Stores built-in prompts and mode-specific instructions.

## State

`#PromptLibrary` owns `&PromptVersion` entries for Dictate and Translate.

## Events

- Provides dictation prompt for `!HoldToTalkDictation`.
- Provides translation prompt for `!TranslateSpeech`.

## Notes

Prompts must instruct the model to return only final output text.
