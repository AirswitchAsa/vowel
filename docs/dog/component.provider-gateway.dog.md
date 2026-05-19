# Component: ProviderGateway

## Description

Vendor-neutral provider boundary for transcription and text transformation.

## State

`#ProviderGateway` consumes `&ProviderConfig` and `&SecretReference`.

## Events

- Sends `&Recording` to `@AIProvider` for transcription.
- Sends transcripts and prompts to `@AIProvider` for polishing or translation.
- Returns final text to `#Pipeline`.

## Notes

OpenAI is the only v0.1 implementation. Local provider placeholders may exist, but local inference is not part of v0.1 behavior.
