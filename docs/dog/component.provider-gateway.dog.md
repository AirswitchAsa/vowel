# Component: ProviderGateway

## Description

Engine boundary that turns audio into text and text into text through mode-blind, swappable engines.

## State

`#ProviderGateway` consumes per-slot engine configuration from `&ProviderConfig` and resolves `&SecretReference` credentials when an engine is constructed.

## Events

- Sends `&Recording` to `@AIProvider` through a transcription engine.
- Sends a system prompt and user content to `@AIProvider` through a language engine.
- Returns final text to `#Pipeline`.

## Notes

Two engine implementations — one transcription engine and one language engine — back three configured slots: Transcription, Transform (the Dictate and Translate tasks), and Command. Engines are mode-blind: `#Pipeline` selects the prompt, so task identity never leaks into an engine. Each slot has a backend of OpenAI or Local; only OpenAI is functional in v0.1, and the Local branch returns a clear "not available yet" error. The Command language engine carries a web-grounding capability fixed at construction; a failed grounded call surfaces as an ordinary transformation error with no non-grounded fallback.
