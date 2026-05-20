use serde::{Deserialize, Serialize};

use crate::settings::AppMode;

pub mod openai;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscriptionInput {
    pub audio_path: String,
    pub language_hint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscriptionResult {
    pub text: String,
    pub language: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransformInput {
    pub transcript: String,
    pub mode: AppMode,
    pub target_language: Option<String>,
    pub selected_text_context: Option<String>,
    pub instruction: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransformResult {
    pub text: String,
}

pub trait Transcriber {
    fn provider_id(&self) -> &'static str;
    fn transcribe(
        &self,
        api_key: &str,
        input: &TranscriptionInput,
    ) -> Result<TranscriptionResult, String>;
}

pub trait Transformer {
    fn provider_id(&self) -> &'static str;
    fn transform(&self, api_key: &str, input: &TransformInput) -> Result<TransformResult, String>;
}
