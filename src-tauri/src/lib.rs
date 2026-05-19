pub mod app_shell;
pub mod audio;
pub mod output;
pub mod pipeline;
pub mod platform_macos;
pub mod prompts;
pub mod providers;
pub mod settings;
pub mod storage;

use std::sync::Mutex;

use app_shell::BootstrapState;
use pipeline::PipelineStatus;
use settings::AppSettings;

pub struct AppState {
    settings: Mutex<AppSettings>,
    status: Mutex<PipelineStatus>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            settings: Mutex::new(AppSettings::default()),
            status: Mutex::new(PipelineStatus::Idle),
        }
    }
}

#[tauri::command]
fn get_bootstrap_state(state: tauri::State<'_, AppState>) -> Result<BootstrapState, String> {
    let settings = state
        .settings
        .lock()
        .map_err(|_| "Could not read settings state.".to_string())?
        .clone();
    let status = state
        .status
        .lock()
        .map_err(|_| "Could not read pipeline state.".to_string())?
        .clone();

    Ok(BootstrapState {
        settings,
        status,
        permissions: platform_macos::PermissionSnapshot::not_requested(),
        api_key_configured: false,
    })
}

#[tauri::command]
fn save_settings(
    state: tauri::State<'_, AppState>,
    settings: AppSettings,
) -> Result<AppSettings, String> {
    let mut current = state
        .settings
        .lock()
        .map_err(|_| "Could not write settings state.".to_string())?;
    *current = settings.clone();
    Ok(settings)
}

#[tauri::command]
fn start_test_dictation(state: tauri::State<'_, AppState>) -> Result<PipelineStatus, String> {
    let mut status = state
        .status
        .lock()
        .map_err(|_| "Could not write pipeline state.".to_string())?;
    *status = PipelineStatus::Recording;
    Ok(status.clone())
}

#[tauri::command]
fn stop_test_dictation(state: tauri::State<'_, AppState>) -> Result<PipelineStatus, String> {
    let mut status = state
        .status
        .lock()
        .map_err(|_| "Could not write pipeline state.".to_string())?;
    *status = PipelineStatus::Idle;
    Ok(status.clone())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState::default())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            get_bootstrap_state,
            save_settings,
            start_test_dictation,
            stop_test_dictation,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
