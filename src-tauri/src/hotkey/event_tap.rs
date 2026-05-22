//! Native keyboard capture for every Vowel hotkey.
//!
//! Both kinds of hotkey — modifier-only combos like `fn` and keyed combos like
//! `Command+Shift+D` — are detected here, by observing the macOS keyboard event
//! stream directly through a `CGEventTap`.
//!
//! This deliberately replaces `tauri-plugin-global-shortcut`. That plugin's
//! Carbon `RegisterEventHotKey` silently fails when another running app already
//! owns the same combo, leaving a shortcut that never fires, and it cannot
//! register a modifier-only combo at all. A listen-only event tap, by contrast,
//! observes every key regardless of what else is registered, so one mechanism
//! serves both kinds of hotkey reliably.
//!
//! The tap is listen-only — it observes keys, never suppresses them — so it
//! needs only the Input Monitoring permission, not Accessibility.
//!
//! The parsing and transition logic is OS-independent and unit-tested; only the
//! event tap itself is macOS-specific.

use std::collections::HashMap;

use crate::settings::AppMode;

use super::machine::HotkeyEvent;

pub const MOD_META: u8 = 1 << 0;
pub const MOD_ALT: u8 = 1 << 1;
pub const MOD_CTRL: u8 = 1 << 2;
pub const MOD_SHIFT: u8 = 1 << 3;
pub const MOD_FN: u8 = 1 << 4;

/// A parsed hotkey.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyTarget {
    /// Modifier-only, e.g. `fn` or `Option+fn`. Fires on an exact modifier
    /// match, observed through `FlagsChanged` events.
    Modifiers(u8),
    /// A regular key with zero or more modifiers, e.g. `Command+Shift+D`,
    /// observed through `KeyDown` / `KeyUp` events.
    Keyed { modifiers: u8, keycode: u16 },
}

/// Parse any hotkey label into a [`HotkeyTarget`].
///
/// A modifier-only label resolves first; only a label that also carries a
/// regular key becomes [`HotkeyTarget::Keyed`].
pub fn parse_hotkey_target(label: &str) -> Option<HotkeyTarget> {
    if let Some(bits) = parse_modifier_combo(label) {
        return Some(HotkeyTarget::Modifiers(bits));
    }
    parse_keyed_combo(label).map(|(modifiers, keycode)| HotkeyTarget::Keyed { modifiers, keycode })
}

/// Parse a shortcut label composed *only* of modifier keys.
///
/// Returns the modifier bitset, or `None` when the label is empty, contains an
/// unknown token, or contains a regular key.
pub fn parse_modifier_combo(label: &str) -> Option<u8> {
    let parts: Vec<&str> = label
        .split('+')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    if parts.is_empty() {
        return None;
    }
    let mut bits = 0u8;
    for part in parts {
        bits |= match part.to_lowercase().as_str() {
            "command" | "cmd" | "meta" | "super" => MOD_META,
            "option" | "alt" => MOD_ALT,
            "control" | "ctrl" => MOD_CTRL,
            "shift" => MOD_SHIFT,
            "fn" | "function" => MOD_FN,
            _ => return None,
        };
    }
    Some(bits)
}

/// Parse a label that carries exactly one regular key, optionally with
/// modifiers — e.g. `Command+Shift+D`, `F5`, `Space`.
///
/// Returns `(modifiers, keycode)`, or `None` for a modifier-only label, an
/// empty label, an unknown key, or more than one regular key.
pub fn parse_keyed_combo(label: &str) -> Option<(u8, u16)> {
    let parts: Vec<&str> = label
        .split('+')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    if parts.is_empty() {
        return None;
    }
    let mut modifiers = 0u8;
    let mut keycode: Option<u16> = None;
    for part in parts {
        match part.to_lowercase().as_str() {
            "command" | "cmd" | "meta" | "super" => modifiers |= MOD_META,
            "option" | "alt" => modifiers |= MOD_ALT,
            "control" | "ctrl" => modifiers |= MOD_CTRL,
            "shift" => modifiers |= MOD_SHIFT,
            "fn" | "function" => modifiers |= MOD_FN,
            other => {
                if keycode.is_some() {
                    return None;
                }
                keycode = Some(virtual_keycode(other)?);
            }
        }
    }
    keycode.map(|kc| (modifiers, kc))
}

