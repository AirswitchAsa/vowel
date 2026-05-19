# Data: SecretReference

## Description

A non-secret pointer to a credential stored in macOS Keychain by `#SecretStorage`.

## Fields

- `provider_id`: provider identifier such as `openai`.
- `account`: account or key slot name for the provider credential.

## Notes

`&SecretReference` may be stored in local config. The secret value itself must not be stored in `&AppSettings` or logs.
