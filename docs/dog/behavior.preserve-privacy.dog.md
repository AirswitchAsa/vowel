# Behavior: PreservePrivacy

## Condition

Any Vowel feature handles credentials, audio, transcripts, selected text, clipboard text, model responses, history, or settings.

## Description

`#SecretStorage`, `#LocalConfig`, `#Pipeline`, and `#ProviderGateway` keep sensitive values out of plaintext config, logs, telemetry, crash reports, and inappropriate local history fields.

## Outcome

Vowel remains local-first: no login, no app-owned backend, no telemetry by default, and local-only history that `@User` can disable or clear.

## Notes

Direct provider calls to `@AIProvider` are allowed only because `@User` supplies their own provider key.
