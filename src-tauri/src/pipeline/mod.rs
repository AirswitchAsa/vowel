use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{Emitter, Manager};

use crate::app_shell::{emit_pipeline_error, set_pipeline_status, tracing_or_print, AppState};
use crate::audio::AudioRecorder;
use crate::output::{self, OutputRequest};
use crate::providers::{self, Transcriber, TranscriptionInput, TransformInput, Transformer};
use crate::settings::{AppMode, AppSettings, HistorySetting};
use crate::storage::{HistoryEntry, SecretRef, SecretStore};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum PipelineStatus {
    Idle,
    Recording,
    Transcribing,
    Transforming,
    Pasting,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PipelineResult {
    pub final_text: String,
    pub pasted: bool,
    pub clipboard_restored: bool,
    pub history_entry_id: Option<String>,
}

/// Begin recording for a hotkey-triggered request. No-op if a request is
/// already in flight.
pub fn start_dictation_for_mode(app: &tauri::AppHandle, mode: AppMode) {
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

/// Stop the active hotkey recording and hand it to the transcription pipeline.
pub fn submit_active_recording(app: &tauri::AppHandle) {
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

/// Run transcription -> transformation -> output insertion on a worker thread.
pub fn run_pipeline(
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
