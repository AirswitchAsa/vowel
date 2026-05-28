use serde::{Deserialize, Serialize};
use std::{thread, time::Duration};

use enigo::{Direction, Enigo, Key, Keyboard, Settings};

use crate::platform_macos;

const ACCESSIBILITY_ERROR: &str =
    "Grant Accessibility access in System Settings, then try again.";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputRequest {
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputResult {
    pub pasted: bool,
    pub clipboard_restored: bool,
}

struct ClipboardSnapshot {
    text: Option<String>,
}

fn read_clipboard_text() -> Option<String> {
    arboard::Clipboard::new().ok()?.get_text().ok()
}

fn write_clipboard_text(text: &str) -> Result<(), String> {
    let mut clipboard =
        arboard::Clipboard::new().map_err(|e| format!("Clipboard unavailable: {}", e))?;
    clipboard
        .set_text(text.to_string())
        .map_err(|e| format!("Failed to write clipboard text: {}", e))
}

fn snapshot_clipboard() -> ClipboardSnapshot {
    ClipboardSnapshot {
        text: read_clipboard_text(),
    }
}

fn restore_clipboard(snapshot: ClipboardSnapshot) -> bool {
    match snapshot.text {
        Some(text) => write_clipboard_text(&text).is_ok(),
        None => write_clipboard_text("").is_ok(),
    }
}

/// Verify Accessibility trust before simulating any keystroke.
///
/// enigo silently discards synthetic key events when this permission is
/// missing, so the check must happen up front — there is no return value to
/// inspect afterwards.
fn ensure_accessibility() -> Result<(), String> {
    if platform_macos::accessibility_granted() {
        Ok(())
    } else {
        Err(ACCESSIBILITY_ERROR.to_string())
    }
}

/// Simulate Command+`key` via enigo. Callers must run `ensure_accessibility`
/// first; this only reports backend initialization failures, never dropped
/// events.
fn simulate_command_keystroke(key: char) -> Result<(), String> {
    let mut enigo = Enigo::new(&Settings::default())
        .map_err(|e| format!("Could not initialize keyboard simulation: {}", e))?;

    enigo
        .key(Key::Meta, Direction::Press)
        .map_err(|e| format!("Keyboard simulation failed: {}", e))?;

    let press = enigo.key(Key::Unicode(key), Direction::Click);
    let release = enigo.key(Key::Meta, Direction::Release);

    press.map_err(|e| format!("Keyboard simulation failed: {}", e))?;
    release.map_err(|e| format!("Keyboard simulation failed: {}", e))?;
    Ok(())
}

pub fn insert_output(request: &OutputRequest) -> Result<OutputResult, String> {
    if request.text.trim().is_empty() {
        return Err("No output text to paste.".to_string());
    }

    ensure_accessibility()?;

    let snapshot = snapshot_clipboard();
    write_clipboard_text(&request.text)?;
    // Let the pasteboard write settle before synthesizing the paste keystroke.
    thread::sleep(Duration::from_millis(90));

    simulate_command_keystroke('v')?;
    // Apps read the pasteboard lazily on paste; restore only after the target
    // has had time to pull the data, or the previous clipboard would clobber
    // the value before it is read.
    thread::sleep(Duration::from_millis(220));
    let clipboard_restored = restore_clipboard(snapshot);

    Ok(OutputResult {
        pasted: true,
        clipboard_restored,
    })
}

/// Copy text to the clipboard without snapshotting or restoring it.
///
/// Backs the overlay fallback's Copy action: the user explicitly asked for the
/// result on their clipboard, so the previous contents are intentionally
/// replaced rather than restored.
pub fn copy_to_clipboard(text: &str) -> Result<(), String> {
    if text.trim().is_empty() {
        return Err("No output text to copy.".to_string());
    }
    write_clipboard_text(text)
}
