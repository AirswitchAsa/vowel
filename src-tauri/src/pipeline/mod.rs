use serde::{Deserialize, Serialize};

use crate::settings::AppMode;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum PipelineStatus {
    Idle,
    Recording,
    Transcribing,
    Polishing,
    Pasting,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PipelineRequest {
    pub mode: AppMode,
    pub audio_path: String,
    pub target_language: Option<String>,
    pub clipboard_context: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PipelineResult {
    pub final_text: String,
    pub copied_to_clipboard: bool,
    pub pasted: bool,
}
