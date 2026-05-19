# Data: AppSettings

## Description

Non-secret user configuration persisted locally by `#LocalConfig`.

## Fields

- `default_mode`: `dictate` or `translate`; defaults to `dictate`.
- `target_language`: target language for `!TranslateSpeech`; defaults to `English`.
- `hotkey_label`: user-facing hotkey label; defaults to `fn`.
- `recording_behavior`: `hold_to_talk` or `toggle`; defaults to `hold_to_talk`.
- `output_behavior`: `auto_paste` or `clipboard_only`; defaults to `auto_paste`.
- `history`: v0.1 only supports `off`.
- `provider_id`: provider identifier; v0.1 uses `openai`.
- `models`: transcription and polish model names.

## Notes

`&AppSettings` must never contain API keys, raw transcripts, raw audio, selected text, clipboard text, or provider responses.
