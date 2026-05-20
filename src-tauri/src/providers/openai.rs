use crate::prompts;
use crate::providers::{
    Transcriber, TranscriptionInput, TranscriptionResult, TransformInput, TransformResult,
    Transformer,
};

pub struct OpenAITranscriber;

impl OpenAITranscriber {
    const OPENAI_AUDIO_URL: &'static str = "https://api.openai.com/v1/audio/transcriptions";
}

impl Transcriber for OpenAITranscriber {
    fn provider_id(&self) -> &'static str {
        "openai"
    }

    fn transcribe(
        &self,
        api_key: &str,
        input: &TranscriptionInput,
    ) -> Result<TranscriptionResult, String> {
        let client = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(60))
            .build()
            .map_err(|e| format!("Failed to build HTTP client: {}", e))?;

        let audio_data = std::fs::read(&input.audio_path)
            .map_err(|e| format!("Failed to read audio file: {}", e))?;

        let part = reqwest::blocking::multipart::Part::bytes(audio_data)
            .file_name("recording.wav")
            .mime_str("audio/wav")
            .map_err(|e| format!("Failed to create multipart part: {}", e))?;

        let mut form = reqwest::blocking::multipart::Form::new()
            .text("model", "whisper-1")
            .part("file", part);

        if let Some(ref lang) = input.language_hint {
            form = form.text("language", lang.clone());
        }

        let response = client
            .post(Self::OPENAI_AUDIO_URL)
            .bearer_auth(api_key)
            .multipart(form)
            .send()
            .map_err(|e| {
                if e.is_timeout() {
                    "Transcription request timed out. Check your network connection.".to_string()
                } else if e.is_connect() {
                    "Could not reach OpenAI. Check your network.".to_string()
                } else {
                    format!("Transcription request failed: {}", e)
                }
            })?;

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

        let language = json["language"].as_str().map(|s| s.to_string());

        Ok(TranscriptionResult { text, language })
    }
}

pub struct OpenAITransformer;

impl OpenAITransformer {
    const OPENAI_CHAT_URL: &'static str = "https://api.openai.com/v1/chat/completions";
}

impl Transformer for OpenAITransformer {
    fn provider_id(&self) -> &'static str {
        "openai"
    }

    fn transform(&self, api_key: &str, input: &TransformInput) -> Result<TransformResult, String> {
        let client = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(60))
            .build()
            .map_err(|e| format!("Failed to build HTTP client: {}", e))?;

        let system_prompt = match input.mode {
            crate::settings::AppMode::Dictate => prompts::dictation_system_prompt().to_string(),
            crate::settings::AppMode::Translate => prompts::translation_system_prompt(
                input.target_language.as_deref().unwrap_or("English"),
            ),
            crate::settings::AppMode::Command => prompts::command_system_prompt().to_string(),
        };

        let user_content = if let Some(ref instruction) = input.instruction {
            format!(
                "Instruction: {}\n\nTranscript: {}",
                instruction, input.transcript
            )
        } else if let Some(ref context) = input.selected_text_context {
            format!(
                "Selected text: {}\n\nTranscript: {}",
                context, input.transcript
            )
        } else {
            input.transcript.clone()
        };

        let body = serde_json::json!({
            "model": "gpt-4o-mini",
            "messages": [
                { "role": "system", "content": system_prompt },
                { "role": "user", "content": user_content }
            ],
            "temperature": 0.3,
            "max_tokens": 4096
        });

        let response = client
            .post(Self::OPENAI_CHAT_URL)
            .bearer_auth(api_key)
            .json(&body)
            .send()
            .map_err(|e| {
                if e.is_timeout() {
                    "Transformation request timed out. Check your network connection.".to_string()
                } else if e.is_connect() {
                    "Could not reach OpenAI. Check your network.".to_string()
                } else {
                    format!("Transformation request failed: {}", e)
                }
            })?;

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

        Ok(TransformResult { text })
    }
}
