pub mod commands;
pub mod tray;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicU64;
use std::sync::Mutex;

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
    pub settings_dir: PathBuf,
    pub history_store: HistoryStore,
    pub secret_store: MacOsKeychainStore,
    /// Per-hotkey hybrid hold/toggle state machines.
    pub hotkey_machines: Mutex<HashMap<AppMode, HotkeyMachine>>,
    /// Incremented on every recording start; lets the max-duration watchdog
    /// tell its own recording apart from a later one.
    pub recording_generation: AtomicU64,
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
            settings_dir: app_data_dir,
            history_store,
            secret_store: MacOsKeychainStore,
            hotkey_machines: Mutex::new(HashMap::new()),
            recording_generation: AtomicU64::new(0),
        })
    }
}

/// Update shared status, notify the frontend, and refresh the tray tooltip.
pub fn set_pipeline_status(app: &tauri::AppHandle, status: PipelineStatus) {
    if let Some(state) = app.try_state::<AppState>() {
        if let Ok(mut s) = state.status.lock() {
            *s = status;
        }
    }
    let _ = app.emit("pipeline-status", status);
    tray::update_tray_status(app, status);
}

/// Emit an actionable error to the frontend and move the pipeline to error state.
pub fn emit_pipeline_error(app: &tauri::AppHandle, msg: impl Into<String>) {
    let msg = msg.into();
    let _ = app.emit("pipeline-error", &msg);
    set_pipeline_status(app, PipelineStatus::Error);
}

/// Debug-only diagnostic logging.
pub fn tracing_or_print(msg: &str) {
    #[cfg(debug_assertions)]
    {
        eprintln!("{}", msg);
    }
    let _ = msg;
}
