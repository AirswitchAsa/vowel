pub mod commands;
pub mod tray;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{Emitter, Manager};

use crate::audio::AudioRecorder;
use crate::hotkey::machine::HotkeyMachine;
use crate::pipeline::PipelineStatus;
use crate::platform_macos::PermissionSnapshot;
use crate::settings::{self, AppMode, AppSettings};
use crate::storage::{HistoryStore, MacOsKeychainStore};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BootstrapState {
    pub settings: AppSettings,
    pub status: PipelineStatus,
    pub permissions: PermissionSnapshot,
    pub api_key_configured: bool,
}

/// Process-wide shared state managed by Tauri.
pub struct AppState {
    pub settings: Mutex<AppSettings>,
    pub status: Mutex<PipelineStatus>,
    pub recording: Mutex<Option<AudioRecorder>>,
    pub active_mode: Mutex<Option<AppMode>>,
    /// Selected text captured at Command-recording start, consumed once by the
    /// pipeline. Empty for Dictate and Translate.
    pub captured_selection: Mutex<Option<String>>,
    /// Final text shown in the overlay fallback card when it could not be
    /// pasted. `Some` while the card is open; read by the card's Copy action.
    pub pending_result: Mutex<Option<String>>,
    pub settings_dir: PathBuf,
    pub history_store: HistoryStore,
    pub secret_store: MacOsKeychainStore,
    /// Per-hotkey hybrid hold/toggle state machines.
    pub hotkey_machines: Mutex<HashMap<AppMode, HotkeyMachine>>,
    /// Incremented on every recording start; lets the max-duration watchdog
    /// tell its own recording apart from a later one.
    pub recording_generation: AtomicU64,
    /// Whether the modifier-only hotkey event tap thread is currently live.
    /// Guards `hotkey::modifier_capture::ensure_running` so the tap can be
    /// re-armed after Input Monitoring is granted without spawning duplicates.
    pub modifier_tap_running: AtomicBool,
}

impl AppState {
    pub fn load(app_data_dir: PathBuf) -> Result<Self, String> {
        let settings = settings::load_settings(&app_data_dir)?;
        let history_store = HistoryStore::new(&app_data_dir)?;
        Ok(Self {
            settings: Mutex::new(settings),
            status: Mutex::new(PipelineStatus::Idle),
            recording: Mutex::new(None),
            active_mode: Mutex::new(None),
            captured_selection: Mutex::new(None),
            pending_result: Mutex::new(None),
            settings_dir: app_data_dir,
            history_store,
            secret_store: MacOsKeychainStore,
            hotkey_machines: Mutex::new(HashMap::new()),
            recording_generation: AtomicU64::new(0),
            modifier_tap_running: AtomicBool::new(false),
        })
    }
}

/// Update shared status, notify the frontend, refresh the tray tooltip, and
/// show or hide the recording overlay.
pub fn set_pipeline_status(app: &tauri::AppHandle, status: PipelineStatus) {
    if let Some(state) = app.try_state::<AppState>() {
        if let Ok(mut s) = state.status.lock() {
            *s = status;
        }
    }
    let _ = app.emit("pipeline-status", status);
    tray::update_tray_status(app, status);
    update_overlay_visibility(app, status);
}

/// Overlay window size, in logical pixels, while showing the status pill.
const OVERLAY_PILL_SIZE: (u32, u32) = (200, 56);
/// Overlay window size, in logical pixels, while presenting an unpasted result.
const OVERLAY_CARD_SIZE: (u32, u32) = (380, 220);

/// The recording overlay is visible for every non-idle state so a hotkey-driven
/// request always has on-screen feedback, even with the settings window closed.
/// It also stays visible while the fallback result card is open.
fn update_overlay_visibility(app: &tauri::AppHandle, status: PipelineStatus) {
    let Some(overlay) = app.get_webview_window("overlay") else {
        return;
    };

    if status == PipelineStatus::Idle {
        // Keep the fallback card on screen after the request ends; the user
        // dismisses it explicitly. Otherwise hide the pill.
        if !overlay_result_open(app) {
            let _ = overlay.hide();
        }
    } else {
        // A new request supersedes any lingering result card.
        if overlay_result_open(app) {
            clear_overlay_result(app);
        }
        let _ = overlay.show();
    }
}

/// Whether the overlay is currently presenting an unpasted result.
fn overlay_result_open(app: &tauri::AppHandle) -> bool {
    app.try_state::<AppState>()
        .and_then(|state| state.pending_result.lock().ok().map(|p| p.is_some()))
        .unwrap_or(false)
}

/// Size the overlay window and park it along the bottom-centre of the primary
/// display. `width` and `height` are logical pixels.
fn position_overlay(app: &tauri::AppHandle, width: u32, height: u32) {
    let Some(overlay) = app.get_webview_window("overlay") else {
        return;
    };
    let _ = overlay.set_size(tauri::LogicalSize::new(width as f64, height as f64));
    if let Ok(Some(monitor)) = overlay.primary_monitor() {
        let scale = monitor.scale_factor();
        let m_pos = monitor.position();
        let m_size = monitor.size();
        let ov_w = (width as f64 * scale) as i32;
        let ov_h = (height as f64 * scale) as i32;
        let margin = (64.0 * scale) as i32;
        let x = m_pos.x + (m_size.width as i32 - ov_w) / 2;
        let y = m_pos.y + m_size.height as i32 - ov_h - margin;
        let _ = overlay.set_position(tauri::PhysicalPosition::new(x, y));
    }
}

