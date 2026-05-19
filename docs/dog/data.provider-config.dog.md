# Data: ProviderConfig

## Description

Vendor-neutral provider request configuration consumed by `#ProviderGateway`.

## Fields

- `provider_id`: stable provider identifier.
- `model`: model name.
- `api_key_ref`: reference into `#SecretStorage`.
- `base_url`: optional provider endpoint override.
- `timeout_seconds`: provider request timeout.
- `temperature`: optional generation temperature for text transformation.

## Notes

`&ProviderConfig` keeps OpenAI replaceable without changing `#Pipeline`.
