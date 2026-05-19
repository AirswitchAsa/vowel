# Behavior: HoldToTalkDictation

## Condition

`@User` holds the configured hotkey while a text field is active in another macOS app.

## Description

`#PlatformMacOS` captures the hotkey, `#AudioRecorder` records speech, `#ProviderGateway` transcribes the resulting `&Recording`, `#PromptLibrary` supplies the dictation prompt, and `#Pipeline` transforms the transcript into polished, auto-organized text.

## Outcome

`#OutputInserter` inserts final text that preserves meaning, removes filler words and false starts, fixes punctuation, keeps the original language, organizes the writing shape, and avoids adding facts.

## Notes

The default hotkey label is `fn` to copy the current Typeless interaction. Implementation may need a fallback if raw `fn` capture is unreliable.
