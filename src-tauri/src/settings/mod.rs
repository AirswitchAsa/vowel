use serde::{Deserialize, Serialize};
use std::path::PathBuf;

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
    pub microphone_device_name: Option<String>,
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
            microphone_device_name: None,
            history: HistorySetting::Enabled,
        }
    }
}

fn settings_path(app_data_dir: &PathBuf) -> PathBuf {
    app_data_dir.join("settings.json")
}

pub fn load_settings(app_data_dir: &PathBuf) -> Result<AppSettings, String> {
    let path = settings_path(app_data_dir);
    if !path.exists() {
        let defaults = AppSettings::default();
        save_settings_to_path(&path, &defaults)?;
        return Ok(defaults);
    }

    let contents =
        std::fs::read_to_string(&path).map_err(|e| format!("Failed to read settings: {}", e))?;
    serde_json::from_str(&contents).map_err(|e| format!("Failed to parse settings: {}", e))
}

pub fn persist_settings(app_data_dir: &PathBuf, settings: &AppSettings) -> Result<(), String> {
    let path = settings_path(app_data_dir);
    save_settings_to_path(&path, settings)
}

fn save_settings_to_path(path: &PathBuf, settings: &AppSettings) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create settings directory: {}", e))?;
    }
    let json = serde_json::to_string_pretty(settings)
        .map_err(|e| format!("Failed to serialize settings: {}", e))?;

    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, &json).map_err(|e| format!("Failed to write settings: {}", e))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("Failed to finalize settings: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_settings_dir() -> PathBuf {
        std::env::temp_dir().join("vowel_test_settings")
    }

    fn cleanup(dir: &PathBuf) {
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn round_trip_defaults() {
        let dir = temp_settings_dir().join("roundtrip");
        cleanup(&dir);

        let defaults = AppSettings::default();
        persist_settings(&dir, &defaults).expect("persist");
        let loaded = load_settings(&dir).expect("load");
        assert_eq!(loaded.default_mode, defaults.default_mode);
        assert_eq!(loaded.target_language, defaults.target_language);
        assert_eq!(loaded.hotkey_label, defaults.hotkey_label);
        assert_eq!(
            loaded.translate_hotkey_label,
            defaults.translate_hotkey_label
        );
        assert_eq!(loaded.command_hotkey_label, defaults.command_hotkey_label);
        assert_eq!(
            loaded.microphone_device_name,
            defaults.microphone_device_name
        );
        assert_eq!(loaded.history, defaults.history);

        cleanup(&dir);
    }

    #[test]
    fn load_creates_file_with_defaults_when_missing() {
        let dir = temp_settings_dir().join("missing");
        cleanup(&dir);

        let loaded = load_settings(&dir).expect("load");
        assert_eq!(loaded.default_mode, AppMode::Dictate);
        let path = settings_path(&dir);
        assert!(path.exists());

        cleanup(&dir);
    }

    #[test]
    fn modified_settings_persist_and_reload() {
        let dir = temp_settings_dir().join("modified");
        cleanup(&dir);

        let mut settings = AppSettings::default();
        settings.default_mode = AppMode::Translate;
        settings.target_language = "Spanish".to_string();
        settings.hotkey_label = "Command+Space".to_string();
        persist_settings(&dir, &settings).expect("persist");

        let loaded = load_settings(&dir).expect("load");
        assert_eq!(loaded.default_mode, AppMode::Translate);
        assert_eq!(loaded.target_language, "Spanish");
        assert_eq!(loaded.hotkey_label, "Command+Space");

        cleanup(&dir);
    }

    #[test]
    fn serde_deserializes_camel_case() {
        let json = r#"{
            "defaultMode": "command",
            "targetLanguage": "French",
            "hotkeyLabel": "Option+Space",
            "translateHotkeyLabel": "Option+fn",
            "commandHotkeyLabel": "Shift+fn",
            "microphoneDeviceName": null,
            "history": "disabled"
        }"#;
        let settings: AppSettings = serde_json::from_str(json).expect("deserialize");
        assert_eq!(settings.default_mode, AppMode::Command);
        assert_eq!(settings.target_language, "French");
        assert_eq!(settings.hotkey_label, "Option+Space");
        assert_eq!(settings.microphone_device_name, None);
        assert_eq!(settings.history, HistorySetting::Disabled);
    }

    #[test]
    fn serde_allows_missing_microphone_device_name() {
        let json = r#"{
            "defaultMode": "dictate",
            "targetLanguage": "English",
            "hotkeyLabel": "fn",
            "translateHotkeyLabel": "Option+fn",
            "commandHotkeyLabel": "Shift+fn",
            "history": "enabled"
        }"#;
        let settings: AppSettings = serde_json::from_str(json).expect("deserialize");
        assert_eq!(settings.microphone_device_name, None);
    }

    #[test]
    fn settings_default_values() {
        let s = AppSettings::default();
        assert_eq!(s.default_mode, AppMode::Dictate);
        assert_eq!(s.target_language, "English");
        assert_eq!(s.hotkey_label, "fn");
        assert_eq!(s.translate_hotkey_label, "Option+fn");
        assert_eq!(s.command_hotkey_label, "Shift+fn");
        assert_eq!(s.microphone_device_name, None);
        assert_eq!(s.history, HistorySetting::Enabled);
    }
}
