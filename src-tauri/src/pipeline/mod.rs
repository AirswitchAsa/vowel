use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{Emitter, Manager};

use crate::app_shell::{
    emit_pipeline_error, present_overlay_result, set_pipeline_status, tracing_or_print, AppState,
};
use crate::audio::AudioRecorder;
use crate::engines::{self, LanguageRequest};
use crate::hotkey;
use crate::output::{self, OutputRequest};
use crate::platform_macos;
use crate::prompts;
use crate::settings::{AppMode, AppSettings, HistorySetting};
use crate::storage::HistoryEntry;

/// Safety cap so a missed key-up cannot leave a hotkey recording forever.
const MAX_RECORDING_DURATION: Duration = Duration::from_secs(5 * 60);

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

/// Task -> system prompt mapping. Prompt selection lives in the pipeline so
/// engines stay mode-blind.
pub fn system_prompt_for(mode: AppMode, settings: &AppSettings) -> String {
    match mode {
        AppMode::Dictate => prompts::dictation_system_prompt().to_string(),
        AppMode::Translate => prompts::translation_system_prompt(&settings.target_language),
        AppMode::Command => prompts::command_system_prompt().to_string(),
    }
}

/// Assemble the user message from the transcript and any captured selection.
fn build_user_content(transcript: &str, selected_text: Option<&str>) -> String {
    match selected_text {
        Some(context) => format!("Selected text: {}\n\nTranscript: {}", context, transcript),
        None => transcript.to_string(),
    }
}

