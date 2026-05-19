use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum AppMode {
    Dictate,
    Translate,
    Command,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum HistorySetting {
    Enabled,
    Disabled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub default_mode: AppMode,
    pub target_language: String,
    pub hotkey_label: String,
    pub translate_hotkey_label: String,
    pub command_hotkey_label: String,
    pub history: HistorySetting,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            default_mode: AppMode::Dictate,
            target_language: "English".to_string(),
            hotkey_label: "fn".to_string(),
            translate_hotkey_label: "Option+fn".to_string(),
            command_hotkey_label: "Shift+fn".to_string(),
            history: HistorySetting::Enabled,
        }
    }
}
