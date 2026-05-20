use serde::{Deserialize, Serialize};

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
