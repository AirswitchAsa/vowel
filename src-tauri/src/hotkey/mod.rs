pub mod event_tap;
pub mod machine;

use std::time::Instant;

use tauri::Manager;

use crate::app_shell::AppState;
use crate::pipeline;
use crate::settings::AppMode;

use machine::{HotkeyAction, HotkeyEvent};

/// Feed a raw key transition through this hotkey's hybrid hold/toggle machine
/// and dispatch the resulting action.
pub fn handle_hotkey_event(app: &tauri::AppHandle, mode: AppMode, event: HotkeyEvent) {
    let action = {
        let state = app.state::<AppState>();
        let mut machines = match state.hotkey_machines.lock() {
            Ok(machines) => machines,
            Err(_) => return,
        };
        machines
            .entry(mode)
            .or_default()
            .on_event(event, Instant::now())
    };

    match action {
        HotkeyAction::None => {}
        HotkeyAction::StartRecording => pipeline::start_dictation_for_mode(app, mode),
        HotkeyAction::StopAndProcess => pipeline::submit_active_recording(app, mode),
    }
}

/// Force a hotkey's machine back to idle. Called by the max-duration watchdog
/// so a missed key-up cannot wedge the machine.
pub fn reset_machine(app: &tauri::AppHandle, mode: AppMode) {
    let state = app.state::<AppState>();
    let mut machines = match state.hotkey_machines.lock() {
        Ok(machines) => machines,
        Err(_) => return,
    };
    machines.entry(mode).or_default().reset();
}

/// Validate the three mode hotkeys against current settings.
///
/// Every hotkey is detected by the always-on [`event_tap`], which reads the
/// settings live, so there is no per-shortcut OS registration to perform here.
/// This simply reports which mode labels parse into a usable hotkey, so the
/// frontend can flag a label it could not bind.
pub fn register_all(app: &tauri::AppHandle) -> Result<Vec<String>, String> {
    let settings = app
        .state::<AppState>()
        .settings
        .lock()
        .map_err(|_| "settings lock")?
        .clone();

    let shortcuts = [
        (&settings.hotkey_label, "dictate"),
        (&settings.translate_hotkey_label, "translate"),
        (&settings.command_hotkey_label, "command"),
    ];

    let registered = shortcuts
        .into_iter()
        .filter(|(label, _)| event_tap::parse_hotkey_target(label).is_some())
        .map(|(_, name)| name.to_string())
        .collect();

    Ok(registered)
}
