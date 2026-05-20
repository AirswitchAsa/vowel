# Behavior: FirstTimeSetup

## Condition

`@User` launches Vowel for the first time or opens setup with missing required configuration.

## Description

v0.1 has no separate onboarding wizard. `#SettingsUI` shows a Status panel on the dashboard that lists every unmet requirement — OpenAI API key, microphone permission, accessibility permission, and Input Monitoring permission — each with a direct action that resolves it.

## Outcome

`@User` can start `!HoldToTalkDictation` once the Status panel reports no outstanding items: a configured OpenAI key and the required macOS permissions.

## Notes

v0.1 setup must not require login, telemetry consent, cloud sync, payments, or an app-owned backend. Setup is surfaced inline on the dashboard rather than as a blocking wizard, so `@User` can configure Vowel in any order.
