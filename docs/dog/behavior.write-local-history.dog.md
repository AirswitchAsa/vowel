# Behavior: WriteLocalHistory

## Condition

`#Pipeline` completes `!HoldToTalkDictation`, `!TranslateSpeech`, or `!CommandSelectedText` and history is enabled in `&AppSettings`.

## Description

`#LocalConfig` stores a local-only `&HistoryEntry` containing the final user-visible output and minimal request metadata.

## Outcome

`@User` can review and clear recent local outputs without Vowel syncing data, sending telemetry, or storing secrets.

## Notes

v0.1 history is on by default. It must not store raw audio, API keys, transient clipboard contents, provider request payloads, or raw transcripts.
