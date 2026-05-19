# Data: ProviderConfig

## Description

Vendor-neutral provider request configuration consumed by `#ProviderGateway`.

## Fields

- `provider_id`: stable provider identifier.
- `capability_id`: provider capability such as transcription, transformation, translation, or command.
- `model`: internal model name chosen by Vowel.
- `api_key_ref`: reference into `#SecretStorage`.
- `base_url`: optional provider endpoint override.
- `timeout_seconds`: provider request timeout.
- `temperature`: optional generation temperature for text transformation.

## Notes

`&ProviderConfig` keeps OpenAI replaceable without changing `#Pipeline`. Model names are internal defaults in v0.1, not user-facing settings.
