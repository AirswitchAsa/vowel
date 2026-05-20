# Behavior: HoldToTalkDictation

## Condition

`@User` activates the configured hotkey while a text field is active in another macOS app, either by holding it down or by tapping it to toggle recording on.

## Description

`#PlatformMacOS` captures the hotkey, `#AudioRecorder` records speech, `#ProviderGateway` transcribes the resulting `&Recording`, `#PromptLibrary` supplies the dictation prompt, and `#Pipeline` transforms the transcript into polished, auto-organized text.

## Outcome

`#OutputInserter` inserts final text that preserves meaning, removes filler words and false starts, fixes punctuation, keeps the original language, organizes the writing shape, and avoids adding facts.

## Notes

The default hotkey label is `fn` to copy the current Typeless interaction. Because `fn` and other modifier-only labels cannot be registered as global shortcuts, `#PlatformMacOS` captures them with a macOS event tap that requires Input Monitoring permission; keyed shortcuts still go through the global-shortcut plugin. The hotkey is hybrid with no user setting: holding it records until release, while a short tap (under roughly 250 ms) toggles recording on until the next tap. A pure, OS-independent state machine drives this per hotkey, and a five-minute maximum-recording cap guards against a missed key-up.
