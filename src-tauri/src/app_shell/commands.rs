use serde::Serialize;

use crate::audio::{self, AudioInputDevice};
use crate::hotkey;
use crate::pipeline::{self, PipelineStatus};
use crate::platform_macos;
use crate::settings::{self, AppMode, AppSettings};
use crate::storage::{HistoryEntry, SecretRef, SecretStore};

use super::tray;
use super::{set_pipeline_status, spawn_level_meter, tracing_or_print, AppState, BootstrapState};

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
    let status = *state.status.lock().map_err(|_| "status lock")?;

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

/// Trigger the native macOS microphone permission prompt, then return the
/// refreshed snapshot. Opening a Core Audio input stream is what surfaces the
/// system prompt, so this only helps the first time; once a decision is made the
/// user must change it in System Settings.
#[tauri::command]
pub fn request_microphone_access() -> Result<platform_macos::PermissionSnapshot, String> {
    let _ = audio::probe_input_permission();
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

#[tauri::command]
pub fn register_shortcuts_command(app: tauri::AppHandle) -> Result<Vec<String>, String> {
    hotkey::register_all(&app)
}

#[tauri::command]
pub fn start_test_dictation(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
) -> Result<PipelineStatus, String> {
    let mut recording = state.recording.lock().map_err(|_| "recording lock")?;
    if recording.is_some() {
        return Err("Already recording.".to_string());
    }

    let settings = state.settings.lock().map_err(|_| "settings lock")?.clone();
    let recorder = audio::AudioRecorder::start_with_device(settings.microphone_device_name.as_deref())
        .map_err(|e| {
            if e.contains("permission") || e.contains("denied") {
                "Microphone permission denied. Grant access in System Settings.".to_string()
            } else {
                e
            }
        })?;

    spawn_level_meter(app.clone(), recorder.level_handle());
    *recording = Some(recorder);
    drop(recording);

    // The test surface has no foreground selection; clear any selection left
    // over from an earlier Command run so it cannot leak into this recording.
    if let Ok(mut selection) = state.captured_selection.lock() {
        *selection = None;
    }

    set_pipeline_status(&app, PipelineStatus::Recording);
    Ok(PipelineStatus::Recording)
}

/// Finish the in-app test recording and run it through the pipeline.
///
/// The Play button always tests Dictate; hotkey-driven requests carry their own
/// mode through `submit_active_recording` instead.
#[tauri::command]
pub fn finish_and_process(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
) -> Result<PipelineStatus, String> {
    let recording_handle = {
        let mut rec = state.recording.lock().map_err(|_| "recording lock")?;
        let recorder = rec.take().ok_or("No active recording.")?;
        recorder.stop()
    };

    let mut active = state.active_mode.lock().map_err(|_| "active_mode lock")?;
    *active = None;
    drop(active);

    tracing_or_print(&format!(
        "Test recording complete: {} ({} ms)",
        recording_handle.path.display(),
        recording_handle.duration().as_millis(),
    ));

    set_pipeline_status(&app, PipelineStatus::Transcribing);

    let settings = state.settings.lock().map_err(|_| "settings lock")?.clone();
    pipeline::run_pipeline(app.clone(), recording_handle.path, AppMode::Dictate, settings);

    Ok(PipelineStatus::Transcribing)
}

#[tauri::command]
pub fn cancel_test_dictation(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
) -> Result<PipelineStatus, String> {
    let recorder = {
        let mut rec = state.recording.lock().map_err(|_| "recording lock")?;
        rec.take().ok_or("No active recording to cancel.")?
    };
    let mut active = state.active_mode.lock().map_err(|_| "active_mode lock")?;
    *active = None;
    drop(active);

    let handle = recorder.stop();
    let _ = std::fs::remove_file(&handle.path);
    tracing_or_print(&format!(
        "Recording cancelled, file removed: {}",
        handle.path.display()
    ));

    set_pipeline_status(&app, PipelineStatus::Idle);
    Ok(PipelineStatus::Idle)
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
