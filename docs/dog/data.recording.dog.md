# Data: Recording

## Description

Temporary audio capture metadata produced by `#AudioRecorder`.

## Fields

- `path`: temporary local audio file path.
- `duration_ms`: recording duration in milliseconds.
- `mime_type`: audio MIME type or format label.

## Notes

`&Recording` is ephemeral. v0.1 must not store raw audio in history.
