# Design

Vowel should look and feel like a sibling of the apps in:

```text
/Users/punny/Repositories/apps
```

The primary reference is:

```text
/Users/punny/Repositories/apps/packages/design-system
```

## Local Interpretation

The design system is CSS-first, with flat surfaces, hairline borders, restrained
type, pill controls, circular icon buttons, and semantic color roles mapped from
the Nihon palette.

Vowel vendors a small local subset in `src/lib/design-system.css` so the repo
can build without a private local package dependency.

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
- App section: mode, target language, hotkeys, permissions, and update trigger.
- History section: local history setting, storage status, history table, and clear-history affordance.
- Model section: OpenAI API key and automatic model routing.
- Onboarding checklist: key, microphone permission, accessibility permission,
  hotkey, test dictation.
- Recording overlay: deferred until the core settings and menu bar surfaces settle.
- Menu bar status: idle, recording, processing, error.
- History view: local recent outputs with clear/delete controls.

## Accent

Vowel uses the design-system role map with a green-blue action accent:

```text
--action: var(--nihon-seiheki)
```

This keeps it close to the house style while giving Vowel a voice-specific,
utility-app identity.
