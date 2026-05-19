# Privacy

Vokal is local-first.

## No Login

The app does not require account creation.

## No App-Owned Backend

v0.1 network requests go directly from the user's Mac to the configured AI
provider. Vokal does not proxy requests through an app-owned backend.

## API Keys

API keys must be stored in macOS Keychain. They must not be written to:

- app config files
- logs
- crash reports
- local history

## Telemetry

Telemetry is off by default and not implemented in v0.1.

## History

History is off in v0.1. Vokal should not store raw audio, transcripts, model
outputs, selected text, or clipboard text unless a future setting explicitly
opts into local-only history.

## Logging

Logs must never include:

- API keys
- raw audio
- full transcripts
- model responses
- selected text
- clipboard contents