/// Reset the overlay to its compact status-pill size and position.
pub fn reset_overlay_pill(app: &tauri::AppHandle) {
    position_overlay(app, OVERLAY_PILL_SIZE.0, OVERLAY_PILL_SIZE.1);
}

/// Present a final result that could not be pasted in the overlay fallback card.
///
/// The text is stored for the card's Copy action, the window is enlarged and
/// shown without taking focus from the user's app, and the card is rendered
/// from the `overlay-result` event.
pub fn present_overlay_result(app: &tauri::AppHandle, text: &str) {
    if let Some(state) = app.try_state::<AppState>() {
        if let Ok(mut pending) = state.pending_result.lock() {
            *pending = Some(text.to_string());
        }
    }
    position_overlay(app, OVERLAY_CARD_SIZE.0, OVERLAY_CARD_SIZE.1);
    if let Some(overlay) = app.get_webview_window("overlay") {
        let _ = overlay.show();
    }
    let _ = app.emit_to("overlay", "overlay-result", text);
}

/// Drop the stored fallback result and shrink the overlay back to the pill.
fn clear_overlay_result(app: &tauri::AppHandle) {
    if let Some(state) = app.try_state::<AppState>() {
        if let Ok(mut pending) = state.pending_result.lock() {
            *pending = None;
        }
    }
    reset_overlay_pill(app);
}

/// Copy the result shown in the overlay fallback card to the clipboard, in
/// response to the card's Copy action.
pub fn copy_overlay_result(app: &tauri::AppHandle) {
    let text = app
        .try_state::<AppState>()
        .and_then(|state| state.pending_result.lock().ok().and_then(|p| p.clone()));
    if let Some(text) = text {
        if let Err(e) = crate::output::copy_to_clipboard(&text) {
            tracing_or_print(&format!("Overlay copy failed: {}", e));
        }
    }
}

/// Dismiss the overlay fallback card in response to its Dismiss action.
pub fn dismiss_overlay_result(app: &tauri::AppHandle) {
    clear_overlay_result(app);
    // Only hide if nothing else now needs the overlay — a request may have
    // started between the card opening and this dismissal.
    let idle = app
        .try_state::<AppState>()
        .and_then(|state| state.status.lock().ok().map(|s| *s == PipelineStatus::Idle))
        .unwrap_or(true);
    if idle {
        if let Some(overlay) = app.get_webview_window("overlay") {
            let _ = overlay.hide();
        }
    }
}

/// Interval between overlay level-meter updates. ~15 Hz keeps the meter lively
/// without flooding the event channel.
const LEVEL_METER_INTERVAL: Duration = Duration::from_millis(66);

/// Stream the live microphone input level to the overlay meter until recording
/// ends.
///
/// The thread exits once the `AudioRecorder` that owns `level` is dropped — at
/// that point only this thread still references it.
pub fn spawn_level_meter(app: tauri::AppHandle, level: Arc<AtomicU32>) {
    std::thread::spawn(move || loop {
        std::thread::sleep(LEVEL_METER_INTERVAL);
        // The recorder and its capture callback both hold `level`; once it is
        // dropped only this thread remains, so the recording is over.
        if Arc::strong_count(&level) <= 1 {
            break;
        }
        let value = level.load(Ordering::Relaxed);
        let _ = app.emit_to("overlay", "recording-level", value);
    });
}

/// How long the error status lingers before it falls back to Idle so the tray
/// tooltip and status pill do not sit on "Error" indefinitely.
const ERROR_LINGER: Duration = Duration::from_secs(8);

/// Emit an actionable error to the frontend and move the pipeline to error state.
///
/// The error state self-clears back to Idle after `ERROR_LINGER` unless another
/// pipeline stage has since changed the status.
pub fn emit_pipeline_error(app: &tauri::AppHandle, msg: impl Into<String>) {
    let msg = msg.into();
    let _ = app.emit("pipeline-error", &msg);
    set_pipeline_status(app, PipelineStatus::Error);

    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(ERROR_LINGER);
        if let Some(state) = app.try_state::<AppState>() {
            let still_error = state
                .status
                .lock()
                .map(|s| *s == PipelineStatus::Error)
                .unwrap_or(false);
            if still_error {
                set_pipeline_status(&app, PipelineStatus::Idle);
            }
        }
    });
}

/// Destination for the local diagnostic log, set once at startup. `None` until
/// `init_logging` runs, in which case logging is stderr-only (debug builds).
static LOG_PATH: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// Roughly cap the log at this size before rotating, so diagnostics never grow
/// without bound.
const LOG_MAX_BYTES: u64 = 1_000_000;

/// Point local logging at `path` (created on first write). Local-only; Vowel
/// keeps no telemetry, but a release build needs *some* on-disk trail to debug
/// permission, paste, or provider failures in the field.
pub fn init_logging(path: PathBuf) {
    let _ = LOG_PATH.set(path);
}

/// Diagnostic logging: always to the local log file when configured, and to
/// stderr in debug builds.
pub fn tracing_or_print(msg: &str) {
    #[cfg(debug_assertions)]
    {
        eprintln!("{}", msg);
    }

    if let Some(path) = LOG_PATH.get() {
        write_log_line(path, msg);
    }
}

fn write_log_line(path: &std::path::Path, msg: &str) {
    use std::io::Write;

    // Single-writer rotation: once the file passes the cap, move it aside to
    // `*.1` (replacing any previous rotation) and start a fresh log.
    if std::fs::metadata(path).map(|m| m.len()).unwrap_or(0) > LOG_MAX_BYTES {
        let _ = std::fs::rename(path, path.with_extension("log.1"));
    }

    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(file, "{} {}", chrono::Utc::now().to_rfc3339(), msg);
    }
}
