pub mod machine;
pub mod modifier_capture;

use std::time::Instant;

use tauri::Manager;
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

use crate::app_shell::{tracing_or_print, AppState};
use crate::pipeline;
use crate::settings::AppMode;

use machine::{HotkeyAction, HotkeyEvent};

pub fn parse_shortcut_label(label: &str) -> Option<Shortcut> {
    let parts: Vec<&str> = label.split('+').map(|s| s.trim()).collect();
    if parts.is_empty() {
        return None;
    }

    let mut modifiers = Modifiers::empty();
    let mut key_part: Option<&str> = None;

    for part in &parts {
        match part.to_lowercase().as_str() {
            "command" | "cmd" | "meta" => modifiers |= Modifiers::META,
            "option" | "alt" => modifiers |= Modifiers::ALT,
            "control" | "ctrl" => modifiers |= Modifiers::CONTROL,
            "shift" => modifiers |= Modifiers::SHIFT,
            "fn" | "function" => modifiers |= Modifiers::FN,
            _ => {
                if key_part.is_some() {
                    return None;
                }
                key_part = Some(part);
            }
        }
    }

    let code = match key_part {
        Some(key) => match_key(key)?,
        // A modifier-only label (e.g. `fn`) cannot be a global shortcut; it is
        // served by the modifier event tap in `modifier_capture` instead.
        None => return None,
    };

    Some(Shortcut::new(Some(modifiers), code))
}

fn match_key(key: &str) -> Option<Code> {
    match key.to_lowercase().as_str() {
        "space" => Some(Code::Space),
        "escape" | "esc" => Some(Code::Escape),
        "enter" | "return" => Some(Code::Enter),
        "tab" => Some(Code::Tab),
        "backspace" | "delete" => Some(Code::Backspace),
        "up" => Some(Code::ArrowUp),
        "down" => Some(Code::ArrowDown),
        "left" => Some(Code::ArrowLeft),
        "right" => Some(Code::ArrowRight),
        "home" => Some(Code::Home),
        "end" => Some(Code::End),
        "pageup" => Some(Code::PageUp),
        "pagedown" => Some(Code::PageDown),
        "capslock" => Some(Code::CapsLock),
        "f1" => Some(Code::F1),
        "f2" => Some(Code::F2),
        "f3" => Some(Code::F3),
        "f4" => Some(Code::F4),
        "f5" => Some(Code::F5),
        "f6" => Some(Code::F6),
        "f7" => Some(Code::F7),
        "f8" => Some(Code::F8),
        "f9" => Some(Code::F9),
        "f10" => Some(Code::F10),
        "f11" => Some(Code::F11),
        "f12" => Some(Code::F12),
        "f13" => Some(Code::F13),
        "f14" => Some(Code::F14),
        "f15" => Some(Code::F15),
        "f16" => Some(Code::F16),
        "f17" => Some(Code::F17),
        "f18" => Some(Code::F18),
        "f19" => Some(Code::F19),
        "f20" => Some(Code::F20),
        "equals" | "=" => Some(Code::Equal),
        "minus" | "-" => Some(Code::Minus),
        "period" | "." => Some(Code::Period),
        "comma" | "," => Some(Code::Comma),
        "slash" | "/" => Some(Code::Slash),
        "backslash" | "\\" => Some(Code::Backslash),
        "semicolon" | ";" => Some(Code::Semicolon),
        "quote" | "'" => Some(Code::Quote),
        "bracketleft" | "[" => Some(Code::BracketLeft),
        "bracketright" | "]" => Some(Code::BracketRight),
        s if s.len() == 1 => {
            let ch = s.chars().next().unwrap();
            if ch.is_ascii_alphabetic() {
                let idx = (ch.to_ascii_uppercase() as u8).wrapping_sub(b'A');
                Some(match idx {
                    0 => Code::KeyA,
                    1 => Code::KeyB,
                    2 => Code::KeyC,
                    3 => Code::KeyD,
                    4 => Code::KeyE,
                    5 => Code::KeyF,
                    6 => Code::KeyG,
                    7 => Code::KeyH,
                    8 => Code::KeyI,
                    9 => Code::KeyJ,
                    10 => Code::KeyK,
                    11 => Code::KeyL,
                    12 => Code::KeyM,
                    13 => Code::KeyN,
                    14 => Code::KeyO,
                    15 => Code::KeyP,
                    16 => Code::KeyQ,
                    17 => Code::KeyR,
                    18 => Code::KeyS,
                    19 => Code::KeyT,
                    20 => Code::KeyU,
                    21 => Code::KeyV,
                    22 => Code::KeyW,
                    23 => Code::KeyX,
                    24 => Code::KeyY,
                    25 => Code::KeyZ,
                    _ => return None,
                })
            } else if ch.is_ascii_digit() {
                Some(match ch {
                    '0' => Code::Digit0,
                    '1' => Code::Digit1,
                    '2' => Code::Digit2,
                    '3' => Code::Digit3,
                    '4' => Code::Digit4,
                    '5' => Code::Digit5,
                    '6' => Code::Digit6,
                    '7' => Code::Digit7,
                    '8' => Code::Digit8,
                    '9' => Code::Digit9,
                    _ => return None,
                })
            } else {
                None
            }
        }
        _ => None,
    }
}