/// Map a key token (the non-modifier part of a label) to its macOS virtual
/// keycode. Tokens match the labels the frontend shortcut recorder produces.
fn virtual_keycode(key: &str) -> Option<u16> {
    Some(match key.to_lowercase().as_str() {
        "a" => 0x00,
        "s" => 0x01,
        "d" => 0x02,
        "f" => 0x03,
        "h" => 0x04,
        "g" => 0x05,
        "z" => 0x06,
        "x" => 0x07,
        "c" => 0x08,
        "v" => 0x09,
        "b" => 0x0B,
        "q" => 0x0C,
        "w" => 0x0D,
        "e" => 0x0E,
        "r" => 0x0F,
        "y" => 0x10,
        "t" => 0x11,
        "o" => 0x1F,
        "u" => 0x20,
        "i" => 0x22,
        "p" => 0x23,
        "l" => 0x25,
        "j" => 0x26,
        "k" => 0x28,
        "n" => 0x2D,
        "m" => 0x2E,
        "1" => 0x12,
        "2" => 0x13,
        "3" => 0x14,
        "4" => 0x15,
        "5" => 0x17,
        "6" => 0x16,
        "7" => 0x1A,
        "8" => 0x1C,
        "9" => 0x19,
        "0" => 0x1D,
        "equals" | "=" => 0x18,
        "minus" | "-" => 0x1B,
        "bracketright" | "]" => 0x1E,
        "bracketleft" | "[" => 0x21,
        "quote" | "'" => 0x27,
        "semicolon" | ";" => 0x29,
        "backslash" | "\\" => 0x2A,
        "comma" | "," => 0x2B,
        "slash" | "/" => 0x2C,
        "period" | "." => 0x2F,
        "grave" | "`" => 0x32,
        "space" => 0x31,
        "enter" | "return" => 0x24,
        "tab" => 0x30,
        "backspace" | "delete" => 0x33,
        "escape" | "esc" => 0x35,
        "capslock" => 0x39,
        "up" => 0x7E,
        "down" => 0x7D,
        "left" => 0x7B,
        "right" => 0x7C,
        "home" => 0x73,
        "end" => 0x77,
        "pageup" => 0x74,
        "pagedown" => 0x79,
        "f1" => 0x7A,
        "f2" => 0x78,
        "f3" => 0x63,
        "f4" => 0x76,
        "f5" => 0x60,
        "f6" => 0x61,
        "f7" => 0x62,
        "f8" => 0x64,
        "f9" => 0x65,
        "f10" => 0x6D,
        "f11" => 0x67,
        "f12" => 0x6F,
        "f13" => 0x69,
        "f14" => 0x6B,
        "f15" => 0x71,
        "f16" => 0x6A,
        "f17" => 0x40,
        "f18" => 0x4F,
        "f19" => 0x50,
        "f20" => 0x5A,
        _ => return None,
    })
}

/// Tracks which hotkeys are currently satisfied and turns raw keyboard events
/// into per-hotkey key-down / key-up transitions.
#[derive(Default)]
pub struct HotkeyTracker {
    targets: Vec<(AppMode, HotkeyTarget)>,
    satisfied: HashMap<AppMode, bool>,
}

