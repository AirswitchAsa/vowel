# Component: LocalConfig

## Description

Persists non-secret app settings and local-only history in the app config directory.

## State

`#LocalConfig` stores `&AppSettings`, `&HistoryEntry`, and may store `&SecretReference`.

## Events

- Loads defaults on first launch.
- Persists immediate settings changes from `#SettingsUI`.
- Writes `!WriteLocalHistory` entries.
- Clears history at `@User` request.

## Notes

Local history is on by default in v0.1, but it must store only final user-visible output and minimal metadata. It must not persist raw audio, raw transcripts, transient clipboard contents, selected text beyond the final output, provider request payloads, or secrets.
