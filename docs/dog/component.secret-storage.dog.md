# Component: SecretStorage

## Description

Secure storage boundary for provider credentials.

## State

`#SecretStorage` stores secret values in macOS Keychain and returns `&SecretReference` values to non-secret config.

## Events

- Saves OpenAI API key during `!StoreAPIKey`.
- Reads provider key for `#ProviderGateway`.
- Deletes provider key when requested by `@User`.

## Notes

Secrets must never be written to plaintext config, logs, local history, or crash reports.
