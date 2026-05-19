use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum AppMode {
    Dictate,
    Translate,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum RecordingBehavior {
    HoldToTalk,
    Toggle,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum OutputBehavior {
    AutoPaste,
    ClipboardOnly,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum HistorySetting {
    Off,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelSettings {
    pub transcription_model: String,
    pub polish_model: String,
}

impl Default for ModelSettings {
    fn default() -> Self {
        Self {
            transcription_model: "gpt-4o-mini-transcribe".to_string(),
            polish_model: "gpt-4.1-mini".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub default_mode: AppMode,
    pub target_language: String,
    pub hotkey_label: String,
    pub recording_behavior: RecordingBehavior,
    pub output_behavior: OutputBehavior,
    pub history: HistorySetting,
    pub provider_id: String,
    pub models: ModelSettings,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            default_mode: AppMode::Dictate,
            target_language: "English".to_string(),
            hotkey_label: "fn".to_string(),
            recording_behavior: RecordingBehavior::HoldToTalk,
            output_behavior: OutputBehavior::AutoPaste,
            history: HistorySetting::Off,
            provider_id: "openai".to_string(),
            models: ModelSettings::default(),
        }
    }
}
