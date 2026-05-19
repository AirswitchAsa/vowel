# Product

Vokal optimizes one loop:

```text
hold hotkey -> speak naturally -> get excellent text -> insert instantly
```

## v0.1 Decisions

- Platform: macOS only
- Framework: Tauri 2
- Frontend: Svelte + TypeScript
- Provider: OpenAI only, behind vendor-neutral traits
- Backend: none
- Login: none
- Telemetry: off by default; not implemented in v0.1
- Secret storage: macOS Keychain
- Output: clipboard + paste simulation, no clipboard restoration in v0.1
- History: off; no local history database in v0.1
- Recording: Typeless-style hold-to-talk as the default interaction
- Modes: Dictate and Translate only
- License: Apache-2.0

## Milestone Shape

### Milestone 0: Repo Bootstrap

- Tauri 2 + Svelte scaffold
- design-system-inspired settings/onboarding UI
- product, architecture, privacy, and design docs
- provider trait stubs
- pipeline placeholder
- macOS platform boundary stubs

### Milestone 1: Settings and Secrets

- settings persistence for non-secret values
- OpenAI API key entry
- Keychain-backed secret storage
- model selectors
- permission checklist

### Milestone 2: Recording

- hold-to-talk global hotkey
- microphone permission flow
- temporary audio file capture
- recording state updates

### Milestone 3: Transcription

- OpenAI transcription provider
- empty transcript and provider error handling
- debug/test dictation surface

### Milestone 4: Dictation Pipeline

- dictation prompt
- polish model call
- clipboard copy
- paste simulation

### Milestone 5: Translate Mode

- target language setting
- translation prompt
- translated output paste

### Milestone 6: Packaging Polish

- onboarding flow
- permission recovery UX
- app icon
- signed local build path
