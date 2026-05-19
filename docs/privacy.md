# Privacy

Vowel is local-first.

## No Login

The app does not require account creation.

## No App-Owned Backend

v0.1 network requests go directly from the user's Mac to the configured AI
provider. Vowel does not proxy requests through an app-owned backend.

## API Keys

API keys must be stored in macOS Keychain. They must not be written to:

- app config files
- logs
- crash reports
- local history

## Telemetry

Telemetry is off by default and not implemented in v0.1.

## History

History is local-only and enabled by default in v0.1.

History may store:

- timestamp
- mode
- final inserted output
- target language for Translate mode
- short status or error summary

History must not store:

- API keys
- raw audio
- transient clipboard contents
- provider request payloads
- provider response metadata beyond the final user-visible output

Raw transcripts are intentionally excluded from v0.1 history unless a future
setting explicitly opts into storing them.

## Clipboard

The clipboard is an implementation detail for insertion. Vowel should snapshot
the current clipboard, temporarily place the final output on the clipboard,
simulate paste, and restore the previous clipboard after the paste attempt.

## Logging

Logs must never include:

- API keys
- raw audio
- full transcripts
- model responses
- selected text
- clipboard contents
