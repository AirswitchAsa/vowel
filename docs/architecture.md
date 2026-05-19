# Architecture

Vokal is split into narrow modules so macOS-specific integration and provider
details do not leak into the core pipeline.

```text
Hotkey Trigger
-> Audio Recorder
-> Transcriber
-> Transformer
-> Output Inserter
```

For Translate mode:

```text
Hotkey Trigger
-> Audio Recorder
-> Transcriber
-> Translator
-> Output Inserter
```

## Modules

### app_shell

Owns app lifecycle, window routing, tray/menu-bar behavior, and Tauri command
registration.

### platform_macos

Owns macOS-specific behavior:

- global hotkeys
- microphone permission checks
- accessibility permission checks
- clipboard access
- paste simulation

### audio

Owns recording lifecycle, temporary audio paths, and format metadata.

### providers

Defines vendor-neutral traits:

- `Transcriber`
- `Transformer`
- `Translator`

The only v0.1 implementation target is OpenAI. Local inference slots are kept as
future structs but are not implemented.

### pipeline

Coordinates mode-specific execution. It receives provider trait objects and does
not know OpenAI request details.

### prompts

Contains versioned prompt builders for Dictate and Translate.

### storage

Owns local non-secret config and secret references. Secrets are stored in
macOS Keychain, not normal config files.

### settings

Defines user-facing settings and defaults.

### output

Owns clipboard copy and paste simulation. v0.1 does not restore the previous
clipboard after paste.

## Provider Config

Provider config should include:

- provider id
- model name
- API key reference
- base URL
- timeout
- temperature
- mode-specific options

The app should keep these fields generic even while OpenAI is the only provider.

## macOS Target

Vokal can target a newer macOS release than the broadest possible Tauri default.
The initial recommendation is macOS 14+ for development simplicity, with the
option to raise this if a chosen audio or permission API needs it.
