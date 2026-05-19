# Design

Vokal should look and feel like a sibling of the apps in:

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

Vokal vendors a small local subset in `src/lib/design-system.css` so the repo
can build without a private local package dependency.

## Vokal UI Principles

- Make the first screen an actual settings/control surface, not a landing page.
- Keep the chrome quiet and operational.
- Use visible status states for the voice pipeline.
- Use segmented controls for modes.
- Use switches for binary settings.
- Use compact rows for permissions and setup state.
- Avoid stacked cards and decorative gradients.
- Copy Typeless's core interaction: hold shortcut, speak, release, insert.

## Primary Surfaces

- Settings window: API key, models, hotkey, mode, target language, output.
- Onboarding checklist: key, microphone permission, accessibility permission,
  hotkey, test dictation.
- Recording overlay: tiny status bubble with state and elapsed time.
- Menu bar status: idle, recording, processing, error.

## Accent

Vokal uses the design-system role map with a green-blue action accent:

```text
--action: var(--nihon-seiheki)
```

This keeps it close to the house style while giving Vokal a voice-specific,
utility-app identity.
