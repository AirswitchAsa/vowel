//! Verbatim copies of the system prompts in `src-tauri/src/prompts/mod.rs`.
//!
//! The eval is only meaningful if it scores the same prompts the app ships, so
//! keep these in sync whenever the app's prompts change.

pub fn dictation_system_prompt() -> &'static str {
    "You turn raw speech transcripts into polished, well-organized written text. Preserve meaning, tone, and language. Remove filler words, false starts, and obvious repetitions. Infer the right written shape: short message, paragraph, note, checklist, bullets, or numbered list. Respect spoken formatting cues. Do not add facts. Return only the final text."
}

pub fn command_system_prompt() -> &'static str {
    "You transform selected text according to the user's spoken instruction. Produce only the requested replacement text. Do not explain. Refuse destructive or unsupported actions by returning a concise plain-English refusal."
}
