# Component: ProviderGateway

## Description

Vendor-neutral provider protocol boundary for transcription, text transformation, translation, and command execution.

## State

`#ProviderGateway` consumes `&ProviderConfig` and `&SecretReference`.

## Events

- Sends `&Recording` to `@AIProvider` for transcription.
- Sends transcripts and prompts to `@AIProvider` for dictation organization, translation, or command transformation.
- Returns final text to `#Pipeline`.

## Notes

OpenAI is the only v0.1 implementation. `#Pipeline` must depend on protocols such as Transcriber, Transformer, Translator, and CommandRunner rather than OpenAI-specific clients. Local provider placeholders may exist, but local inference is not part of v0.1 behavior.
