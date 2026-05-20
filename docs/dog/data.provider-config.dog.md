# Data: ProviderConfig

## Description

Per-slot engine configuration consumed by `#ProviderGateway`, embedded in `&AppSettings`.

## Fields

- `transcription`: backend for the Transcription slot; its model is an internal default and not user-selectable.
- `transform`: backend and model for the Transform slot, which serves the Dictate and Translate tasks.
- `command`: backend, model, and web-grounding flag for the Command slot.
- `backend`: inference backend for a slot, either `openai` or `local`.

## Notes

`&ProviderConfig` keeps engines swappable without changing `#Pipeline`. Only the OpenAI backend is functional in v0.1; `local` is a reserved seam surfaced as a disabled "coming soon" option. Credentials are resolved from `&SecretReference` at engine construction, so no shared API key is threaded through the pipeline. Model names remain internal defaults except for the Transform and Command slots, which v0.1 exposes to `@User`.
