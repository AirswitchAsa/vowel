use crate::engines::{LanguageEngine, LanguageRequest, TranscriptionEngine};

const OPENAI_AUDIO_URL: &str = "https://api.openai.com/v1/audio/transcriptions";
const OPENAI_RESPONSES_URL: &str = "https://api.openai.com/v1/responses";
const OPENAI_MODELS_URL: &str = "https://api.openai.com/v1/models";
const REQUEST_TIMEOUT_SECONDS: u64 = 60;
const VALIDATION_TIMEOUT_SECONDS: u64 = 15;

fn http_client() -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(REQUEST_TIMEOUT_SECONDS))
        .build()
        .map_err(|e| format!("Failed to build HTTP client: {}", e))
}

/// Verify an OpenAI API key against a lightweight authenticated endpoint.
///
/// Called when the user enters a key so a wrong or revoked key is caught at
/// entry rather than surfacing later as a failed dictation. Returns `Ok(())`
/// when OpenAI accepts the key, or a human-readable reason it did not.
pub fn validate_api_key(api_key: &str) -> Result<(), String> {
    let key = api_key.trim();
    if key.is_empty() {
        return Err("Enter an API key.".to_string());
    }

    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(VALIDATION_TIMEOUT_SECONDS))
        .build()
        .map_err(|e| format!("Failed to build HTTP client: {}", e))?;

    let response = client
        .get(OPENAI_MODELS_URL)
        .bearer_auth(key)
        .send()
        .map_err(map_request_error)?;

    let status = response.status();
    if status.is_success() {
        Ok(())
    } else if status.as_u16() == 401 {
        Err("OpenAI rejected this key. Check that it is correct and active.".to_string())
    } else if status.as_u16() == 429 {
        Err("This key is rate-limited or has no remaining quota.".to_string())
    } else {
        Err(format!("Could not verify the key (HTTP {}).", status.as_u16()))
    }
}

fn map_request_error(e: reqwest::Error) -> String {
    if e.is_timeout() {
        "The request timed out. Check your network connection.".to_string()
    } else if e.is_connect() {
        "Could not reach OpenAI. Check your network.".to_string()
    } else {
        format!("Request failed: {}", e)
    }
}

/// OpenAI-backed transcription engine. Credentials are resolved at construction.
pub struct OpenAiTranscriptionEngine {
    api_key: String,
    model: String,
}

impl OpenAiTranscriptionEngine {
    pub fn new(api_key: String, model: String) -> Self {
        Self { api_key, model }
    }
}

impl TranscriptionEngine for OpenAiTranscriptionEngine {
    fn transcribe(&self, audio_path: &str) -> Result<String, String> {
        let client = http_client()?;

        let audio_data =
            std::fs::read(audio_path).map_err(|e| format!("Failed to read audio file: {}", e))?;

        let part = reqwest::blocking::multipart::Part::bytes(audio_data)
            .file_name("recording.wav")
            .mime_str("audio/wav")
            .map_err(|e| format!("Failed to create multipart part: {}", e))?;

        let form = reqwest::blocking::multipart::Form::new()
            .text("model", self.model.clone())
            .part("file", part);

        let response = client
            .post(OPENAI_AUDIO_URL)
            .bearer_auth(&self.api_key)
            .multipart(form)
            .send()
            .map_err(map_request_error)?;

        let status = response.status();
        let body = response
            .text()
            .map_err(|e| format!("Failed to read response: {}", e))?;

        if !status.is_success() {
            return Err(format!("OpenAI API error ({}): {}", status.as_u16(), body));
        }

        let json: serde_json::Value =
            serde_json::from_str(&body).map_err(|e| format!("Failed to parse response: {}", e))?;

        let text = json["text"]
            .as_str()
            .ok_or_else(|| format!("Unexpected response format: {}", body))?
            .to_string();

        Ok(text)
    }
}

/// OpenAI-backed language engine, built on the Responses API. Web grounding is
/// fixed at construction: when enabled, the request carries the hosted
/// `web_search` tool. A grounded request that fails surfaces as an ordinary
/// transformation error with no non-grounded fallback.
pub struct OpenAiLanguageEngine {
    api_key: String,
    model: String,
    web_grounding: bool,
}

impl OpenAiLanguageEngine {
    pub fn new(api_key: String, model: String, web_grounding: bool) -> Self {
        Self {
            api_key,
            model,
            web_grounding,
        }
    }
}

/// Pull the assistant's text out of a Responses API result: prefer the
/// convenience `output_text`, then fall back to walking the `output` array.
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

impl LanguageEngine for OpenAiLanguageEngine {
    fn transform(&self, request: &LanguageRequest) -> Result<String, String> {
        let client = http_client()?;

        let mut body = serde_json::json!({
            "model": self.model,
            "instructions": request.system_prompt,
            "input": request.user_content,
        });

        if self.web_grounding {
            body["tools"] = serde_json::json!([{ "type": "web_search" }]);
        }

        let response = client
            .post(OPENAI_RESPONSES_URL)
            .bearer_auth(&self.api_key)
            .json(&body)
            .send()
            .map_err(map_request_error)?;

        let status = response.status();
        let body_text = response
            .text()
            .map_err(|e| format!("Failed to read response: {}", e))?;

        if !status.is_success() {
            return Err(format!(
                "OpenAI API error ({}): {}",
                status.as_u16(),
                body_text
            ));
        }

        let json: serde_json::Value = serde_json::from_str(&body_text)
            .map_err(|e| format!("Failed to parse response: {}", e))?;

        extract_output_text(&json)
            .ok_or_else(|| format!("Unexpected response format: {}", body_text))
    }
}
