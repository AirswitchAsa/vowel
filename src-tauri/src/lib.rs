pub mod app_shell;
pub mod audio;
pub mod output;
pub mod pipeline;
pub mod platform_macos;
pub mod prompts;
pub mod providers;
pub mod settings;
pub mod storage;

use std::path::PathBuf;
use std::sync::Mutex;

use app_shell::BootstrapState;
use audio::{AudioInputDevice, AudioRecorder};
use output::OutputRequest;
use pipeline::{PipelineResult, PipelineStatus};
use providers::{Transcriber, TranscriptionInput, TransformInput, Transformer};
use settings::{AppMode, AppSettings, HistorySetting};
use storage::{HistoryEntry, HistoryStore, MacOsKeychainStore, SecretRef, SecretStore};
use tauri::image::Image;
use tauri::menu::{CheckMenuItemBuilder, MenuBuilder, MenuItemBuilder, SubmenuBuilder};
use tauri::tray::TrayIconBuilder;
use tauri::{Emitter, Manager};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

pub struct AppState {
    settings: Mutex<AppSettings>,
    status: Mutex<PipelineStatus>,
    recording: Mutex<Option<AudioRecorder>>,
    active_mode: Mutex<Option<AppMode>>,
    settings_dir: PathBuf,
    history_store: HistoryStore,
    secret_store: MacOsKeychainStore,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct ApiKeyStatus {
    configured: bool,
    last_four: Option<String>,
}

impl AppState {
    fn load(app_data_dir: PathBuf) -> Result<Self, String> {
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
        })
    }
}

fn tray_tooltip(status: PipelineStatus) -> &'static str {
    match status {
        PipelineStatus::Idle => "Vowel — Ready",
        PipelineStatus::Recording => "Vowel — Recording…",
        PipelineStatus::Transcribing => "Vowel — Transcribing…",
        PipelineStatus::Transforming => "Vowel — Transforming…",
        PipelineStatus::Pasting => "Vowel — Pasting…",
        PipelineStatus::Error => "Vowel — Error",
    }
}

fn set_pipeline_status(app: &tauri::AppHandle, status: PipelineStatus) {
    if let Some(state) = app.try_state::<AppState>() {
        if let Ok(mut s) = state.status.lock() {
            *s = status;
        }
    }
    let _ = app.emit("pipeline-status", status);
    update_tray_status(app, status);
}

fn emit_pipeline_error(app: &tauri::AppHandle, msg: impl Into<String>) {
    let msg = msg.into();
    let _ = app.emit("pipeline-error", &msg);
    set_pipeline_status(app, PipelineStatus::Error);
}

fn update_tray_status(app: &tauri::AppHandle, status: PipelineStatus) {
    if let Some(tray) = app.tray_by_id("vowel-tray") {
        let _ = tray.set_tooltip(Some(tray_tooltip(status)));
    }
}

fn build_tray_menu(
    app: &tauri::AppHandle,
    settings: &AppSettings,
) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
    let open = MenuItemBuilder::with_id("open", "Settings...").build(app)?;
    let quit = MenuItemBuilder::with_id("quit", "Quit Vowel").build(app)?;
    let version = MenuItemBuilder::with_id("version", "Version 0.1.0")
        .enabled(false)
        .build(app)?;

    let mut microphone_menu = SubmenuBuilder::with_id(app, "microphone", "Select microphone");
    let auto_label = audio::default_input_device_name()
        .map(|name| format!("Auto-detect ({})", name))
        .unwrap_or_else(|| "Auto-detect".to_string());
    let auto = CheckMenuItemBuilder::with_id("microphone:auto", auto_label)
        .checked(settings.microphone_device_name.is_none())
        .build(app)?;
    microphone_menu = microphone_menu.item(&auto);

    match audio::input_devices() {
        Ok(devices) if !devices.is_empty() => {
            for (index, device) in devices.iter().enumerate() {
                let id = format!("microphone:device:{}", index);
                let item = CheckMenuItemBuilder::with_id(id, &device.name)
                    .checked(settings.microphone_device_name.as_deref() == Some(&device.name))
                    .build(app)?;
                microphone_menu = microphone_menu.item(&item);
            }
        }
        _ => {
            let item = MenuItemBuilder::with_id("microphone:none", "No microphones found")
                .enabled(false)
                .build(app)?;
            microphone_menu = microphone_menu.item(&item);
        }
    }

    let microphone_menu = microphone_menu.build()?;

    MenuBuilder::new(app)
        .item(&open)
        .separator()
        .item(&microphone_menu)
        .separator()
        .item(&version)
        .separator()
        .item(&quit)
        .build()
}

