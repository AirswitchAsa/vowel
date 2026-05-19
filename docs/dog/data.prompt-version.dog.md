# Data: PromptVersion

## Description

A stable identifier for a built-in prompt template in `#PromptLibrary`.

## Fields

- `id`: prompt identifier such as `dictation.v1` or `translation.v1`.
- `mode`: Vokal mode served by the prompt.
- `instructions`: built-in model instructions.

## Notes

Prompt changes that alter behavior should create or document a new `&PromptVersion`.
