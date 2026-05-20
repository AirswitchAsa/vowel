# Design

Vowel uses a flat, operational visual language: flat surfaces, hairline borders,
restrained type, pill controls, circular icon buttons, and semantic color roles.

## Design Tokens

The design system is CSS-first. Vowel vendors a small, self-contained subset of
tokens and primitives in `src/lib/design-system.css`, so the repository builds
with no external or private design dependency.

## Vowel UI Principles

- Make the first screen an actual settings/control surface, not a landing page.
- Keep the chrome quiet and operational.
- Use visible status states for the voice pipeline.
- Use the left sidebar as the top-level switcher for App, History, and Model settings.
- Use segmented controls for compact option groups such as modes.
- Use switches for binary settings such as local history.
- Use pill shortcut chips that switch into recording mode when clicked.
- Use compact rows for permissions and setup state.
- Avoid stacked cards and decorative gradients.
- Apply settings immediately instead of asking for an explicit Save action.
- Copy Typeless's core interaction: hold shortcut, speak, release, insert.

## Primary Surfaces

- Settings window: App, History, and Model sections in the left sidebar.
- App section: a setup Status panel, mode, target language, microphone, hotkeys, and permissions.
- History section: local history setting, storage status, history table, and clear-history affordance.
- Model section: OpenAI API key, per-slot engine backend and model selection, and a Command web-grounding toggle.
- Recording overlay: a small always-on-top status pill shown during a hotkey-driven request.
- Menu bar status: idle, recording, processing, error.

## Accent

Vowel uses the design-system role map with a green-blue action accent:

```text
--action: var(--nihon-seiheki)
```

This keeps it close to the house style while giving Vowel a voice-specific,
utility-app identity.
