# Component: PlatformMacOS

## Description

macOS-specific integration boundary.

## State

`#PlatformMacOS` reports `&PermissionSnapshot` and future active-app or hotkey state.

## Events

- Requests microphone permission for `!HoldToTalkDictation`.
- Requests accessibility permission for `!AutoPasteOutput`.
- Captures global hotkey events.
- Performs clipboard access and paste simulation.

## Notes

macOS-only APIs belong here so future Windows support does not leak into `#Pipeline`.
