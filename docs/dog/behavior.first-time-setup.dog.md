# Behavior: FirstTimeSetup

## Condition

`@User` launches Vokal for the first time or opens setup with missing required configuration.

## Description

`#SettingsUI` guides `@User` through OpenAI API key setup, microphone permission, accessibility permission, hotkey confirmation, default mode, target language, and a test recording.

## Outcome

`@User` can start `!HoldToTalkDictation` with a configured OpenAI key and required macOS permissions.

## Notes

v0.1 setup must not require login, telemetry consent, cloud sync, payments, or an app-owned backend.
