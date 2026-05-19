# Data: HistoryEntry

## Description

Local-only record of a completed user-visible output.

## Fields

- `id`: local identifier.
- `created_at`: local timestamp.
- `mode`: `dictate`, `translate`, or `command`.
- `final_text`: final inserted output.
- `target_language`: optional target language for `!TranslateSpeech`.
- `status`: success or short error summary.

## Notes

`&HistoryEntry` must not contain raw audio, API keys, transient clipboard contents, provider request payloads, or raw transcripts.
