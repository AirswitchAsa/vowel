# Behavior: PreservePrivacy

## Condition

Any Vokal feature handles credentials, audio, transcripts, selected text, clipboard text, model responses, or settings.

## Description

`#SecretStorage`, `#LocalConfig`, `#Pipeline`, and `#ProviderGateway` keep sensitive values out of plaintext config, logs, telemetry, crash reports, and local history.

## Outcome

Vokal remains local-first: no login, no app-owned backend, no telemetry by default, and no history in v0.1.

## Notes

Direct provider calls to `@AIProvider` are allowed only because `@User` supplies their own provider key.
