use super::{CommandRunner, Transcriber, Transformer, Translator};

#[derive(Debug, Clone, Default)]
pub struct OpenAITranscriber;

impl Transcriber for OpenAITranscriber {
    fn provider_id(&self) -> &'static str {
        "openai"
    }
}

#[derive(Debug, Clone, Default)]
pub struct OpenAITransformer;

impl Transformer for OpenAITransformer {
    fn provider_id(&self) -> &'static str {
        "openai"
    }
}

#[derive(Debug, Clone, Default)]
pub struct OpenAITranslator;

impl Translator for OpenAITranslator {
    fn provider_id(&self) -> &'static str {
        "openai"
    }
}

#[derive(Debug, Clone, Default)]
pub struct OpenAICommandRunner;

impl CommandRunner for OpenAICommandRunner {
    fn provider_id(&self) -> &'static str {
        "openai"
    }
}

#[derive(Debug, Clone, Default)]
pub struct LocalTranscriber;

#[derive(Debug, Clone, Default)]
pub struct LocalTransformer;
