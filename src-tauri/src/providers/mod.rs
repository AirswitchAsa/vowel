pub mod openai;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderConfig {
    pub provider_id: String,
    pub capability_id: String,
    pub model: String,
    pub api_key_ref: String,
    pub base_url: Option<String>,
    pub timeout_seconds: u64,
    pub temperature: Option<f32>,
}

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
    pub mode: String,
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
}

pub trait Transformer {
    fn provider_id(&self) -> &'static str;
}

pub trait Translator {
    fn provider_id(&self) -> &'static str;
}

pub trait CommandRunner {
    fn provider_id(&self) -> &'static str;
}