impl HotkeyTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn targets(&self) -> &[(AppMode, HotkeyTarget)] {
        &self.targets
    }

    /// Replace the watched hotkeys. Clears satisfied state so a rebind cannot
    /// emit a spurious transition.
    pub fn set_targets(&mut self, targets: Vec<(AppMode, HotkeyTarget)>) {
        self.targets = targets;
        self.satisfied.clear();
    }

    /// Feed the currently-held modifier bitset, observed from a `FlagsChanged`
    /// event. Drives modifier-only targets; a target fires only on an exact
    /// match, so `fn` and `Option+fn` never trigger at the same time.
    pub fn update_modifiers(&mut self, current: u8) -> Vec<(AppMode, HotkeyEvent)> {
        let mut events = Vec::new();
        for &(mode, target) in &self.targets {
            let HotkeyTarget::Modifiers(mask) = target else {
                continue;
            };
            let now = mask != 0 && current == mask;
            let prev = self.satisfied.get(&mode).copied().unwrap_or(false);
            if now != prev {
                self.satisfied.insert(mode, now);
                events.push((
                    mode,
                    if now {
                        HotkeyEvent::KeyDown
                    } else {
                        HotkeyEvent::KeyUp
                    },
                ));
            }
        }
        events
    }

    /// Feed a key-down: a physical keycode plus the modifiers held with it.
    /// Drives keyed targets; OS auto-repeat is de-duplicated by the satisfied
    /// flag, so a held key fires `KeyDown` exactly once.
    pub fn key_down(&mut self, keycode: u16, current_mods: u8) -> Vec<(AppMode, HotkeyEvent)> {
        let mut events = Vec::new();
        for &(mode, target) in &self.targets {
            let HotkeyTarget::Keyed {
                modifiers,
                keycode: target_kc,
            } = target
            else {
                continue;
            };
            let already = self.satisfied.get(&mode).copied().unwrap_or(false);
            if target_kc == keycode && modifiers == current_mods && !already {
                self.satisfied.insert(mode, true);
                events.push((mode, HotkeyEvent::KeyDown));
            }
        }
        events
    }

    /// Feed a key-up for a physical keycode. Releases any keyed target bound to
    /// that key, regardless of which modifiers are still held — the user may
    /// release a modifier before the key.
    pub fn key_up(&mut self, keycode: u16) -> Vec<(AppMode, HotkeyEvent)> {
        let mut events = Vec::new();
        for &(mode, target) in &self.targets {
            let HotkeyTarget::Keyed {
                keycode: target_kc,
                ..
            } = target
            else {
                continue;
            };
            let satisfied = self.satisfied.get(&mode).copied().unwrap_or(false);
            if target_kc == keycode && satisfied {
                self.satisfied.insert(mode, false);
                events.push((mode, HotkeyEvent::KeyUp));
            }
        }
        events
    }
}

/// Resolve the hotkeys to watch from current settings.
#[cfg(target_os = "macos")]
fn current_targets(app: &tauri::AppHandle) -> Vec<(AppMode, HotkeyTarget)> {
    use tauri::Manager;

    let state = app.state::<crate::app_shell::AppState>();
    let settings = match state.settings.lock() {
        Ok(s) => s.clone(),
        Err(_) => return Vec::new(),
    };
    [
        (&settings.hotkey_label, AppMode::Dictate),
        (&settings.translate_hotkey_label, AppMode::Translate),
        (&settings.command_hotkey_label, AppMode::Command),
    ]
    .into_iter()
    .filter_map(|(label, mode)| parse_hotkey_target(label).map(|t| (mode, t)))
    .collect()
}

/// How long to wait before retrying event-tap creation after a failure.
#[cfg(target_os = "macos")]
const TAP_RETRY_INTERVAL: std::time::Duration = std::time::Duration::from_secs(3);

/// Start the keyboard event tap on a background thread. macOS only; a no-op
/// elsewhere.
///
/// The tap needs Input Monitoring permission, which may not be granted when the
/// app first launches. Creation is retried on a fixed interval so granting the
/// permission later starts the hotkeys working without an app restart.
pub fn spawn(app: tauri::AppHandle) {
    #[cfg(target_os = "macos")]
    std::thread::spawn(move || loop {
        match macos::run_tap(app.clone()) {
            // The run loop only returns if it is stopped; nothing left to do.
            Ok(()) => break,
            Err(e) => {
                crate::app_shell::tracing_or_print(&format!(
                    "Keyboard hotkey capture unavailable, retrying in {}s: {e}",
                    TAP_RETRY_INTERVAL.as_secs()
                ));
                std::thread::sleep(TAP_RETRY_INTERVAL);
            }
        }
    });
    #[cfg(not(target_os = "macos"))]
    let _ = app;
}

