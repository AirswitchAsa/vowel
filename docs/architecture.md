# Architecture

Vowel is split into narrow modules so macOS-specific integration and provider
details do not leak into the core pipeline. Every AI-facing module depends on a
vendor-neutral Rust protocol rather than an OpenAI-specific type.

## Pipeline Shape

Dictate:

```text
Hotkey Trigger
-> Audio Recorder
-> Transcriber
-> Transformer
-> Output Inserter
-> Local History
```

Translate:

```text
Hotkey Trigger
-> Audio Recorder
-> Transcriber
-> Translator / Transformer
-> Output Inserter
-> Local History
```

Command:

```text
Command Hotkey
-> Selected Text Collector
-> Audio Recorder
-> Transcriber
-> Command Runner / Transformer
-> Output Inserter
-> Local History
```

## Modules

### app_shell

Owns app lifecycle, window routing, tray/menu-bar behavior, and Tauri command
registration. Split into `app_shell::tray` (menu-bar menu) and
`app_shell::commands` (the `#[tauri::command]` handlers).

### hotkey

Parses user-facing shortcut labels and registers global hotkeys through the
Tauri global-shortcut plugin. Hotkey events drive `pipeline` recording
orchestration; the module holds no provider or macOS implementation detail.

### platform_macos

Owns macOS-specific behavior:

- global hotkeys
- microphone permission checks
- accessibility permission checks
- active app detection
- selected text retrieval
- clipboard snapshot and restore
- paste simulation

The rest of the app should ask this module for platform capabilities instead of
calling macOS APIs directly.

### audio

Owns recording lifecycle, temporary audio paths, and format metadata. Raw audio
is request-scoped and should not be written to history.

### providers

Defines vendor-neutral protocols:

- `Transcriber`
- `Transformer`
- `Translator`
- `CommandRunner`

OpenAI is the only v0.1 implementation target. The core pipeline should still
treat OpenAI as one implementation of these protocols, so later providers can be
added without changing mode orchestration.

Reserved future slots:

- `LocalTranscriber`
- `LocalTransformer`
- `WhisperKitTranscriber`
- `AnthropicTransformer`
- `OpenRouterTransformer`
- `OllamaTransformer`

### pipeline

Coordinates mode-specific execution. It receives provider protocol objects and
platform services, then moves through observable states:

```text
Idle -> Recording -> Transcribing -> Transforming -> Pasting -> Idle
```

`#Pipeline` must not know OpenAI request or response details.

### prompts

Contains versioned prompt builders for Dictate, Translate, and Command.

The Dictate prompt is responsible for auto-organization. It should turn raw
speech into the format the user likely meant to write while preserving meaning.

### storage

Owns local non-secret config, local history, and secret references. Secrets are
stored in macOS Keychain, not normal config files.

History stores final user-visible outputs and minimal metadata only. It should
not store raw audio, API keys, transient clipboard contents, or debug payloads.

### settings

Defines user-facing settings and defaults. v0.1 intentionally omits model
selection, provider selection, and recording-behavior selection from settings;
provider defaults are chosen internally and hold/toggle triggers are both
available.

### output

Owns insertion into the active app:

```text
save current clipboard
write final output to clipboard
simulate paste
restore previous clipboard
```

When Command mode has selected text, paste should replace that selection.

## Provider Config

Provider config should include:

- provider id
- capability id, such as transcription or text transformation
- internal model name
- API key reference
- base URL
- timeout
- temperature
- mode-specific options

These fields remain generic even while OpenAI is the only provider.

## macOS Target

Vowel can target a newer macOS release than the broadest possible Tauri default.
The initial recommendation is macOS 14+ for development simplicity, with the
option to raise this if selected-text or audio APIs benefit from a newer target.