fn refresh_tray_menu(app: &tauri::AppHandle) {
    let state = app.state::<AppState>();
    let settings = match state.settings.lock() {
        Ok(settings) => settings.clone(),
        Err(_) => return,
    };

    if let (Some(tray), Ok(menu)) = (
        app.tray_by_id("vowel-tray"),
        build_tray_menu(app, &settings),
    ) {
        let _ = tray.set_menu(Some(menu));
    }
}

fn set_microphone_device(
    app: &tauri::AppHandle,
    device_name: Option<String>,
) -> Result<(), String> {
    let state = app.state::<AppState>();
    let mut settings = state.settings.lock().map_err(|_| "settings lock")?.clone();
    settings.microphone_device_name = device_name;
    settings::persist_settings(&state.settings_dir, &settings)?;
    let mut current = state.settings.lock().map_err(|_| "settings lock")?;
    *current = settings;
    drop(current);
    refresh_tray_menu(app);
    if let Ok(settings) = app.state::<AppState>().settings.lock() {
        let _ = app.emit("settings-updated", settings.clone());
    }
    Ok(())
}

fn tracing_or_print(msg: &str) {
    #[cfg(debug_assertions)]
    {
        eprintln!("{}", msg);
    }
    let _ = msg;
}

fn parse_shortcut_label(label: &str) -> Option<Shortcut> {
    let parts: Vec<&str> = label.split('+').map(|s| s.trim()).collect();
    if parts.is_empty() {
        return None;
    }

    let mut modifiers = Modifiers::empty();
    let mut key_part: Option<&str> = None;

    for part in &parts {
        match part.to_lowercase().as_str() {
            "command" | "cmd" | "meta" => modifiers |= Modifiers::META,
            "option" | "alt" => modifiers |= Modifiers::ALT,
            "control" | "ctrl" => modifiers |= Modifiers::CONTROL,
            "shift" => modifiers |= Modifiers::SHIFT,
            "fn" | "function" => modifiers |= Modifiers::FN,
            _ => {
                if key_part.is_some() {
                    return None;
                }
                key_part = Some(part);
            }
        }
    }

    let code = match key_part {
        Some(key) => match_key(key)?,
        None => {
            if modifiers.is_empty() {
                return None;
            }
            Code::Space
        }
    };

    Some(Shortcut::new(Some(modifiers), code))
}

