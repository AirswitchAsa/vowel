# Vokal

Vokal is a local-first voice input app for macOS. Hold a hotkey, speak naturally,
and insert polished text into the active app.

It is inspired by products like Typeless, but takes a different posture:

- no login
- no subscription requirement
- no app-owned backend
- bring your own OpenAI key
- API keys stored in macOS Keychain
- no telemetry by default
- provider-neutral architecture from day one

## Scope

v0.1 targets macOS only and focuses on two modes:

- **Dictate**: speech to polished text
- **Translate**: speech to polished text in a target language

Command mode, selected-text replacement, local inference, history, cloud sync,
and plugin systems are intentionally deferred.

## Stack

- Tauri 2
- Rust backend
- Svelte + TypeScript frontend
- macOS Keychain for secrets
- local config for non-secret settings

Tauri 2 is the current stable major line. Vokal uses it directly rather than
starting on Tauri 1 and migrating later.

## Development

```bash
npm install
npm run tauri dev
```

Useful checks:

```bash
npm run check
npm run build
cargo check --manifest-path src-tauri/Cargo.toml
```

## Repository Layout

```text
docs/
  architecture.md
  dog/
  design.md
  privacy.md
  product.md
src-tauri/
  src/
    app_shell/
    platform_macos/
    audio/
    providers/
    pipeline/
    prompts/
    storage/
    settings/
    output/
src/
  lib/
  routes/
```

## DOG Specs

Software behavior specs live in [docs/dog](docs/dog). They define the project,
actors, behaviors, components, and data contracts used by Vokal.

Useful commands:

```bash
uvx --from dog-cli dog list -p docs/dog
uvx --from dog-cli dog get "!HoldToTalkDictation" -p docs/dog
uvx --from dog-cli dog lint docs
```

## Design System

Vokal follows the local Spicadust design-system language from:

```text
/Users/punny/Repositories/apps/packages/design-system
```

The app vendors a small CSS subset for now so the open-source repo remains
self-contained. See [docs/design.md](docs/design.md).

## Current Limitations

This is a scaffold. The UI and Rust modules establish boundaries, but the
recording, OpenAI requests, Keychain calls, hotkey handling, and paste
simulation are milestone stubs.

## Roadmap

1. Settings persistence and Keychain-backed OpenAI key storage
2. Hold-to-talk global hotkey
3. Microphone permission flow and audio recording
4. OpenAI transcription
5. Dictation polishing and clipboard paste
6. Translate mode
7. Onboarding, packaging, and release signing
