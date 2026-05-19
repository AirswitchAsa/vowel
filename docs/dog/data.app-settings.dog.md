# Data: AppSettings

## Description

Non-secret user configuration persisted locally by `#LocalConfig`.

## Fields

- `default_mode`: `dictate`, `translate`, or `command`; defaults to `dictate`.
- `target_language`: target language for `!TranslateSpeech` from a common language list; defaults to `English`.
- `hotkey_label`: user-facing hotkey label; defaults to `fn`.
- `command_hotkey_label`: user-facing Command mode hotkey label; defaults to `Option+fn`.
- `recording_behavior`: `hold_to_talk` or `toggle`; defaults to `hold_to_talk`.
- `history`: `enabled` or `disabled`; defaults to `enabled`.
- `provider_id`: provider identifier; v0.1 uses `openai`.

## Notes

`&AppSettings` must never contain API keys, raw transcripts, raw audio, selected text, clipboard text, provider responses, or user-facing model selection.
