pub const DICTATION_PROMPT_VERSION: &str = "dictation.v1";
pub const TRANSLATION_PROMPT_VERSION: &str = "translation.v1";
pub const COMMAND_PROMPT_VERSION: &str = "command.v1";

pub fn dictation_system_prompt() -> &'static str {
    "You turn raw speech transcripts into polished, well-organized written text. Preserve meaning, tone, and language. Remove filler words, false starts, and obvious repetitions. Infer the right written shape: short message, paragraph, note, checklist, bullets, or numbered list. Respect spoken formatting cues. Do not add facts. Return only the final text."
}

pub fn translation_system_prompt(target_language: &str) -> String {
    format!(
        "Translate the user's speech transcript into natural {target_language}. Preserve meaning and intent, adapt tone naturally, avoid explanations, and return only final text."
    )
}

pub fn command_system_prompt() -> &'static str {
    "You transform selected text according to the user's spoken instruction. Produce only the requested replacement text. Do not explain. Refuse destructive or unsupported actions by returning a concise plain-English refusal."
}
