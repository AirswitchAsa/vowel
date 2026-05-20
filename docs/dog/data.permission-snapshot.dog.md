# Data: PermissionSnapshot

## Description

Current macOS permission state collected by `#PlatformMacOS`.

## Fields

- `microphone`: required for audio capture.
- `accessibility`: required for paste simulation.
- `input_monitoring`: required for the macOS event tap that captures modifier-only hotkeys such as `fn`.

## Notes

`&PermissionSnapshot` should use plain states such as `not_requested`, `granted`, `denied`, or `unknown`.
