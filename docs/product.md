# Product

Vowel optimizes one loop:

```text
hold hotkey -> speak naturally -> get excellent text -> insert instantly
```

The product should feel less like a recorder and more like a writing assistant
that understands messy spoken intent.

## v0.1 Decisions

- Platform: macOS only
- macOS target: macOS 14+ unless a chosen API requires newer
- Framework: Tauri 2
- Frontend: Svelte + TypeScript
- Provider: OpenAI only, behind vendor-neutral Rust protocols
- Backend: none
- Login: none
- Telemetry: off by default; not implemented in v0.1
- Secret storage: macOS Keychain
- Output: insert into the active app when a text field is focused; otherwise surface the result in a copyable overlay card so it is never lost
- Clipboard: used internally for paste simulation, then restored after paste
- History: local-only and on by default
- Model selection: no user-facing model selector in v0.1
- Provider defaults: Vowel chooses low-cost defaults internally
- Recording: hold-to-talk and toggle triggers are both supported, with no behavior setting
- Modes: Dictate, Translate, and Command
- Translate target: common language list, English by default
- License: Apache-2.0

## v0.1 Feature Set

### Dictate

Dictate turns raw spoken thought into polished written text.

The transformer should:

- remove filler words, false starts, and obvious repetitions
- fix grammar and punctuation
- preserve meaning and tone
- auto-organize messy speech into paragraphs, bullets, lists, notes, or short messages
- respect spoken formatting cues such as "new paragraph" or "make this a list"
- avoid inventing facts
- avoid over-formatting simple one-line messages
- return only final output text

Pipeline:

```text
audio -> raw transcription -> organization / polish pass -> paste result
```

### Translate

Translate turns speech into natural written text in the selected target language.

- Target language is selected from a common list.
- English is the default target.
- Translation is implemented as a transformation step after transcription.
- The model returns only final translated text, with no explanation.

### Command

Command transforms selected on-screen text using a spoken instruction.

Primary flow:

```text
select text -> hold command hotkey -> speak instruction -> replace selected text
```

Examples:

- "Make this shorter."
- "Make this sound warmer."
- "Turn this into three bullets."
- "Translate this to English."

Selected-text retrieval should first use macOS Accessibility APIs when reliable.
The fallback is temporary clipboard copy:

```text
save clipboard -> simulate Cmd+C -> read selected text -> transform -> paste -> restore clipboard
```

If no selected text is available, Command may generate text at the cursor rather
than taking an unsupported external action.

## Milestone Shape

### Milestone 0: Repo Bootstrap

- Tauri 2 + Svelte scaffold
- design-system-inspired settings/onboarding UI
- product, architecture, privacy, design, and DOG docs
- provider protocol stubs
- pipeline placeholder
- macOS platform boundary stubs

### Milestone 1: Settings, Secrets, and History

- settings persistence for non-secret values
- immediate settings updates without a save button
- OpenAI API key entry
- Keychain-backed secret storage
- local-only history storage, enabled by default
- history table and clear history control
- permission checklist

### Milestone 2: Recording

- hold-to-talk global hotkey
- toggle recording global hotkey
- command hotkey
- pill shortcut recorder UI for configurable key combinations
- microphone permission flow
- temporary audio file capture
- recording state updates

### Milestone 3: Transcription

- OpenAI transcription provider behind `Transcriber`
- empty transcript and provider error handling
- debug/test dictation surface

### Milestone 4: Dictation Pipeline

- dictation auto-organization prompt
- OpenAI text transformation behind `Transformer`
- clipboard-restoring paste simulation
- history entry creation after successful output

### Milestone 5: Translate Mode

- common target language setting
- translation prompt
- translated output paste

### Milestone 6: Command Mode

- selected-text capture through macOS platform boundary
- spoken command transcription
- selected text plus instruction transformation
- replacement paste with clipboard restoration

### Milestone 7: Packaging Polish

- onboarding flow
- permission recovery UX
- app icon
- signed local build path
