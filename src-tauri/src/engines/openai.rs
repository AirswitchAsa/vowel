use crate::engines::{LanguageEngine, LanguageRequest, TranscriptionEngine};

const OPENAI_AUDIO_URL: &str = "https://api.openai.com/v1/audio/transcriptions";
const OPENAI_CHAT_URL: &str = "https://api.openai.com/v1/chat/completions";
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

/// OpenAI-backed language engine. Web grounding (OpenAI web search) is fixed at
/// construction; a grounded request that fails surfaces as an ordinary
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

impl LanguageEngine for OpenAiLanguageEngine {
    fn transform(&self, request: &LanguageRequest) -> Result<String, String> {
        let client = http_client()?;

        let mut body = serde_json::json!({
            "model": self.model,
            "messages": [
                { "role": "system", "content": request.system_prompt },
                { "role": "user", "content": request.user_content }
            ],
            "max_completion_tokens": 4096
        });

        if self.web_grounding {
            body["web_search_options"] = serde_json::json!({});
        }

        let response = client
            .post(OPENAI_CHAT_URL)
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

        let text = json["choices"][0]["message"]["content"]
            .as_str()
            .ok_or_else(|| format!("Unexpected response format: {}", body_text))?
            .trim()
            .to_string();

        Ok(text)
    }
}