#[cfg(target_os = "macos")]
mod macos {
    use std::cell::RefCell;
    use std::rc::Rc;

    use core_foundation::base::TCFType;
    use core_foundation::mach_port::{CFMachPort, CFMachPortRef};
    use core_foundation::runloop::{kCFRunLoopCommonModes, CFRunLoop};
    use core_graphics::event::{
        CGEventFlags, CGEventTap, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement,
        CGEventType, EventField,
    };

    use super::{current_targets, HotkeyTracker, MOD_ALT, MOD_CTRL, MOD_FN, MOD_META, MOD_SHIFT};

    extern "C" {
        fn CGEventTapEnable(tap: CFMachPortRef, enable: bool);
    }

    fn modifier_bits(flags: CGEventFlags) -> u8 {
        let mut bits = 0u8;
        if flags.contains(CGEventFlags::CGEventFlagCommand) {
            bits |= MOD_META;
        }
        if flags.contains(CGEventFlags::CGEventFlagAlternate) {
            bits |= MOD_ALT;
        }
        if flags.contains(CGEventFlags::CGEventFlagControl) {
            bits |= MOD_CTRL;
        }
        if flags.contains(CGEventFlags::CGEventFlagShift) {
            bits |= MOD_SHIFT;
        }
        if flags.contains(CGEventFlags::CGEventFlagSecondaryFn) {
            bits |= MOD_FN;
        }
        bits
    }

