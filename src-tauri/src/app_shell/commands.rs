use serde::Serialize;

use crate::audio::{self, AudioInputDevice};
use crate::hotkey;
use crate::pipeline;
use crate::platform_macos;
use crate::settings::{self, AppMode, AppSettings};
use crate::storage::{HistoryEntry, SecretRef, SecretStore};

use super::tray;
use super::{AppState, BootstrapState};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiKeyStatus {
    configured: bool,
    last_four: Option<String>,
}

fn openai_secret_ref() -> SecretRef {
    SecretRef {
        provider_id: "openai".to_string(),
        account: "api-key".to_string(),
    }
}

#[tauri::command]
pub fn get_bootstrap_state(state: tauri::State<'_, AppState>) -> Result<BootstrapState, String> {
    let settings = state.settings.lock().map_err(|_| "settings lock")?.clone();
    let status = state.status.lock().map_err(|_| "status lock")?.clone();

    let api_key_configured = state
        .secret_store
        .get_secret(&openai_secret_ref())
        .ok()
        .flatten()
        .is_some();

    Ok(BootstrapState {
        settings,
        status,
        permissions: platform_macos::PermissionSnapshot::check(),
        api_key_configured,
    })
}

#[tauri::command]
pub fn check_permissions() -> Result<platform_macos::PermissionSnapshot, String> {
    Ok(platform_macos::PermissionSnapshot::check())
}

#[tauri::command]
pub fn open_permission_settings(pane: platform_macos::PermissionPane) -> Result<(), String> {
    platform_macos::open_permission_pane(pane)
}

#[tauri::command]
pub fn list_audio_input_devices() -> Result<Vec<AudioInputDevice>, String> {
    audio::input_devices()
}

#[tauri::command]
pub fn save_settings(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    settings: AppSettings,
) -> Result<AppSettings, String> {
    settings::persist_settings(&state.settings_dir, &settings)?;
    let mut current = state.settings.lock().map_err(|_| "settings lock")?;
    *current = settings.clone();
    drop(current);
    tray::refresh_tray_menu(&app);
    Ok(settings)
}

/// Report which mode hotkeys parse into a usable combo.
///
/// Hotkeys are detected by the always-on keyboard event tap, which reads the
/// settings live — there is no OS-level registration step. This command just
/// lets the frontend flag a label it could not bind.
#[tauri::command]
pub fn register_shortcuts_command(app: tauri::AppHandle) -> Result<Vec<String>, String> {
    hotkey::register_all(&app)
}

/// Start an in-app test recording.
///
/// A test recording drives the exact same pipeline path as a hotkey-triggered
/// Dictate request — `start_dictation_for_mode` — so there is no behavioural
/// difference between testing from the window and pressing the trigger key.
#[tauri::command]
pub fn start_test_dictation(app: tauri::AppHandle) -> Result<(), String> {
    pipeline::start_dictation_for_mode(&app, AppMode::Dictate);
    Ok(())
}

/// Finish the in-app test recording and run it through the pipeline. Mirrors a
/// Dictate hotkey key-up.
#[tauri::command]
pub fn finish_and_process(app: tauri::AppHandle) -> Result<(), String> {
    pipeline::submit_active_recording(&app, AppMode::Dictate);
    Ok(())
}

/// Cancel and discard the in-app test recording.
#[tauri::command]
pub fn cancel_test_dictation(app: tauri::AppHandle) -> Result<(), String> {
    pipeline::cancel_active_recording(&app, AppMode::Dictate);
    Ok(())
}

/// Check a provider API key against the provider before it is stored, so an
/// invalid key is rejected at entry rather than failing a later dictation.
#[tauri::command]
pub fn validate_api_key(provider_id: String, value: String) -> Result<(), String> {
    match provider_id.as_str() {
        "openai" => crate::engines::openai::validate_api_key(&value),
        other => Err(format!("Unknown provider: {}", other)),
    }
}

#[tauri::command]
pub fn set_api_key(
    state: tauri::State<'_, AppState>,
    provider_id: String,
    value: String,
) -> Result<(), String> {
    state
        .secret_store
        .set_secret(
            &SecretRef {
                provider_id,
                account: "api-key".to_string(),
            },
            &value,
        )
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_api_key_status(
    state: tauri::State<'_, AppState>,
    provider_id: String,
) -> Result<ApiKeyStatus, String> {
    let value = state
        .secret_store
        .get_secret(&SecretRef {
            provider_id,
            account: "api-key".to_string(),
        })
        .map_err(|e| e.to_string())?;

    Ok(ApiKeyStatus {
        configured: value.is_some(),
        last_four: value.map(|v| {
            let chars: Vec<char> = v.chars().rev().take(4).collect();
            chars.into_iter().rev().collect()
        }),
    })
}

#[tauri::command]
pub fn delete_api_key(state: tauri::State<'_, AppState>, provider_id: String) -> Result<(), String> {
    state
        .secret_store
        .delete_secret(&SecretRef {
            provider_id,
            account: "api-key".to_string(),
        })
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_history(state: tauri::State<'_, AppState>) -> Result<Vec<HistoryEntry>, String> {
    state.history_store.get_entries(50)
}

#[tauri::command]
pub fn clear_history(state: tauri::State<'_, AppState>) -> Result<(), String> {
    state.history_store.clear_entries()
}
