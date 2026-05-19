# Vowel

Vowel is a local-first voice input app for macOS. Hold a hotkey, speak
naturally, and insert polished, organized text into the active app.

It is inspired by products like Typeless, but takes a different posture:

- no login
- no subscription requirement
- no app-owned backend
- bring your own OpenAI key
- API keys stored in macOS Keychain
- local history by default
- no telemetry by default
- provider-neutral architecture from day one

## Scope

v0.1 targets macOS only and focuses on three modes:

- **Dictate**: speech to polished, auto-organized text
- **Translate**: speech to polished text in a selected target language
- **Command**: spoken instruction plus selected on-screen text to replacement text

Local inference, cloud sync, accounts, payments, plugin systems, and Windows
support are intentionally deferred.

## Stack

- Tauri 2
- Rust backend
- Svelte + TypeScript frontend
- macOS Keychain for secrets
- local config and local history storage for non-secret state

Tauri 2 is the current stable major line. Vowel uses it directly rather than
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
uvx --from dog-cli dog lint docs
uvx --from dog-cli dog format --check docs
```

VS Code can launch the web UI preview with **Run and Debug -> Preview Vowel UI**.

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
actors, behaviors, components, and data contracts used by Vowel.

Useful commands:

```bash
uvx --from dog-cli dog list -p docs/dog
uvx --from dog-cli dog get "!HoldToTalkDictation" -p docs/dog
uvx --from dog-cli dog lint docs
```

## Design System

Vowel follows the local Spicadust design-system language from:

```text
/Users/punny/Repositories/apps/packages/design-system
```

The app vendors a small CSS subset for now so the open-source repo remains
self-contained. See [docs/design.md](docs/design.md).

## Current Limitations

This is a scaffold. The UI and Rust modules establish boundaries, but the
recording, OpenAI requests, Keychain calls, hotkey handling, selected-text
capture, local history storage, and paste simulation are milestone stubs.

## Roadmap

1. Settings persistence, local history storage, and Keychain-backed OpenAI key storage
2. Hold-to-talk global hotkey and command hotkey
3. Microphone permission flow and audio recording
4. OpenAI transcription behind the provider protocol
5. Dictation auto-organization and clipboard-restoring paste
6. Translate mode with common target language list
7. Command mode with selected-text replacement
8. Onboarding, packaging, and release signing
