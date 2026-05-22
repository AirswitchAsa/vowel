# Component: PlatformMacOS

## Description

macOS-specific integration boundary.

## State

`#PlatformMacOS` reports `&PermissionSnapshot` and future active-app or hotkey state.

## Events

- Requests microphone permission for `!HoldToTalkDictation`.
- Requests accessibility permission for `!AutoPasteOutput` and `!CommandSelectedText`.
- Captures global hotkey events, including modifier-only hotkeys such as `fn` through a macOS event tap.
- Reports Input Monitoring permission, which the hotkey event tap requires.
- Performs clipboard access and paste simulation.
- Snapshots and restores clipboard contents around paste operations.
- Retrieves selected text for `!CommandSelectedText` when feasible.
- Reports whether the focused element can accept inserted text, so `#Pipeline` knows when to paste and when to fall back.

## Notes

macOS-only APIs belong here so future Windows support does not leak into `#Pipeline`.
