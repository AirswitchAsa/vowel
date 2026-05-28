use crate::engines::{LanguageEngine, LanguageRequest, TranscriptionEngine};

const OPENAI_AUDIO_URL: &str = "https://api.openai.com/v1/audio/transcriptions";
const OPENAI_RESPONSES_URL: &str = "https://api.openai.com/v1/responses";
const REQUEST_TIMEOUT_SECONDS: u64 = 60;

fn http_client() -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(REQUEST_TIMEOUT_SECONDS))
        .build()
        .map_err(|e| format!("Failed to build HTTP client: {}", e))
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

/// Map a non-success OpenAI HTTP response to an actionable, user-facing message.
///
/// Surfaces the provider's own `error.message` where useful but never the whole
/// raw body, and translates the common statuses into concrete next steps.
fn map_api_error(status: reqwest::StatusCode, body: &str) -> String {
    let detail = serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|v| {
            v["error"]["message"]
                .as_str()
                .map(|s| s.trim().to_string())
        })
        .filter(|s| !s.is_empty());
    let code = status.as_u16();
    match code {
        401 => "OpenAI rejected your API key (401). Check the key in Model settings.".to_string(),
        403 => {
            "Your OpenAI account is not allowed to use this model or feature (403).".to_string()
        }
        404 => match detail {
            Some(d) => format!("OpenAI: {d} (404). Pick a different model in Model settings."),
            None => "The requested model was not found (404). Pick a different model in Model settings."
                .to_string(),
        },
        429 => {
            "OpenAI rate limit or quota reached (429). Wait a moment, or check your plan and billing."
                .to_string()
        }
        500..=599 => format!("OpenAI had a server error ({code}). Try again in a moment."),
        _ => match detail {
            Some(d) => format!("OpenAI error ({code}): {d}"),
            None => format!("OpenAI returned an unexpected error ({code})."),
        },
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
            return Err(map_api_error(status, &body));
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
            return Err(map_api_error(status, &body_text));
        }

        let json: serde_json::Value = serde_json::from_str(&body_text)
            .map_err(|e| format!("Failed to parse response: {}", e))?;

        extract_output_text(&json)
            .ok_or_else(|| format!("Unexpected response format: {}", body_text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::StatusCode;

    #[test]
    fn maps_401_to_key_message() {
        let msg = map_api_error(StatusCode::UNAUTHORIZED, "{}");
        assert!(msg.contains("API key"));
        assert!(msg.contains("401"));
    }

    #[test]
    fn maps_429_to_rate_limit_message() {
        let msg = map_api_error(StatusCode::TOO_MANY_REQUESTS, "");
        assert!(msg.contains("rate limit") || msg.contains("quota"));
    }

    #[test]
    fn surfaces_provider_detail_for_404_without_raw_body() {
        let body = r#"{"error":{"message":"The model `gpt-x` does not exist","code":"model_not_found"}}"#;
        let msg = map_api_error(StatusCode::NOT_FOUND, body);
        assert!(msg.contains("does not exist"));
        assert!(msg.contains("Model settings"));
        // The raw JSON envelope is not leaked verbatim.
        assert!(!msg.contains("\"error\""));
    }

    #[test]
    fn extract_output_text_prefers_convenience_field() {
        let json = serde_json::json!({ "output_text": "hello" });
        assert_eq!(extract_output_text(&json).as_deref(), Some("hello"));
    }

    #[test]
    fn extract_output_text_walks_output_array() {
        let json = serde_json::json!({
            "output": [
                { "type": "web_search_call" },
                { "type": "message", "content": [
                    { "type": "output_text", "text": "final answer" }
                ]}
            ]
        });
        assert_eq!(extract_output_text(&json).as_deref(), Some("final answer"));
    }
}