fn match_key(key: &str) -> Option<Code> {
    match key.to_lowercase().as_str() {
        "space" => Some(Code::Space),
        "escape" | "esc" => Some(Code::Escape),
        "enter" | "return" => Some(Code::Enter),
        "tab" => Some(Code::Tab),
        "backspace" | "delete" => Some(Code::Backspace),
        "up" => Some(Code::ArrowUp),
        "down" => Some(Code::ArrowDown),
        "left" => Some(Code::ArrowLeft),
        "right" => Some(Code::ArrowRight),
        "home" => Some(Code::Home),
        "end" => Some(Code::End),
        "pageup" => Some(Code::PageUp),
        "pagedown" => Some(Code::PageDown),
        "capslock" => Some(Code::CapsLock),
        "f1" => Some(Code::F1),
        "f2" => Some(Code::F2),
        "f3" => Some(Code::F3),
        "f4" => Some(Code::F4),
        "f5" => Some(Code::F5),
        "f6" => Some(Code::F6),
        "f7" => Some(Code::F7),
        "f8" => Some(Code::F8),
        "f9" => Some(Code::F9),
        "f10" => Some(Code::F10),
        "f11" => Some(Code::F11),
        "f12" => Some(Code::F12),
        "f13" => Some(Code::F13),
        "f14" => Some(Code::F14),
        "f15" => Some(Code::F15),
        "f16" => Some(Code::F16),
        "f17" => Some(Code::F17),
        "f18" => Some(Code::F18),
        "f19" => Some(Code::F19),
        "f20" => Some(Code::F20),
        "equals" | "=" => Some(Code::Equal),
        "minus" | "-" => Some(Code::Minus),
        "period" | "." => Some(Code::Period),
        "comma" | "," => Some(Code::Comma),
        "slash" | "/" => Some(Code::Slash),
        "backslash" | "\\" => Some(Code::Backslash),
        "semicolon" | ";" => Some(Code::Semicolon),
        "quote" | "'" => Some(Code::Quote),
        "bracketleft" | "[" => Some(Code::BracketLeft),
        "bracketright" | "]" => Some(Code::BracketRight),
        s if s.len() == 1 => {
            let ch = s.chars().next().unwrap();
            if ch.is_ascii_alphabetic() {
                let idx = (ch.to_ascii_uppercase() as u8).wrapping_sub(b'A');
                Some(match idx {
                    0 => Code::KeyA,
                    1 => Code::KeyB,
                    2 => Code::KeyC,
                    3 => Code::KeyD,
                    4 => Code::KeyE,
                    5 => Code::KeyF,
                    6 => Code::KeyG,
                    7 => Code::KeyH,
                    8 => Code::KeyI,
                    9 => Code::KeyJ,
                    10 => Code::KeyK,
                    11 => Code::KeyL,
                    12 => Code::KeyM,
                    13 => Code::KeyN,
                    14 => Code::KeyO,
                    15 => Code::KeyP,
                    16 => Code::KeyQ,
                    17 => Code::KeyR,
                    18 => Code::KeyS,
                    19 => Code::KeyT,
                    20 => Code::KeyU,
                    21 => Code::KeyV,
                    22 => Code::KeyW,
                    23 => Code::KeyX,
                    24 => Code::KeyY,
                    25 => Code::KeyZ,
                    _ => return None,
                })
            } else if ch.is_ascii_digit() {
                Some(match ch {
                    '0' => Code::Digit0,
                    '1' => Code::Digit1,
                    '2' => Code::Digit2,
                    '3' => Code::Digit3,
                    '4' => Code::Digit4,
                    '5' => Code::Digit5,
                    '6' => Code::Digit6,
                    '7' => Code::Digit7,
                    '8' => Code::Digit8,
                    '9' => Code::Digit9,
                    _ => return None,
                })
            } else {
                None
            }
        }
        _ => None,
    }
}

fn register_hotkey(app: &tauri::AppHandle, label: &str, mode: AppMode) -> bool {
    let shortcut = match parse_shortcut_label(label) {
        Some(s) => s,
        None => {
            tracing_or_print(&format!(
                "Could not parse {:?} shortcut label: {}",
                mode, label
            ));
            return false;
        }
    };

    let sh = app.global_shortcut();
    match sh.on_shortcut(shortcut, move |app, _sc, event| match event.state() {
        ShortcutState::Pressed => start_dictation_for_mode(app, mode),
        ShortcutState::Released => submit_active_recording(app),
    }) {
        Ok(_) => {
            tracing_or_print(&format!("Registered {:?} shortcut: {}", mode, label));
            true
        }
        Err(e) => {
            tracing_or_print(&format!(
                "Failed to register {:?} shortcut '{}': {}",
                mode, label, e
            ));
            false
        }
    }
}

