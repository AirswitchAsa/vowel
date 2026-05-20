pub mod openai;

use crate::settings::{
    CommandEngineConfig, EngineBackend, TranscriptionEngineConfig, TransformEngineConfig,
};
use crate::storage::{SecretRef, SecretStore};

use openai::{OpenAiLanguageEngine, OpenAiTranscriptionEngine};

/// Internal transcription model. Not user-selectable — `gpt-4o-mini-transcribe`
/// returns no detected-language field, which v0.1 does not use.
pub const DEFAULT_TRANSCRIPTION_MODEL: &str = "gpt-4o-mini-transcribe";

const OPENAI_PROVIDER_ID: &str = "openai";
const OPENAI_API_KEY_ACCOUNT: &str = "api-key";
const LOCAL_NOT_AVAILABLE: &str =
    "Local models are not available yet. Choose the OpenAI backend in Model settings.";

/// Audio -> text. Implementations are mode-blind.
pub trait TranscriptionEngine {
    fn transcribe(&self, audio_path: &str) -> Result<String, String>;
}

/// Text -> text. Implementations are mode-blind: the caller supplies an
/// already-resolved system prompt and user content, so the engine never
/// inspects the Vowel task.
pub trait LanguageEngine {
    fn transform(&self, request: &LanguageRequest) -> Result<String, String>;
}

/// A fully-resolved language request. Prompt selection happens in `#Pipeline`,
/// never inside an engine.
pub struct LanguageRequest {
    pub system_prompt: String,
    pub user_content: String,
}

fn openai_api_key(secrets: &dyn SecretStore) -> Result<String, String> {
    secrets
        .get_secret(&SecretRef {
            provider_id: OPENAI_PROVIDER_ID.to_string(),
            account: OPENAI_API_KEY_ACCOUNT.to_string(),
        })
        .map_err(|e| format!("Could not read the OpenAI API key: {}", e))?
        .filter(|key| !key.trim().is_empty())
        .ok_or_else(|| {
            "No API key configured. Add your OpenAI API key in Model settings.".to_string()
        })
}

/// Resolve the Transcription slot into a ready engine, pulling credentials at
/// construction so the pipeline never threads an API key.
pub fn resolve_transcription_engine(
    config: &TranscriptionEngineConfig,
    secrets: &dyn SecretStore,
) -> Result<Box<dyn TranscriptionEngine>, String> {
    match config.backend {
        EngineBackend::Openai => {
            let key = openai_api_key(secrets)?;
            Ok(Box::new(OpenAiTranscriptionEngine::new(
                key,
                DEFAULT_TRANSCRIPTION_MODEL.to_string(),
            )))
        }
        EngineBackend::Local => Err(LOCAL_NOT_AVAILABLE.to_string()),
    }
}

/// Resolve the Transform slot, which serves the Dictate and Translate tasks.
pub fn resolve_transform_engine(
    config: &TransformEngineConfig,
    secrets: &dyn SecretStore,
) -> Result<Box<dyn LanguageEngine>, String> {
    match config.backend {
        EngineBackend::Openai => {
            let key = openai_api_key(secrets)?;
            Ok(Box::new(OpenAiLanguageEngine::new(
                key,
                config.model.clone(),
                false,
            )))
        }
        EngineBackend::Local => Err(LOCAL_NOT_AVAILABLE.to_string()),
    }
}

/// Resolve the Command slot. Web grounding is baked into the engine at
/// construction; the pipeline then calls the engine identically either way.
pub fn resolve_command_engine(
    config: &CommandEngineConfig,
    secrets: &dyn SecretStore,
) -> Result<Box<dyn LanguageEngine>, String> {
    match config.backend {
        EngineBackend::Openai => {
            let key = openai_api_key(secrets)?;
            Ok(Box::new(OpenAiLanguageEngine::new(
                key,
                config.model.clone(),
                config.web_grounding,
            )))
        }
        EngineBackend::Local => Err(LOCAL_NOT_AVAILABLE.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::SecretStoreError;

    struct FakeSecrets {
        key: Option<String>,
    }

    impl SecretStore for FakeSecrets {
        fn get_secret(&self, _r: &SecretRef) -> Result<Option<String>, SecretStoreError> {
            Ok(self.key.clone())
        }
        fn set_secret(&self, _r: &SecretRef, _v: &str) -> Result<(), SecretStoreError> {
            Ok(())
        }
        fn delete_secret(&self, _r: &SecretRef) -> Result<(), SecretStoreError> {
            Ok(())
        }
    }

    fn with_key() -> FakeSecrets {
        FakeSecrets {
            key: Some("sk-test-key".to_string()),
        }
    }

    fn without_key() -> FakeSecrets {
        FakeSecrets { key: None }
    }

    #[test]
    fn openai_transcription_resolves_with_key() {
        let cfg = TranscriptionEngineConfig::default();
        assert!(resolve_transcription_engine(&cfg, &with_key()).is_ok());
    }

    #[test]
    fn openai_transform_resolves_with_key() {
        let cfg = TransformEngineConfig::default();
        assert!(resolve_transform_engine(&cfg, &with_key()).is_ok());
    }

    #[test]
    fn openai_command_resolves_with_key_and_grounding() {
        let cfg = CommandEngineConfig::default();
        assert!(cfg.web_grounding, "default config grounds the Command slot");
        assert!(resolve_command_engine(&cfg, &with_key()).is_ok());
    }

    #[test]
    fn openai_backend_fails_without_key() {
        let cfg = TransformEngineConfig::default();
        let err = resolve_transform_engine(&cfg, &without_key())
            .err()
            .expect("expected a missing-key error");
        assert!(err.contains("API key"), "got: {}", err);
    }

    #[test]
    fn blank_key_is_treated_as_missing() {
        let secrets = FakeSecrets {
            key: Some("   ".to_string()),
        };
        let cfg = TranscriptionEngineConfig::default();
        assert!(resolve_transcription_engine(&cfg, &secrets).is_err());
    }

    #[test]
    fn local_backend_not_available_for_any_slot() {
        let secrets = with_key();
        let transcription = TranscriptionEngineConfig {
            backend: EngineBackend::Local,
        };
        let transform = TransformEngineConfig {
            backend: EngineBackend::Local,
            model: "whatever".to_string(),
        };
        let command = CommandEngineConfig {
            backend: EngineBackend::Local,
            model: "whatever".to_string(),
            web_grounding: true,
        };

        let transcription_err = resolve_transcription_engine(&transcription, &secrets)
            .err()
            .expect("Local transcription should fail");
        let transform_err = resolve_transform_engine(&transform, &secrets)
            .err()
            .expect("Local transform should fail");
        let command_err = resolve_command_engine(&command, &secrets)
            .err()
            .expect("Local command should fail");

        assert!(transcription_err.contains("not available"));
        assert!(transform_err.contains("not available"));
        assert!(command_err.contains("not available"));
    }
}