/// Begin recording for a hotkey-triggered request. No-op if a request is
/// already in flight.
pub fn start_dictation_for_mode(app: &tauri::AppHandle, mode: AppMode) {
    let state = app.state::<AppState>();

    // Reject a new request while a previous one is still being processed:
    // overlapping pipelines would race on the clipboard during paste.
    {
        let status = state
            .status
            .lock()
            .map(|s| *s)
            .unwrap_or(PipelineStatus::Idle);
        if matches!(
            status,
            PipelineStatus::Transcribing
                | PipelineStatus::Transforming
                | PipelineStatus::Pasting
        ) {
            tracing_or_print("Ignoring hotkey: a previous request is still processing.");
            hotkey::reset_machine(app, mode);
            return;
        }
    }

    {
        let mut active = state.active_mode.lock().unwrap();
        if active.is_some() {
            // Another mode already owns the in-flight request; drop this one
            // and clear the machine so its key-up does not strand it.
            drop(active);
            hotkey::reset_machine(app, mode);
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
            crate::app_shell::spawn_level_meter(app.clone(), recorder.level_handle());
            *recording = Some(recorder);
            drop(recording);

            // Read the selection now, while the user's target text is still
            // focused. Command mode uses the Accessibility API so no synthetic
            // copy keystroke clashes with the still-held Command hotkey.
            if let Ok(mut selection) = state.captured_selection.lock() {
                *selection = if mode == AppMode::Command {
                    platform_macos::selected_text()
                } else {
                    None
                };
            }

            let generation = state.recording_generation.fetch_add(1, Ordering::SeqCst) + 1;
            set_pipeline_status(app, PipelineStatus::Recording);
            spawn_recording_watchdog(app.clone(), mode, generation);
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

/// After `MAX_RECORDING_DURATION`, force-submit a recording that is still
/// running under the same generation — the signature of a missed key-up.
fn spawn_recording_watchdog(app: tauri::AppHandle, mode: AppMode, generation: u64) {
    std::thread::spawn(move || {
        std::thread::sleep(MAX_RECORDING_DURATION);

        let state = app.state::<AppState>();
        let still_recording = state.recording_generation.load(Ordering::SeqCst) == generation
            && state
                .recording
                .lock()
                .map(|recording| recording.is_some())
                .unwrap_or(false);

        if still_recording {
            tracing_or_print("Max recording duration reached; auto-submitting recording.");
            hotkey::reset_machine(&app, mode);
            submit_active_recording(&app, mode);
        }
    });
}

/// Stop the active hotkey recording and hand it to the transcription pipeline.
///
/// `mode` identifies the hotkey requesting the submit. If it does not own the
/// in-flight request the call is ignored, so a different mode's key-up cannot
/// submit a recording that belongs to another hotkey.
pub fn submit_active_recording(app: &tauri::AppHandle, mode: AppMode) {
    let state = app.state::<AppState>();

    {
        let mut active = match state.active_mode.lock() {
            Ok(a) => a,
            Err(_) => return,
        };
        match *active {
            Some(m) if m == mode => *active = None,
            _ => {
                drop(active);
                hotkey::reset_machine(app, mode);
                return;
            }
        }
    }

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
    run_pipeline(app.clone(), recording_handle.path.clone(), mode, settings);
}

/// Discard the active recording without processing it.
///
/// `mode` identifies the requester; as with `submit_active_recording`, a call
/// from a mode that does not own the in-flight request is ignored. Used by the
/// overlay Cancel button and the in-app test control.
pub fn cancel_active_recording(app: &tauri::AppHandle, mode: AppMode) {
    let state = app.state::<AppState>();

    {
        let mut active = match state.active_mode.lock() {
            Ok(a) => a,
            Err(_) => return,
        };
        match *active {
            Some(m) if m == mode => *active = None,
            _ => {
                drop(active);
                hotkey::reset_machine(app, mode);
                return;
            }
        }
    }

    let recording_handle = {
        let mut rec = match state.recording.lock() {
            Ok(r) => r,
            Err(_) => return,
        };
        match rec.take() {
            Some(recorder) => recorder.stop(),
            None => {
                set_pipeline_status(app, PipelineStatus::Idle);
                return;
            }
        }
    };

    let _ = std::fs::remove_file(&recording_handle.path);
    if let Ok(mut selection) = state.captured_selection.lock() {
        *selection = None;
    }
    hotkey::reset_machine(app, mode);
    tracing_or_print(&format!(
        "Recording cancelled, file removed: {}",
        recording_handle.path.display()
    ));
    set_pipeline_status(app, PipelineStatus::Idle);
}

/// Run transcription -> transformation -> output insertion on a worker thread.
///
/// Engines resolve their own credentials, so no API key is threaded in here.
pub fn run_pipeline(
    app: tauri::AppHandle,
    recording_path: PathBuf,
    mode: AppMode,
    settings: AppSettings,
) {
    std::thread::spawn(move || {
        set_pipeline_status(&app, PipelineStatus::Transcribing);
        let state = app.state::<AppState>();

        let transcription_engine = match engines::resolve_transcription_engine(
            &settings.transcription,
            &state.secret_store,
        ) {
            Ok(engine) => engine,
            Err(e) => {
                emit_pipeline_error(&app, e);
                let _ = std::fs::remove_file(&recording_path);
                return;
            }
        };

        let raw_transcript =
            match transcription_engine.transcribe(&recording_path.to_string_lossy()) {
                Ok(text) => text,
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

        // Command mode reads its selection at recording start (see
        // `start_dictation_for_mode`); consume it here. Dictate and Translate
        // never carry a selection.
        let selected_text_context = if mode == AppMode::Command {
            state
                .captured_selection
                .lock()
                .ok()
                .and_then(|mut selection| selection.take())
        } else {
            None
        };

        set_pipeline_status(&app, PipelineStatus::Transforming);

        let language_engine = match mode {
            AppMode::Dictate | AppMode::Translate => {
                engines::resolve_transform_engine(&settings.transform, &state.secret_store)
            }
            AppMode::Command => {
                engines::resolve_command_engine(&settings.command, &state.secret_store)
            }
        };
        let language_engine = match language_engine {
            Ok(engine) => engine,
            Err(e) => {
                emit_pipeline_error(&app, e);
                let _ = std::fs::remove_file(&recording_path);
                return;
            }
        };

        let request = LanguageRequest {
            system_prompt: system_prompt_for(mode, &settings),
            user_content: build_user_content(&raw_transcript, selected_text_context.as_deref()),
        };
        let final_text = match language_engine.transform(&request) {
            Ok(text) => text,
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

        // Insert into the focused app only when it can actually receive text.
        // When it cannot, pasting would drop the result into nothing, so the
        // text is surfaced in the overlay fallback card instead.
        let (pasted, clipboard_restored) = if platform_macos::focus_accepts_text() {
            set_pipeline_status(&app, PipelineStatus::Pasting);
            match output::insert_output(&OutputRequest {
                text: final_text.clone(),
                replace_selection: mode == AppMode::Command && selected_text_context.is_some(),
            }) {
                Ok(output_result) => (output_result.pasted, output_result.clipboard_restored),
                Err(e) => {
                    emit_pipeline_error(&app, e);
                    let _ = std::fs::remove_file(&recording_path);
                    return;
                }
            }
        } else {
            present_overlay_result(&app, &final_text);
            (false, false)
        };

        let result = PipelineResult {
            final_text,
            pasted,
            clipboard_restored,
            history_entry_id,
        };

        let _ = app.emit("pipeline-result", &result);
        set_pipeline_status(&app, PipelineStatus::Idle);
        let _ = std::fs::remove_file(&recording_path);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings_with_language(language: &str) -> AppSettings {
        AppSettings {
            target_language: language.to_string(),
            ..AppSettings::default()
        }
    }

    #[test]
    fn dictate_maps_to_dictation_prompt() {
        let prompt = system_prompt_for(AppMode::Dictate, &AppSettings::default());
        assert!(prompt.contains("polished"));
    }

    #[test]
    fn translate_maps_to_translation_prompt_with_language() {
        let prompt = system_prompt_for(AppMode::Translate, &settings_with_language("Japanese"));
        assert!(prompt.contains("Japanese"));
        assert!(prompt.contains("Translate"));
    }

    #[test]
    fn command_maps_to_command_prompt() {
        let prompt = system_prompt_for(AppMode::Command, &AppSettings::default());
        assert!(prompt.contains("transform"));
    }

    #[test]
    fn user_content_is_plain_transcript_without_selection() {
        assert_eq!(build_user_content("hello there", None), "hello there");
    }

    #[test]
    fn user_content_includes_selected_text() {
        let content = build_user_content("make it bold", Some("draft text"));
        assert!(content.contains("Selected text: draft text"));
        assert!(content.contains("Transcript: make it bold"));
    }
}
