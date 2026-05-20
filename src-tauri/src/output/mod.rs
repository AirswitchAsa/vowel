use serde::{Deserialize, Serialize};
use std::{process::Command, thread, time::Duration};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputRequest {
    pub text: String,
    pub replace_selection: bool,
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

fn simulate_keystroke(key: &str) -> Result<(), String> {
    let status = Command::new("osascript")
        .arg("-e")
        .arg(format!(
            "tell application \"System Events\" to keystroke \"{}\" using command down",
            key
        ))
        .status()
        .map_err(|e| format!("Failed to run paste automation: {}", e))?;

    if status.success() {
        Ok(())
    } else {
        Err("macOS automation rejected the keyboard event. Grant Accessibility access in System Settings.".to_string())
    }
}

pub fn capture_selected_text() -> Result<Option<String>, String> {
    let snapshot = snapshot_clipboard();
    let marker = format!("__vowel_selection_marker_{}__", uuid::Uuid::new_v4());

    write_clipboard_text(&marker)?;
    simulate_keystroke("c")?;
    thread::sleep(Duration::from_millis(120));

    let selected = read_clipboard_text()
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty() && text != &marker);

    let restored = restore_clipboard(snapshot);
    if !restored {
        return Err(
            "Selected text was captured, but the previous clipboard could not be restored."
                .to_string(),
        );
    }

    Ok(selected)
}

pub fn insert_output(request: &OutputRequest) -> Result<OutputResult, String> {
    if request.text.trim().is_empty() {
        return Err("No output text to paste.".to_string());
    }

    let snapshot = snapshot_clipboard();
    write_clipboard_text(&request.text)?;
    thread::sleep(Duration::from_millis(60));

    let pasted = simulate_keystroke("v").is_ok();
    thread::sleep(Duration::from_millis(120));
    let clipboard_restored = restore_clipboard(snapshot);

    if !pasted {
        return Err(
            "Paste failed. Grant Accessibility access in System Settings and try again."
                .to_string(),
        );
    }

    Ok(OutputResult {
        pasted,
        clipboard_restored,
    })
}