pub fn register_hotkey(app: &tauri::AppHandle, label: &str, mode: AppMode) -> bool {
    let shortcut = match parse_shortcut_label(label) {
        Some(s) => s,
        None => {
            tracing_or_print(&format!(
                "Could not parse {:?} shortcut label: {}",
                mode, label
            ));
            return false;
        }
    };

    let sh = app.global_shortcut();
    match sh.on_shortcut(shortcut, move |app, _sc, event| {
        let hotkey_event = match event.state() {
            ShortcutState::Pressed => HotkeyEvent::KeyDown,
            ShortcutState::Released => HotkeyEvent::KeyUp,
        };
        handle_hotkey_event(app, mode, hotkey_event);
    }) {
        Ok(_) => {
            tracing_or_print(&format!("Registered {:?} shortcut: {}", mode, label));
            true
        }
        Err(e) => {
            tracing_or_print(&format!(
                "Failed to register {:?} shortcut '{}': {}",
                mode, label, e
            ));
            false
        }
    }
}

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

/// Re-register all three mode hotkeys from current settings. Returns the names
/// of the hotkeys that registered successfully.
pub fn register_all(app: &tauri::AppHandle) -> Result<Vec<String>, String> {
    let settings = app
        .state::<AppState>()
        .settings
        .lock()
        .map_err(|_| "settings lock")?
        .clone();

    let shortcuts = [
        (&settings.hotkey_label, AppMode::Dictate, "dictate"),
        (
            &settings.translate_hotkey_label,
            AppMode::Translate,
            "translate",
        ),
        (&settings.command_hotkey_label, AppMode::Command, "command"),
    ];

    let sh = app.global_shortcut();
    let _ = sh.unregister_all();

    let mut registered = Vec::new();
    let mut needs_event_tap = false;
    for (label, mode, name) in shortcuts {
        if modifier_capture::parse_modifier_combo(label).is_some() {
            // Modifier-only hotkey: served by the event tap, which reads settings
            // live and needs no per-label registration.
            needs_event_tap = true;
            registered.push(name.to_string());
        } else if register_hotkey(app, label, mode) {
            registered.push(name.to_string());
        }
    }

    // Arm (or re-arm) the native event tap whenever a modifier-only hotkey is
    // bound. Idempotent, and retried here so granting Input Monitoring and then
    // re-applying settings brings the tap up without an app restart.
    if needs_event_tap {
        modifier_capture::ensure_running(app);
    }

    Ok(registered)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_single_char_key() {
        let s = parse_shortcut_label("A").unwrap();
        assert_eq!(s.mods, Modifiers::empty());
        assert_eq!(s.key, Code::KeyA);
    }

    #[test]
    fn parse_command_plus_key() {
        let s = parse_shortcut_label("Command+A").unwrap();
        assert_eq!(s.mods, Modifiers::SUPER);
        assert_eq!(s.key, Code::KeyA);
    }

    #[test]
    fn parse_shift_option_plus_key() {
        let s = parse_shortcut_label("Shift+Option+K").unwrap();
        assert!(s.mods.contains(Modifiers::SHIFT));
        assert!(s.mods.contains(Modifiers::ALT));
        assert_eq!(s.key, Code::KeyK);
    }

    #[test]
    fn parse_modifier_only_label_is_none() {
        // Modifier-only labels cannot be global shortcuts; the modifier event
        // tap handles them, so `parse_shortcut_label` rejects them.
        assert!(parse_shortcut_label("fn").is_none());
        assert!(parse_shortcut_label("Option+fn").is_none());
        assert!(parse_shortcut_label("Control+Shift+fn").is_none());
        assert!(parse_shortcut_label("Command").is_none());
    }

    #[test]
    fn parse_space_key() {
        let s = parse_shortcut_label("Space").unwrap();
        assert_eq!(s.mods, Modifiers::empty());
        assert_eq!(s.key, Code::Space);
    }

    #[test]
    fn parse_command_space() {
        let s = parse_shortcut_label("Command+Space").unwrap();
        assert_eq!(s.mods, Modifiers::SUPER);
        assert_eq!(s.key, Code::Space);
    }

    #[test]
    fn parse_single_digit() {
        let s = parse_shortcut_label("1").unwrap();
        assert_eq!(s.key, Code::Digit1);
    }

    #[test]
    fn parse_f_keys() {
        let s = parse_shortcut_label("F5").unwrap();
        assert_eq!(s.key, Code::F5);
    }

    #[test]
    fn parse_named_keys() {
        assert_eq!(parse_shortcut_label("Escape").unwrap().key, Code::Escape);
        assert_eq!(parse_shortcut_label("Enter").unwrap().key, Code::Enter);
        assert_eq!(parse_shortcut_label("Tab").unwrap().key, Code::Tab);
        assert_eq!(
            parse_shortcut_label("Backspace").unwrap().key,
            Code::Backspace
        );
    }

    #[test]
    fn parse_arrow_keys() {
        assert_eq!(parse_shortcut_label("Up").unwrap().key, Code::ArrowUp);
        assert_eq!(parse_shortcut_label("Down").unwrap().key, Code::ArrowDown);
        assert_eq!(parse_shortcut_label("Left").unwrap().key, Code::ArrowLeft);
        assert_eq!(parse_shortcut_label("Right").unwrap().key, Code::ArrowRight);
    }

    #[test]
    fn parse_special_chars() {
        assert_eq!(parse_shortcut_label(".").unwrap().key, Code::Period);
        assert_eq!(parse_shortcut_label(",").unwrap().key, Code::Comma);
        assert_eq!(parse_shortcut_label("/").unwrap().key, Code::Slash);
        assert_eq!(parse_shortcut_label(";").unwrap().key, Code::Semicolon);
    }

    #[test]
    fn parse_command_special_char() {
        let s = parse_shortcut_label("Command+.").unwrap();
        assert_eq!(s.mods, Modifiers::SUPER);
        assert_eq!(s.key, Code::Period);
    }

    #[test]
    fn parse_with_extra_spaces() {
        let s = parse_shortcut_label(" Command + Option + K ").unwrap();
        assert!(s.mods.contains(Modifiers::SUPER));
        assert!(s.mods.contains(Modifiers::ALT));
        assert_eq!(s.key, Code::KeyK);
    }

    #[test]
    fn parse_empty_string_is_none() {
        assert!(parse_shortcut_label("").is_none());
    }

    #[test]
    fn parse_multiple_keys_is_none() {
        assert!(parse_shortcut_label("A+B").is_none());
    }

    #[test]
    fn parse_all_f_keys() {
        for i in 1..=20 {
            let label = format!("F{}", i);
            let result = parse_shortcut_label(&label);
            assert!(result.is_some(), "F{} should parse", i);
        }
    }

    #[test]
    fn parse_all_single_letters() {
        for ch in 'A'..='Z' {
            let label = ch.to_string();
            let result = parse_shortcut_label(&label);
            assert!(result.is_some(), "{} should parse", ch);
        }
    }

    #[test]
    fn parse_all_digits() {
        for ch in '0'..='9' {
            let label = ch.to_string();
            let result = parse_shortcut_label(&label);
            assert!(result.is_some(), "{} should parse", ch);
        }
    }
}
