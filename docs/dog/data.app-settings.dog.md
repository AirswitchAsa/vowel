# Data: AppSettings

## Description

Non-secret user configuration persisted locally by `#LocalConfig`.

## Fields

- `target_language`: target language for `!TranslateSpeech` from a common language list; defaults to `English`.
- `hotkey_label`: user-facing hotkey label; defaults to `fn`.
- `translate_hotkey_label`: user-facing Translate mode hotkey label; defaults to `Option+fn`.
- `command_hotkey_label`: user-facing Command mode hotkey label; defaults to `Shift+fn`.
- `microphone_device_name`: selected microphone name, or unset for auto-detect.
- `history`: `enabled` or `disabled`; defaults to `enabled`.
- `transcription`: Transcription engine slot configuration; see `&ProviderConfig`.
- `transform`: Transform engine slot configuration for the Dictate and Translate tasks; see `&ProviderConfig`.
- `command`: Command engine slot configuration, including the web-grounding flag; see `&ProviderConfig`.

## Notes

`&AppSettings` must never contain API keys, raw transcripts, raw audio, selected text, clipboard text, provider responses, or recording-behavior selection. v0.1 does expose per-engine backend and model selection for the Transform and Command slots; the Transcription model stays internal and backends other than OpenAI are not yet functional. There is no default-mode field: each trigger carries its own mode and the in-app test always exercises Dictate.
