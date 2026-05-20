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
docs/              architecture, DOG specs, design, privacy, product notes
eval/              standalone OpenAI API test and evaluation harness
src/               Svelte + TypeScript frontend (lib/, routes/)
static/            static assets, including the recording-overlay window
src-tauri/
  src/
    app_shell/       app lifecycle, menu-bar tray, Tauri command handlers
    audio/           microphone recording
    engines/         transcription and language engine traits, OpenAI impls
    hotkey/          shortcut parsing, hold/toggle state machine, fn capture
    output/          clipboard-restoring paste insertion
    pipeline/        mode-specific orchestration
    platform_macos/  macOS permissions, clipboard, paste, selected text
    prompts/         versioned system prompts
    settings/        user settings and defaults
    storage/         local config, history, Keychain secret references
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

## Evaluation

`eval/` is a standalone Rust harness that exercises the live OpenAI endpoints
Vowel uses and scores them — word error rate for transcription and an
LLM-as-judge rubric for transform and command quality:

```bash
cd eval
OPENAI_API_KEY=sk-... cargo run
```

## Design System

Vowel vendors its design tokens and primitives as a small, self-contained CSS
subset in `src/lib/design-system.css`, so the repository builds with no external
or private design dependency. See [docs/design.md](docs/design.md).

## Status

The v0.1 feature set is implemented: Dictate, Translate, and Command modes; the
recording pipeline; OpenAI transcription and transformation; Keychain-backed key
storage; the global hotkey including bare `fn` capture; selected-text capture;
clipboard-restoring paste; local history; the menu-bar tray; and the recording
overlay.

Vowel is macOS-only and targets macOS 14+. It is covered by the test suite, a
release bundle build, and a live evaluation run against the OpenAI API; broad
on-device testing is still ongoing.

## Roadmap

- Local, on-device transcription and language models behind the existing engine
  backend seam
- Windows support behind the `platform_macos` boundary
- Packaging, code signing, and notarized releases
