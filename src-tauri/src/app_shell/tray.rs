use tauri::menu::{CheckMenuItemBuilder, MenuBuilder, MenuItemBuilder, SubmenuBuilder};
use tauri::{Emitter, Manager};

use crate::audio;
use crate::pipeline::PipelineStatus;
use crate::settings::{self, AppSettings};

use super::AppState;

pub fn tray_tooltip(status: PipelineStatus) -> &'static str {
    match status {
        PipelineStatus::Idle => "Vowel — Ready",
        PipelineStatus::Recording => "Vowel — Recording…",
        PipelineStatus::Transcribing => "Vowel — Transcribing…",
        PipelineStatus::Transforming => "Vowel — Transforming…",
        PipelineStatus::Pasting => "Vowel — Pasting…",
        PipelineStatus::Error => "Vowel — Error",
    }
}

pub fn update_tray_status(app: &tauri::AppHandle, status: PipelineStatus) {
    if let Some(tray) = app.tray_by_id("vowel-tray") {
        let _ = tray.set_tooltip(Some(tray_tooltip(status)));
    }
}

pub fn build_tray_menu(
    app: &tauri::AppHandle,
    settings: &AppSettings,
) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
    let open = MenuItemBuilder::with_id("open", "Settings...").build(app)?;
    let quit = MenuItemBuilder::with_id("quit", "Quit Vowel").build(app)?;
    let version = MenuItemBuilder::with_id("version", "Version 0.1.0")
        .enabled(false)
        .build(app)?;

    let mut microphone_menu = SubmenuBuilder::with_id(app, "microphone", "Select microphone");
    let auto_label = audio::default_input_device_name()
        .map(|name| format!("Auto-detect ({})", name))
        .unwrap_or_else(|| "Auto-detect".to_string());
    let auto = CheckMenuItemBuilder::with_id("microphone:auto", auto_label)
        .checked(settings.microphone_device_name.is_none())
        .build(app)?;
    microphone_menu = microphone_menu.item(&auto);

    match audio::input_devices() {
        Ok(devices) if !devices.is_empty() => {
            for (index, device) in devices.iter().enumerate() {
                let id = format!("microphone:device:{}", index);
                let item = CheckMenuItemBuilder::with_id(id, &device.name)
                    .checked(settings.microphone_device_name.as_deref() == Some(&device.name))
                    .build(app)?;
                microphone_menu = microphone_menu.item(&item);
            }
        }
        _ => {
            let item = MenuItemBuilder::with_id("microphone:none", "No microphones found")
                .enabled(false)
                .build(app)?;
            microphone_menu = microphone_menu.item(&item);
        }
    }

    let microphone_menu = microphone_menu.build()?;

    MenuBuilder::new(app)
        .item(&open)
        .separator()
        .item(&microphone_menu)
        .separator()
        .item(&version)
        .separator()
        .item(&quit)
        .build()
}

pub fn refresh_tray_menu(app: &tauri::AppHandle) {
    let state = app.state::<AppState>();
    let settings = match state.settings.lock() {
        Ok(settings) => settings.clone(),
        Err(_) => return,
    };

    if let (Some(tray), Ok(menu)) = (app.tray_by_id("vowel-tray"), build_tray_menu(app, &settings)) {
        let _ = tray.set_menu(Some(menu));
    }
}

pub fn set_microphone_device(
    app: &tauri::AppHandle,
    device_name: Option<String>,
) -> Result<(), String> {
    let state = app.state::<AppState>();
    let mut settings = state.settings.lock().map_err(|_| "settings lock")?.clone();
    settings.microphone_device_name = device_name;
    settings::persist_settings(&state.settings_dir, &settings)?;
    let mut current = state.settings.lock().map_err(|_| "settings lock")?;
    *current = settings;
    drop(current);
    refresh_tray_menu(app);
    if let Ok(settings) = app.state::<AppState>().settings.lock() {
        let _ = app.emit("settings-updated", settings.clone());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tray_tooltip_all_statuses() {
        assert_eq!(tray_tooltip(PipelineStatus::Idle), "Vowel — Ready");
        assert_eq!(tray_tooltip(PipelineStatus::Recording), "Vowel — Recording…");
        assert_eq!(
            tray_tooltip(PipelineStatus::Transcribing),
            "Vowel — Transcribing…"
        );
        assert_eq!(
            tray_tooltip(PipelineStatus::Transforming),
            "Vowel — Transforming…"
        );
        assert_eq!(tray_tooltip(PipelineStatus::Pasting), "Vowel — Pasting…");
        assert_eq!(tray_tooltip(PipelineStatus::Error), "Vowel — Error");
    }
}
