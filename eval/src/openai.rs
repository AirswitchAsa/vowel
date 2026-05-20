//! Minimal OpenAI client for the eval harness.
//!
//! `transcribe` and `respond` mirror `src-tauri/src/engines/openai.rs` exactly
//! (same endpoints, request bodies, and response parsing) so the harness
//! validates the contract the app actually uses. `tts` is harness-only — it
//! generates the transcription fixtures' audio. Keep `transcribe`/`respond` in
//! sync with the app engine.

use std::path::Path;
use std::time::Duration;

const TRANSCRIPTIONS_URL: &str = "https://api.openai.com/v1/audio/transcriptions";
const RESPONSES_URL: &str = "https://api.openai.com/v1/responses";
const SPEECH_URL: &str = "https://api.openai.com/v1/audio/speech";

pub struct OpenAi {
    api_key: String,
    client: reqwest::blocking::Client,
}

impl OpenAi {
    pub fn new(api_key: String) -> Result<Self, String> {
        let client = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(120))
            .build()
            .map_err(|e| format!("Failed to build HTTP client: {e}"))?;
        Ok(Self { api_key, client })
    }

    /// Transcribe an audio file. Mirrors `OpenAiTranscriptionEngine`.
    pub fn transcribe(&self, audio_path: &Path, model: &str) -> Result<String, String> {
        let audio = std::fs::read(audio_path).map_err(|e| format!("Failed to read audio: {e}"))?;

        let part = reqwest::blocking::multipart::Part::bytes(audio)
            .file_name("recording.wav")
            .mime_str("audio/wav")
            .map_err(|e| format!("Failed to create multipart part: {e}"))?;
        let form = reqwest::blocking::multipart::Form::new()
            .text("model", model.to_string())
            .part("file", part);

        let response = self
            .client
            .post(TRANSCRIPTIONS_URL)
            .bearer_auth(&self.api_key)
            .multipart(form)
            .send()
            .map_err(|e| format!("Request failed: {e}"))?;

        let status = response.status();
        let body = response
            .text()
            .map_err(|e| format!("Failed to read response: {e}"))?;
        if !status.is_success() {
            return Err(format!("OpenAI API error ({}): {}", status.as_u16(), body));
        }

        let json: serde_json::Value =
            serde_json::from_str(&body).map_err(|e| format!("Failed to parse response: {e}"))?;
        json["text"]
            .as_str()
            .map(|s| s.trim().to_string())
            .ok_or_else(|| format!("Unexpected response format: {body}"))
    }

    /// Run a Responses API request. Mirrors `OpenAiLanguageEngine`.
    pub fn respond(
        &self,
        model: &str,
        instructions: &str,
        input: &str,
        web_search: bool,
    ) -> Result<String, String> {
        let mut body = serde_json::json!({
            "model": model,
            "instructions": instructions,
            "input": input,
        });
        if web_search {
            body["tools"] = serde_json::json!([{ "type": "web_search" }]);
        }

        let response = self
            .client
            .post(RESPONSES_URL)
            .bearer_auth(&self.api_key)
            .json(&body)
            .send()
            .map_err(|e| format!("Request failed: {e}"))?;

        let status = response.status();
        let body = response
            .text()
            .map_err(|e| format!("Failed to read response: {e}"))?;
        if !status.is_success() {
            return Err(format!("OpenAI API error ({}): {}", status.as_u16(), body));
        }

        let json: serde_json::Value =
            serde_json::from_str(&body).map_err(|e| format!("Failed to parse response: {e}"))?;
        extract_output_text(&json).ok_or_else(|| format!("Unexpected response format: {body}"))
    }

    /// Generate WAV speech for a transcription fixture (harness-only).
    pub fn tts(&self, model: &str, text: &str, out_path: &Path) -> Result<(), String> {
        let body = serde_json::json!({
            "model": model,
            "input": text,
            "voice": "alloy",
            "response_format": "wav",
        });

        let response = self
            .client
            .post(SPEECH_URL)
            .bearer_auth(&self.api_key)
            .json(&body)
            .send()
            .map_err(|e| format!("Request failed: {e}"))?;

        let status = response.status();
        if !status.is_success() {
            let body = response.text().unwrap_or_default();
            return Err(format!("OpenAI API error ({}): {}", status.as_u16(), body));
        }

        let audio = response
            .bytes()
            .map_err(|e| format!("Failed to read audio: {e}"))?;
        if let Some(parent) = out_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("Failed to create dir: {e}"))?;
        }
        std::fs::write(out_path, &audio).map_err(|e| format!("Failed to write audio: {e}"))
    }
}

/// Pull the assistant text out of a Responses API result: prefer the
/// convenience `output_text`, then fall back to walking the `output` array.
/// Mirrors `extract_output_text` in the app engine.
fn extract_output_text(json: &serde_json::Value) -> Option<String> {
    if let Some(text) = json["output_text"].as_str() {
        let text = text.trim();
        if !text.is_empty() {
            return Some(text.to_string());
        }
    }

    let mut collected = String::new();
    for item in json["output"].as_array()? {
        if item["type"].as_str() != Some("message") {
            continue;
        }
        if let Some(content) = item["content"].as_array() {
            for chunk in content {
                if chunk["type"].as_str() == Some("output_text") {
                    if let Some(text) = chunk["text"].as_str() {
                        collected.push_str(text);
                    }
                }
            }
        }
    }

    let collected = collected.trim().to_string();
    (!collected.is_empty()).then_some(collected)
}
