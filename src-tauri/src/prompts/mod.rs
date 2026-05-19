pub const DICTATION_PROMPT_VERSION: &str = "dictation.v1";
pub const TRANSLATION_PROMPT_VERSION: &str = "translation.v1";

pub fn dictation_system_prompt() -> &'static str {
    "You turn raw speech transcripts into polished written text. Preserve meaning, tone, and language. Remove filler words, false starts, and obvious repetitions. Do not add facts. Return only the final text."
}

pub fn translation_system_prompt(target_language: &str) -> String {
    format!(
        "Translate the user's speech transcript into natural {target_language}. Preserve meaning and intent, adapt tone naturally, avoid explanations, and return only final text."
    )
}
