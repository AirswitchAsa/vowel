# Data: AppSettings

## Description

Non-secret user configuration persisted locally by `#LocalConfig`.

## Fields

- `default_mode`: `dictate`, `translate`, or `command`; defaults to `dictate`.
- `target_language`: target language for `!TranslateSpeech` from a common language list; defaults to `English`.
- `hotkey_label`: user-facing hotkey label; defaults to `fn`.
- `translate_hotkey_label`: user-facing Translate mode hotkey label; defaults to `Option+fn`.
- `command_hotkey_label`: user-facing Command mode hotkey label; defaults to `Shift+fn`.
- `microphone_device_name`: selected microphone name, or unset for auto-detect.
- `history`: `enabled` or `disabled`; defaults to `enabled`.

## Notes

`&AppSettings` must never contain API keys, raw transcripts, raw audio, selected text, clipboard text, provider responses, user-facing model selection, provider selection, or recording-behavior selection.
