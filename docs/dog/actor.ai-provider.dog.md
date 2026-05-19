# Actor: AIProvider

## Description

An external AI service configured by the user. For v0.1 this is OpenAI only.

## Notes

`@AIProvider` receives direct requests from the user's Mac. Vokal must not proxy calls through an app-owned backend. Provider credentials are referenced by `&SecretReference`.
