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

The Selected Text Collector runs at hotkey time, before recording, so the
selection is read while the user's target text is still focused. It reads the
selection through the macOS Accessibility API (`AXSelectedText`) rather than a
synthetic copy keystroke, which would otherwise merge with the still-held
Command hotkey modifiers and fail.

## Modules

### app_shell

Owns app lifecycle, window routing, tray/menu-bar behavior, and Tauri command
registration. Split into `app_shell::tray` (menu-bar menu) and
`app_shell::commands` (the `#[tauri::command]` handlers). Vowel runs as a macOS
menu-bar accessory (no Dock icon); closing a window hides it so the tray can
reopen it. `app_shell` also owns the recording-overlay window: it shows and
hides it in step with pipeline status, streams the live microphone level to its
meter, and presents the fallback result card when output cannot be pasted.

### hotkey

Parses user-facing shortcut labels and registers hotkeys through two paths:
keyed shortcuts (a modifier plus a regular key) go through the Tauri
global-shortcut plugin, while modifier-only labels such as `fn` are captured by
a macOS `CGEventTap` in `hotkey::modifier_capture`, which needs Input Monitoring
permission. Both paths feed a pure, OS-independent per-hotkey state machine that
turns raw key-down/key-up events into a hybrid hold/toggle gesture, and the
resolved actions drive `pipeline` recording orchestration. A five-minute
max-recording watchdog backs the machine so a missed key-up cannot strand a
recording. Only `modifier_capture`'s event tap is macOS-specific; the parsing
and state-machine logic stay OS-independent.

### platform_macos

Owns macOS-specific behavior:

- global hotkeys
- microphone permission checks
- accessibility permission checks
- active app detection
- selected text retrieval
- focused-element text-acceptance check
- clipboard snapshot and restore
- paste simulation

The rest of the app should ask this module for platform capabilities instead of
calling macOS APIs directly.

### audio

Owns recording lifecycle, temporary audio paths, and format metadata. Raw audio
is request-scoped and should not be written to history. It also exposes a live
input level, sampled cheaply in the capture callback, that drives the overlay
level meter.

### engines

Defines two mode-blind engine traits:

- `TranscriptionEngine` — audio to text.
- `LanguageEngine` — text to text.

The two implementations back three configured slots: Transcription, Transform
(Dictate and Translate tasks), and Command. Each slot has a backend enum of
`OpenAI` or `Local`; only OpenAI is implemented in v0.1, and the resolver's
`Local` branch returns a "not available yet" error. Engines resolve their own
credentials at construction, so the pipeline never threads a shared API key.
Prompt selection is not an engine concern — it lives in `pipeline`. The Command
language engine carries a web-grounding flag fixed at construction.

### pipeline

Coordinates mode-specific execution. It resolves engines for the request,
selects the system prompt for the task, and moves through observable states:

```text
Idle -> Recording -> Transcribing -> Transforming -> Pasting -> Idle
```

`#Pipeline` owns `run_pipeline` orchestration and the task-to-prompt mapping. It
must not know OpenAI request or response details.

Before inserting, the pipeline asks `platform_macos` whether the focused element
can accept text. When it can, the result is pasted as usual. When it cannot —
no text field is focused — the pipeline skips paste and presents the result in
the overlay fallback card so it is never lost.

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

Defines user-facing settings and defaults, including per-slot engine config:
`Transcription { backend }`, `Transform { backend, model }`, and
`Command { backend, model, web_grounding }`. v0.1 exposes Transform and Command
model pickers and backend dropdowns, but keeps the Transcription model internal
and omits recording-behavior selection — hold and toggle triggers are both
always available.

### output

Owns insertion into the active app:

```text
save current clipboard
write final output to clipboard
simulate paste
restore previous clipboard
```

When Command mode has selected text, paste should replace that selection.

## Engine Config

Each engine slot is configured independently:

- Transcription: backend only; the model is an internal default.
- Transform: backend and model; serves the Dictate and Translate tasks.
- Command: backend, model, and a web-grounding flag.

Default models are `gpt-4o-mini-transcribe` (Transcription), `gpt-5.4-nano`
(Transform), and `gpt-5.4-mini` (Command). The backend enum stays generic so a
local backend can drop in without changing pipeline orchestration.

## macOS Target

Vowel can target a newer macOS release than the broadest possible Tauri default.
The initial recommendation is macOS 14+ for development simplicity, with the
option to raise this if selected-text or audio APIs benefit from a newer target.
