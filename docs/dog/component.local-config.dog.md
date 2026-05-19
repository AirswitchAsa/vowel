# Component: LocalConfig

## Description

Persists non-secret app settings in the app config directory.

## State

`#LocalConfig` stores `&AppSettings` and may store `&SecretReference`.

## Events

- Loads defaults on first launch.
- Saves settings changes from `#SettingsUI`.

## Notes

Local history is off in v0.1, so `#LocalConfig` must not persist transcripts, responses, selected text, or raw audio.