    /// Create the event tap and drive its run loop. Blocks until the run loop
    /// stops, so callers run it on a dedicated thread.
    pub fn run_tap(app: tauri::AppHandle) -> Result<(), String> {
        let tracker = RefCell::new(HotkeyTracker::new());
        let port_cell: Rc<RefCell<Option<CFMachPort>>> = Rc::new(RefCell::new(None));
        let cb_port = port_cell.clone();

        let tap = CGEventTap::new(
            CGEventTapLocation::Session,
            CGEventTapPlacement::HeadInsertEventTap,
            CGEventTapOptions::ListenOnly,
            vec![
                CGEventType::FlagsChanged,
                CGEventType::KeyDown,
                CGEventType::KeyUp,
            ],
            move |_proxy, event_type, event| {
                match event_type {
                    CGEventType::TapDisabledByTimeout | CGEventType::TapDisabledByUserInput => {
                        // The OS can disable a slow tap; re-arm it.
                        if let Some(port) = cb_port.borrow().as_ref() {
                            unsafe { CGEventTapEnable(port.as_concrete_TypeRef(), true) };
                        }
                    }
                    CGEventType::FlagsChanged | CGEventType::KeyDown | CGEventType::KeyUp => {
                        let mods = modifier_bits(event.get_flags());
                        let targets = current_targets(&app);
                        let events = {
                            let mut t = tracker.borrow_mut();
                            if t.targets() != targets.as_slice() {
                                t.set_targets(targets);
                            }
                            match event_type {
                                CGEventType::FlagsChanged => t.update_modifiers(mods),
                                CGEventType::KeyDown => {
                                    let kc = event.get_integer_value_field(
                                        EventField::KEYBOARD_EVENT_KEYCODE,
                                    ) as u16;
                                    t.key_down(kc, mods)
                                }
                                CGEventType::KeyUp => {
                                    let kc = event.get_integer_value_field(
                                        EventField::KEYBOARD_EVENT_KEYCODE,
                                    ) as u16;
                                    t.key_up(kc)
                                }
                                _ => Vec::new(),
                            }
                        };
                        for (mode, hk) in events {
                            crate::hotkey::handle_hotkey_event(&app, mode, hk);
                        }
                    }
                    _ => {}
                }
                None
            },
        )
        .map_err(|_| {
            "Could not create the keyboard event tap. Grant Input Monitoring access to Vowel."
                .to_string()
        })?;

        *port_cell.borrow_mut() = Some(tap.mach_port.clone());

        let source = tap
            .mach_port
            .create_runloop_source(0)
            .map_err(|_| "Could not attach the event tap to the run loop.".to_string())?;

        let run_loop = CFRunLoop::get_current();
        run_loop.add_source(&source, unsafe { kCFRunLoopCommonModes });
        tap.enable();
        crate::app_shell::tracing_or_print("Keyboard hotkey capture active.");
        CFRunLoop::run_current();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_bare_fn() {
        assert_eq!(parse_modifier_combo("fn"), Some(MOD_FN));
        assert_eq!(
            parse_hotkey_target("fn"),
            Some(HotkeyTarget::Modifiers(MOD_FN))
        );
    }

    #[test]
    fn parses_modifier_combos() {
        assert_eq!(parse_modifier_combo("Option+fn"), Some(MOD_ALT | MOD_FN));
        assert_eq!(parse_modifier_combo("Shift+fn"), Some(MOD_SHIFT | MOD_FN));
        assert_eq!(
            parse_modifier_combo(" Control + Shift "),
            Some(MOD_CTRL | MOD_SHIFT)
        );
        assert_eq!(parse_modifier_combo("Command"), Some(MOD_META));
    }

    #[test]
    fn keyed_labels_are_rejected_by_modifier_parser() {
        assert_eq!(parse_modifier_combo("Command+Space"), None);
        assert_eq!(parse_modifier_combo("A"), None);
        assert_eq!(parse_modifier_combo("F5"), None);
        assert_eq!(parse_modifier_combo(""), None);
    }

    #[test]
    fn parses_keyed_combos() {
        assert_eq!(parse_keyed_combo("D"), Some((0, 0x02)));
        assert_eq!(parse_keyed_combo("Command+D"), Some((MOD_META, 0x02)));
        assert_eq!(
            parse_keyed_combo("Command+Shift+K"),
            Some((MOD_META | MOD_SHIFT, 0x28))
        );
        assert_eq!(parse_keyed_combo("Space"), Some((0, 0x31)));
        assert_eq!(parse_keyed_combo("F5"), Some((0, 0x60)));
        assert_eq!(parse_keyed_combo("Command+/"), Some((MOD_META, 0x2C)));
        assert_eq!(parse_keyed_combo(" Option + 3 "), Some((MOD_ALT, 0x14)));
    }

    #[test]
    fn keyed_parser_rejects_modifier_only_and_invalid() {
        assert_eq!(parse_keyed_combo("fn"), None);
        assert_eq!(parse_keyed_combo("Command"), None);
        assert_eq!(parse_keyed_combo(""), None);
        assert_eq!(parse_keyed_combo("A+B"), None);
    }

    #[test]
    fn parse_hotkey_target_picks_the_right_kind() {
        assert_eq!(
            parse_hotkey_target("Option+fn"),
            Some(HotkeyTarget::Modifiers(MOD_ALT | MOD_FN))
        );
        assert_eq!(
            parse_hotkey_target("Command+Shift+D"),
            Some(HotkeyTarget::Keyed {
                modifiers: MOD_META | MOD_SHIFT,
                keycode: 0x02,
            })
        );
        assert_eq!(parse_hotkey_target(""), None);
    }

    #[test]
    fn tracker_emits_down_then_up_on_exact_modifier_match() {
        let mut tracker = HotkeyTracker::new();
        tracker.set_targets(vec![(AppMode::Dictate, HotkeyTarget::Modifiers(MOD_FN))]);

        assert_eq!(
            tracker.update_modifiers(MOD_FN),
            vec![(AppMode::Dictate, HotkeyEvent::KeyDown)]
        );
        // No transition while still held.
        assert_eq!(tracker.update_modifiers(MOD_FN), vec![]);
        assert_eq!(
            tracker.update_modifiers(0),
            vec![(AppMode::Dictate, HotkeyEvent::KeyUp)]
        );
    }

    #[test]
    fn tracker_requires_exact_modifier_match() {
        let mut tracker = HotkeyTracker::new();
        tracker.set_targets(vec![
            (AppMode::Dictate, HotkeyTarget::Modifiers(MOD_FN)),
            (
                AppMode::Translate,
                HotkeyTarget::Modifiers(MOD_ALT | MOD_FN),
            ),
        ]);

        // Holding Option+fn satisfies Translate only — never Dictate's bare fn.
        assert_eq!(
            tracker.update_modifiers(MOD_ALT | MOD_FN),
            vec![(AppMode::Translate, HotkeyEvent::KeyDown)]
        );
        // Releasing Option drops to bare fn: Translate releases, Dictate fires.
        let events = tracker.update_modifiers(MOD_FN);
        assert!(events.contains(&(AppMode::Translate, HotkeyEvent::KeyUp)));
        assert!(events.contains(&(AppMode::Dictate, HotkeyEvent::KeyDown)));
    }

    #[test]
    fn tracker_emits_keyed_down_then_up() {
        let mut tracker = HotkeyTracker::new();
        tracker.set_targets(vec![(
            AppMode::Dictate,
            HotkeyTarget::Keyed {
                modifiers: MOD_META,
                keycode: 0x02,
            },
        )]);

        assert_eq!(
            tracker.key_down(0x02, MOD_META),
            vec![(AppMode::Dictate, HotkeyEvent::KeyDown)]
        );
        // OS auto-repeat: same key-down again, no second transition.
        assert_eq!(tracker.key_down(0x02, MOD_META), vec![]);
        assert_eq!(
            tracker.key_up(0x02),
            vec![(AppMode::Dictate, HotkeyEvent::KeyUp)]
        );
    }

    #[test]
    fn keyed_target_ignores_wrong_modifiers() {
        let mut tracker = HotkeyTracker::new();
        tracker.set_targets(vec![(
            AppMode::Dictate,
            HotkeyTarget::Keyed {
                modifiers: MOD_META,
                keycode: 0x02,
            },
        )]);

        // Bare D, or D with the wrong modifier, must not fire Command+D.
        assert_eq!(tracker.key_down(0x02, 0), vec![]);
        assert_eq!(tracker.key_down(0x02, MOD_SHIFT), vec![]);
        // The correct combo still fires.
        assert_eq!(
            tracker.key_down(0x02, MOD_META),
            vec![(AppMode::Dictate, HotkeyEvent::KeyDown)]
        );
    }

    #[test]
    fn keyed_key_up_releases_even_after_modifier_drop() {
        let mut tracker = HotkeyTracker::new();
        tracker.set_targets(vec![(
            AppMode::Dictate,
            HotkeyTarget::Keyed {
                modifiers: MOD_META,
                keycode: 0x02,
            },
        )]);

        tracker.key_down(0x02, MOD_META);
        // The user releases Command first; the key-up for D carries no
        // modifiers but must still release the hotkey.
        assert_eq!(
            tracker.key_up(0x02),
            vec![(AppMode::Dictate, HotkeyEvent::KeyUp)]
        );
    }

    #[test]
    fn set_targets_clears_satisfied_state() {
        let mut tracker = HotkeyTracker::new();
        tracker.set_targets(vec![(AppMode::Dictate, HotkeyTarget::Modifiers(MOD_FN))]);
        tracker.update_modifiers(MOD_FN);
        // Rebinding must not leave a stale "satisfied" flag behind.
        tracker.set_targets(vec![(AppMode::Dictate, HotkeyTarget::Modifiers(MOD_FN))]);
        assert_eq!(
            tracker.update_modifiers(MOD_FN),
            vec![(AppMode::Dictate, HotkeyEvent::KeyDown)]
        );
    }
}
