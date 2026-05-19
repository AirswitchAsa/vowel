# Behavior: TranslateSpeech

## Condition

`@User` chooses Translate mode and records speech.

## Description

`#Pipeline` transcribes the speech, gets translation instructions from `#PromptLibrary`, and asks `#ProviderGateway` to produce natural written output in the target language from `&AppSettings`.

## Outcome

`#OutputInserter` inserts translated text only, with no explanation unless a future explicit feature adds that option.

## Notes

Translation is implemented as a transformation step in v0.1, even though the provider trait boundary can keep translator naming separate.