fn start_dictation_for_mode(app: &tauri::AppHandle, mode: AppMode) {
    let state = app.state::<AppState>();

    {
        let mut active = state.active_mode.lock().unwrap();
        if active.is_some() {
            return;
        }
        *active = Some(mode);
    }

    let mut recording = match state.recording.lock() {
        Ok(r) => r,
        Err(_) => {
            let mut active = state.active_mode.lock().unwrap();
            *active = None;
            return;
        }
    };

    if recording.is_some() {
        drop(recording);
        let mut active = state.active_mode.lock().unwrap();
        *active = None;
        return;
    }

    let settings = state
        .settings
        .lock()
        .ok()
        .map(|s| s.clone())
        .unwrap_or_default();
    match AudioRecorder::start_with_device(settings.microphone_device_name.as_deref()) {
        Ok(recorder) => {
            *recording = Some(recorder);
            drop(recording);

            set_pipeline_status(app, PipelineStatus::Recording);
        }
        Err(e) => {
            drop(recording);
            let mut active = state.active_mode.lock().unwrap();
            *active = None;

            let msg = if e.contains("permission") || e.contains("denied") {
                "Microphone permission denied. Grant access in System Settings.".to_string()
            } else {
                e
            };
            emit_pipeline_error(app, msg);
        }
    }
}

fn run_pipeline(
    app: tauri::AppHandle,
    recording_path: PathBuf,
    mode: AppMode,
    settings: AppSettings,
    api_key: Option<String>,
) {
    std::thread::spawn(move || {
        set_pipeline_status(&app, PipelineStatus::Transcribing);

        let api_key = match api_key {
            Some(key) => key,
            None => {
                emit_pipeline_error(
                    &app,
                    "No API key configured. Add your OpenAI API key in Model settings.",
                );
                let _ = std::fs::remove_file(&recording_path);
                return;
            }
        };

        let transcriber = providers::openai::OpenAITranscriber;
        let input = TranscriptionInput {
            audio_path: recording_path.to_string_lossy().to_string(),
            language_hint: None,
        };
        let raw_transcript = match transcriber.transcribe(&api_key, &input) {
            Ok(result) => result.text,
            Err(e) => {
                emit_pipeline_error(&app, format!("Transcription failed: {}", e));
                let _ = std::fs::remove_file(&recording_path);
                return;
            }
        };

        if raw_transcript.trim().is_empty() {
            emit_pipeline_error(&app, "The transcription was empty. Try recording again.");
            let _ = std::fs::remove_file(&recording_path);
            return;
        }

        let raw_transcript = raw_transcript.trim().to_string();

        let selected_text_context = if mode == AppMode::Command {
            match output::capture_selected_text() {
                Ok(selected) => selected,
                Err(e) => {
                    emit_pipeline_error(&app, e);
                    let _ = std::fs::remove_file(&recording_path);
                    return;
                }
            }
        } else {
            None
        };

        set_pipeline_status(&app, PipelineStatus::Transforming);

        let transformer = providers::openai::OpenAITransformer;
        let input = TransformInput {
            transcript: raw_transcript,
            mode,
            target_language: (mode == AppMode::Translate).then(|| settings.target_language.clone()),
            selected_text_context: selected_text_context.clone(),
            instruction: None,
        };
        let final_text = match transformer.transform(&api_key, &input) {
            Ok(result) => result.text,
            Err(e) => {
                emit_pipeline_error(&app, format!("Transformation failed: {}", e));
                let _ = std::fs::remove_file(&recording_path);
                return;
            }
        };

        let final_text = final_text.trim().to_string();
        if final_text.is_empty() {
            emit_pipeline_error(&app, "The model returned an empty response. Try again.");
            let _ = std::fs::remove_file(&recording_path);
            return;
        }

        let history_entry_id = if settings.history == HistorySetting::Enabled {
            let state = app.state::<AppState>();
            let entry = HistoryEntry {
                id: uuid::Uuid::new_v4().to_string(),
                created_at: chrono::Utc::now().to_rfc3339(),
                mode,
                final_text: final_text.clone(),
                target_language: (mode == AppMode::Translate)
                    .then(|| settings.target_language.clone()),
                status: "completed".to_string(),
            };
            if let Err(e) = state.history_store.add_entry(&entry) {
                tracing_or_print(&format!("Failed to save history entry: {}", e));
            }
            Some(entry.id)
        } else {
            None
        };

        set_pipeline_status(&app, PipelineStatus::Pasting);

        let output_result = match output::insert_output(&OutputRequest {
            text: final_text.clone(),
            replace_selection: mode == AppMode::Command && selected_text_context.is_some(),
        }) {
            Ok(result) => result,
            Err(e) => {
                emit_pipeline_error(&app, e);
                let _ = std::fs::remove_file(&recording_path);
                return;
            }
        };

        let result = PipelineResult {
            final_text,
            pasted: output_result.pasted,
            clipboard_restored: output_result.clipboard_restored,
            history_entry_id,
        };

        let _ = app.emit("pipeline-result", &result);
        set_pipeline_status(&app, PipelineStatus::Idle);
        let _ = std::fs::remove_file(&recording_path);
    });
}

