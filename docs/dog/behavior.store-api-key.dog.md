# Behavior: StoreAPIKey

## Condition

`@User` enters or updates an OpenAI API key in `#SettingsUI`.

## Description

`#SecretStorage` stores the credential in macOS Keychain and `#LocalConfig` stores only a `&SecretReference`.

## Outcome

`#ProviderGateway` can resolve the API key for direct calls to `@AIProvider`, while `&AppSettings` remains free of plaintext secrets.

## Notes

The API key must not appear in logs, local config, frontend state dumps, or errors.