fn submit_active_recording(app: &tauri::AppHandle) {
    let state = app.state::<AppState>();

    let mode = {
        let mut active = state.active_mode.lock().unwrap();
        active.take()
    };

    let mode = match mode {
        Some(m) => m,
        None => return,
    };

    let recording_handle = {
        let mut rec = match state.recording.lock() {
            Ok(r) => r,
            Err(_) => return,
        };
        match rec.take() {
            Some(recorder) => recorder.stop(),
            None => return,
        }
    };

    tracing_or_print(&format!(
        "Hotkey recording complete: {} ({} ms), mode: {:?}",
        recording_handle.path.display(),
        recording_handle.duration().as_millis(),
        mode
    ));

    set_pipeline_status(app, PipelineStatus::Transcribing);

    let settings = state.settings.lock().unwrap().clone();
    let api_key = state
        .secret_store
        .get_secret(&SecretRef {
            provider_id: "openai".to_string(),
            account: "api-key".to_string(),
        })
        .ok()
        .flatten();

    run_pipeline(
        app.clone(),
        recording_handle.path.clone(),
        mode,
        settings,
        api_key,
    );
}

#[tauri::command]
fn get_bootstrap_state(state: tauri::State<'_, AppState>) -> Result<BootstrapState, String> {
    let settings = state.settings.lock().map_err(|_| "settings lock")?.clone();
    let status = state.status.lock().map_err(|_| "status lock")?.clone();

    let api_key_configured = state
        .secret_store
        .get_secret(&SecretRef {
            provider_id: "openai".to_string(),
            account: "api-key".to_string(),
        })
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
fn check_permissions() -> Result<platform_macos::PermissionSnapshot, String> {
    Ok(platform_macos::PermissionSnapshot::check())
}

#[tauri::command]
fn open_permission_settings(pane: platform_macos::PermissionPane) -> Result<(), String> {
    platform_macos::open_permission_pane(pane)
}

#[tauri::command]
fn list_audio_input_devices() -> Result<Vec<AudioInputDevice>, String> {
    audio::input_devices()
}

#[tauri::command]
fn save_settings(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    settings: AppSettings,
) -> Result<AppSettings, String> {
    settings::persist_settings(&state.settings_dir, &settings)?;
    let mut current = state.settings.lock().map_err(|_| "settings lock")?;
    *current = settings.clone();
    drop(current);
    refresh_tray_menu(&app);
    Ok(settings)
}

#[tauri::command]
fn register_shortcuts_command(app: tauri::AppHandle) -> Result<Vec<String>, String> {
    let settings = app.state::<AppState>();
    let settings = settings
        .settings
        .lock()
        .map_err(|_| "settings lock")?
        .clone();

    let mut registered = Vec::new();
    let shortcuts = [
        (&settings.hotkey_label, AppMode::Dictate, "dictate"),
        (
            &settings.translate_hotkey_label,
            AppMode::Translate,
            "translate",
        ),
        (&settings.command_hotkey_label, AppMode::Command, "command"),
    ];

    let sh = app.global_shortcut();
    let _ = sh.unregister_all();

    for (label, mode, name) in shortcuts {
        if register_hotkey(&app, label, mode) {
            registered.push(name.to_string());
        }
    }

    Ok(registered)
}

#[tauri::command]
fn start_test_dictation(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
) -> Result<PipelineStatus, String> {
    let mut recording = state.recording.lock().map_err(|_| "recording lock")?;
    if recording.is_some() {
        return Err("Already recording.".to_string());
    }

    let settings = state.settings.lock().map_err(|_| "settings lock")?.clone();
    let recorder = AudioRecorder::start_with_device(settings.microphone_device_name.as_deref())
        .map_err(|e| {
            if e.contains("permission") || e.contains("denied") {
                "Microphone permission denied. Grant access in System Settings.".to_string()
            } else {
                e
            }
        })?;

    *recording = Some(recorder);
    drop(recording);

    set_pipeline_status(&app, PipelineStatus::Recording);
    Ok(PipelineStatus::Recording)
}

#[tauri::command]
fn stop_test_dictation(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
) -> Result<PipelineStatus, String> {
    let mut recording = state.recording.lock().map_err(|_| "recording lock")?;
    let recorder = recording.take().ok_or_else(|| "No active recording.")?;
    drop(recording);

    let handle = recorder.stop();
    let _ = std::fs::remove_file(&handle.path);
    tracing_or_print(&format!(
        "Recording saved (then cleaned up): {} ({} ms)",
        handle.path.display(),
        handle.duration().as_millis()
    ));

    set_pipeline_status(&app, PipelineStatus::Idle);
    Ok(PipelineStatus::Idle)
}

#[tauri::command]
fn finish_and_process(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    mode: AppMode,
) -> Result<PipelineStatus, String> {
    let recording_handle = {
        let mut rec = state.recording.lock().map_err(|_| "recording lock")?;
        let recorder = rec.take().ok_or_else(|| "No active recording.")?;
        recorder.stop()
    };

    let mut active = state.active_mode.lock().map_err(|_| "active_mode lock")?;
    *active = None;
    drop(active);

    tracing_or_print(&format!(
        "Recording complete: {} ({} ms), mode: {:?}",
        recording_handle.path.display(),
        recording_handle.duration().as_millis(),
        mode
    ));

    set_pipeline_status(&app, PipelineStatus::Transcribing);

    let settings = state.settings.lock().map_err(|_| "settings lock")?.clone();
    let api_key = state
        .secret_store
        .get_secret(&SecretRef {
            provider_id: "openai".to_string(),
            account: "api-key".to_string(),
        })
        .ok()
        .flatten();

    run_pipeline(app.clone(), recording_handle.path, mode, settings, api_key);

    Ok(PipelineStatus::Transcribing)
}

#[tauri::command]
fn cancel_test_dictation(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
) -> Result<PipelineStatus, String> {
    let recorder = {
        let mut rec = state.recording.lock().map_err(|_| "recording lock")?;
        rec.take().ok_or_else(|| "No active recording to cancel.")?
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
fn set_api_key(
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
fn get_api_key_status(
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
fn delete_api_key(state: tauri::State<'_, AppState>, provider_id: String) -> Result<(), String> {
    state
        .secret_store
        .delete_secret(&SecretRef {
            provider_id,
            account: "api-key".to_string(),
        })
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_history(state: tauri::State<'_, AppState>) -> Result<Vec<HistoryEntry>, String> {
    state.history_store.get_entries(50)
}

#[tauri::command]
fn clear_history(state: tauri::State<'_, AppState>) -> Result<(), String> {
    state.history_store.clear_entries()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .map_err(|e| format!("Failed to get app data dir: {}", e))?;

            let state = AppState::load(app_data_dir).map_err(|e| format!("{}", e))?;
            let settings = state.settings.lock().unwrap().clone();

            app.manage(state);

            let menu = build_tray_menu(app.handle(), &settings)?;

            let _tray = TrayIconBuilder::with_id("vowel-tray")
                .icon(
                    Image::from_bytes(include_bytes!("../icons/tray-icon.png"))
                        .unwrap_or_else(|_| app.default_window_icon().unwrap().clone()),
                )
                .tooltip("Vowel — Ready")
                .menu(&menu)
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "open" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    id if id == "microphone:auto" => {
                        let _ = set_microphone_device(app, None);
                    }
                    id if id.starts_with("microphone:device:") => {
                        if let Some(index) = id
                            .strip_prefix("microphone:device:")
                            .and_then(|s| s.parse::<usize>().ok())
                        {
                            if let Ok(devices) = audio::input_devices() {
                                if let Some(device) = devices.get(index) {
                                    let _ = set_microphone_device(app, Some(device.name.clone()));
                                }
                            }
                        }
                    }
                    _ => {}
                })
                .build(app)?;

            let handle = app.handle().clone();
            register_hotkey(&handle, &settings.hotkey_label, AppMode::Dictate);
            register_hotkey(
                &handle,
                &settings.translate_hotkey_label,
                AppMode::Translate,
            );
            register_hotkey(&handle, &settings.command_hotkey_label, AppMode::Command);

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_bootstrap_state,
            save_settings,
            start_test_dictation,
            stop_test_dictation,
            finish_and_process,
            cancel_test_dictation,
            check_permissions,
            open_permission_settings,
            list_audio_input_devices,
            register_shortcuts_command,
            set_api_key,
            get_api_key_status,
            delete_api_key,
            get_history,
            clear_history,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_single_char_key() {
        let s = parse_shortcut_label("A").unwrap();
        assert_eq!(s.mods, Modifiers::empty());
        assert_eq!(s.key, Code::KeyA);
    }

    #[test]
    fn parse_command_plus_key() {
        let s = parse_shortcut_label("Command+A").unwrap();
        assert_eq!(s.mods, Modifiers::SUPER);
        assert_eq!(s.key, Code::KeyA);
    }

    #[test]
    fn parse_shift_option_plus_key() {
        let s = parse_shortcut_label("Shift+Option+K").unwrap();
        assert!(s.mods.contains(Modifiers::SHIFT));
        assert!(s.mods.contains(Modifiers::ALT));
        assert_eq!(s.key, Code::KeyK);
    }

    #[test]
    fn parse_fn_only_falls_back_to_space() {
        let s = parse_shortcut_label("fn").unwrap();
        assert_eq!(s.mods, Modifiers::FN);
        assert_eq!(s.key, Code::Space);
    }

    #[test]
    fn parse_option_fn() {
        let s = parse_shortcut_label("Option+fn").unwrap();
        assert!(s.mods.contains(Modifiers::ALT));
        assert!(s.mods.contains(Modifiers::FN));
        assert_eq!(s.key, Code::Space);
    }

    #[test]
    fn parse_control_shift_fn() {
        let s = parse_shortcut_label("Control+Shift+fn").unwrap();
        assert!(s.mods.contains(Modifiers::CONTROL));
        assert!(s.mods.contains(Modifiers::SHIFT));
        assert!(s.mods.contains(Modifiers::FN));
        assert_eq!(s.key, Code::Space);
    }

    #[test]
    fn parse_space_key() {
        let s = parse_shortcut_label("Space").unwrap();
        assert_eq!(s.mods, Modifiers::empty());
        assert_eq!(s.key, Code::Space);
    }

    #[test]
    fn parse_command_space() {
        let s = parse_shortcut_label("Command+Space").unwrap();
        assert_eq!(s.mods, Modifiers::SUPER);
        assert_eq!(s.key, Code::Space);
    }

    #[test]
    fn parse_single_digit() {
        let s = parse_shortcut_label("1").unwrap();
        assert_eq!(s.key, Code::Digit1);
    }

    #[test]
    fn parse_f_keys() {
        let s = parse_shortcut_label("F5").unwrap();
        assert_eq!(s.key, Code::F5);
    }

    #[test]
    fn parse_named_keys() {
        assert_eq!(parse_shortcut_label("Escape").unwrap().key, Code::Escape);
        assert_eq!(parse_shortcut_label("Enter").unwrap().key, Code::Enter);
        assert_eq!(parse_shortcut_label("Tab").unwrap().key, Code::Tab);
        assert_eq!(
            parse_shortcut_label("Backspace").unwrap().key,
            Code::Backspace
        );
    }

    #[test]
    fn parse_arrow_keys() {
        assert_eq!(parse_shortcut_label("Up").unwrap().key, Code::ArrowUp);
        assert_eq!(parse_shortcut_label("Down").unwrap().key, Code::ArrowDown);
        assert_eq!(parse_shortcut_label("Left").unwrap().key, Code::ArrowLeft);
        assert_eq!(parse_shortcut_label("Right").unwrap().key, Code::ArrowRight);
    }

    #[test]
    fn parse_special_chars() {
        assert_eq!(parse_shortcut_label(".").unwrap().key, Code::Period);
        assert_eq!(parse_shortcut_label(",").unwrap().key, Code::Comma);
        assert_eq!(parse_shortcut_label("/").unwrap().key, Code::Slash);
        assert_eq!(parse_shortcut_label(";").unwrap().key, Code::Semicolon);
    }

    #[test]
    fn parse_command_special_char() {
        let s = parse_shortcut_label("Command+.").unwrap();
        assert_eq!(s.mods, Modifiers::SUPER);
        assert_eq!(s.key, Code::Period);
    }

    #[test]
    fn parse_with_extra_spaces() {
        let s = parse_shortcut_label(" Command + Option + K ").unwrap();
        assert!(s.mods.contains(Modifiers::SUPER));
        assert!(s.mods.contains(Modifiers::ALT));
        assert_eq!(s.key, Code::KeyK);
    }

    #[test]
    fn parse_empty_string_is_none() {
        assert!(parse_shortcut_label("").is_none());
    }

    #[test]
    fn parse_multiple_keys_is_none() {
        assert!(parse_shortcut_label("A+B").is_none());
    }

    #[test]
    fn tray_tooltip_all_statuses() {
        assert_eq!(tray_tooltip(PipelineStatus::Idle), "Vowel — Ready");
        assert_eq!(
            tray_tooltip(PipelineStatus::Recording),
            "Vowel — Recording…"
        );
        assert_eq!(
            tray_tooltip(PipelineStatus::Transcribing),
            "Vowel — Transcribing…"
        );
        assert_eq!(
            tray_tooltip(PipelineStatus::Transforming),
            "Vowel — Transforming…"
        );
        assert_eq!(tray_tooltip(PipelineStatus::Pasting), "Vowel — Pasting…");
        assert_eq!(tray_tooltip(PipelineStatus::Error), "Vowel — Error");
    }

    #[test]
    fn settings_default_values() {
        let s = AppSettings::default();
        assert_eq!(s.default_mode, AppMode::Dictate);
        assert_eq!(s.target_language, "English");
        assert_eq!(s.hotkey_label, "fn");
        assert_eq!(s.translate_hotkey_label, "Option+fn");
        assert_eq!(s.command_hotkey_label, "Shift+fn");
        assert_eq!(s.microphone_device_name, None);
        assert_eq!(s.history, settings::HistorySetting::Enabled);
    }

    #[test]
    fn parse_all_f_keys() {
        for i in 1..=20 {
            let label = format!("F{}", i);
            let result = parse_shortcut_label(&label);
            assert!(result.is_some(), "F{} should parse", i);
        }
    }

    #[test]
    fn parse_all_single_letters() {
        for ch in 'A'..='Z' {
            let label = ch.to_string();
            let result = parse_shortcut_label(&label);
            assert!(result.is_some(), "{} should parse", ch);
        }
    }

    #[test]
    fn parse_all_digits() {
        for ch in '0'..='9' {
            let label = ch.to_string();
            let result = parse_shortcut_label(&label);
            assert!(result.is_some(), "{} should parse", ch);
        }
    }
}
