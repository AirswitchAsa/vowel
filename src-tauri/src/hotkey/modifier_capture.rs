//! Native capture for modifier-only hotkeys (e.g. bare `fn`).
//!
//! Tauri's global-shortcut plugin can only register a shortcut that includes a
//! regular key, so a label like `fn` or `Option+fn` cannot go through it. This
//! module runs a macOS `CGEventTap` that watches modifier-flag transitions and
//! feeds the same per-mode `HotkeyMachine`s the keyed shortcuts use.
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

/// Parse a shortcut label composed *only* of modifier keys.
///
/// Returns the modifier bitset, or `None` when the label is empty, contains an
/// unknown token, or contains a regular key — in which case it is a keyed
/// shortcut the global-shortcut plugin handles instead.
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

/// Tracks which modifier-only hotkeys are currently satisfied and turns raw
/// modifier snapshots into per-hotkey key-down / key-up transitions.
#[derive(Default)]
pub struct ModifierTracker {
    targets: Vec<(AppMode, u8)>,
    satisfied: HashMap<AppMode, bool>,
}

impl ModifierTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn targets(&self) -> &[(AppMode, u8)] {
        &self.targets
    }

    /// Replace the watched hotkeys. Clears satisfied state so a rebind cannot
    /// emit a spurious transition.
    pub fn set_targets(&mut self, targets: Vec<(AppMode, u8)>) {
        self.targets = targets;
        self.satisfied.clear();
    }

    /// Feed the currently-held modifier bitset. A target fires only on an exact
    /// match, so `fn` and `Option+fn` never trigger at the same time.
    pub fn update(&mut self, current: u8) -> Vec<(AppMode, HotkeyEvent)> {
        let mut events = Vec::new();
        for &(mode, mask) in &self.targets {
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
}

/// Resolve the modifier-only hotkeys from current settings.
#[cfg(target_os = "macos")]
fn current_targets(app: &tauri::AppHandle) -> Vec<(AppMode, u8)> {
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
    .filter_map(|(label, mode)| parse_modifier_combo(label).map(|bits| (mode, bits)))
    .collect()
}

/// Ensure the modifier-key event tap is running, starting it if it is not.
///
/// Idempotent and safe to call repeatedly: a single `modifier_tap_running` flag
/// in `AppState` guarantees at most one tap thread at a time. The tap needs
/// Input Monitoring permission, so the first attempt fails when permission has
/// not been granted yet; the flag resets on failure, so calling this again after
/// the user grants access (e.g. from "Verify permissions" or any settings change)
/// re-arms the tap with no app restart. macOS only; a no-op elsewhere.
pub fn ensure_running(app: &tauri::AppHandle) {
    #[cfg(target_os = "macos")]
    {
        use std::sync::atomic::Ordering;
        use tauri::Manager;

        let state = app.state::<crate::app_shell::AppState>();
        if state
            .modifier_tap_running
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return; // A tap thread is already live.
        }

        let app = app.clone();
        std::thread::spawn(move || {
            if let Err(e) = macos::run_tap(app.clone()) {
                crate::app_shell::tracing_or_print(&format!(
                    "Modifier hotkey capture unavailable: {e}"
                ));
            }
            // The run loop returned (failed to arm, or stopped): clear the flag
            // so a later call can retry.
            let state = app.state::<crate::app_shell::AppState>();
            state
                .modifier_tap_running
                .store(false, Ordering::SeqCst);
        });
    }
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
        CGEventType,
    };

    use super::{current_targets, ModifierTracker, MOD_ALT, MOD_CTRL, MOD_FN, MOD_META, MOD_SHIFT};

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
        let tracker = RefCell::new(ModifierTracker::new());
        let port_cell: Rc<RefCell<Option<CFMachPort>>> = Rc::new(RefCell::new(None));
        let cb_port = port_cell.clone();

        let tap = CGEventTap::new(
            CGEventTapLocation::Session,
            CGEventTapPlacement::HeadInsertEventTap,
            CGEventTapOptions::ListenOnly,
            vec![CGEventType::FlagsChanged],
            move |_proxy, event_type, event| {
                match event_type {
                    CGEventType::TapDisabledByTimeout | CGEventType::TapDisabledByUserInput => {
                        // The OS can disable a slow tap; re-arm it.
                        if let Some(port) = cb_port.borrow().as_ref() {
                            unsafe { CGEventTapEnable(port.as_concrete_TypeRef(), true) };
                        }
                    }
                    CGEventType::FlagsChanged => {
                        let bits = modifier_bits(event.get_flags());
                        let targets = current_targets(&app);
                        let events = {
                            let mut t = tracker.borrow_mut();
                            if t.targets() != targets.as_slice() {
                                t.set_targets(targets);
                            }
                            t.update(bits)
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
    fn keyed_or_invalid_labels_are_rejected() {
        assert_eq!(parse_modifier_combo("Command+Space"), None);
        assert_eq!(parse_modifier_combo("A"), None);
        assert_eq!(parse_modifier_combo("F5"), None);
        assert_eq!(parse_modifier_combo(""), None);
    }

    #[test]
    fn tracker_emits_down_then_up_on_exact_match() {
        let mut tracker = ModifierTracker::new();
        tracker.set_targets(vec![(AppMode::Dictate, MOD_FN)]);

        assert_eq!(
            tracker.update(MOD_FN),
            vec![(AppMode::Dictate, HotkeyEvent::KeyDown)]
        );
        // No transition while still held.
        assert_eq!(tracker.update(MOD_FN), vec![]);
        assert_eq!(
            tracker.update(0),
            vec![(AppMode::Dictate, HotkeyEvent::KeyUp)]
        );
    }

    #[test]
    fn tracker_requires_exact_modifier_match() {
        let mut tracker = ModifierTracker::new();
        tracker.set_targets(vec![
            (AppMode::Dictate, MOD_FN),
            (AppMode::Translate, MOD_ALT | MOD_FN),
        ]);

        // Holding Option+fn satisfies Translate only — never Dictate's bare fn.
        assert_eq!(
            tracker.update(MOD_ALT | MOD_FN),
            vec![(AppMode::Translate, HotkeyEvent::KeyDown)]
        );
        // Releasing Option drops to bare fn: Translate releases, Dictate fires.
        let events = tracker.update(MOD_FN);
        assert!(events.contains(&(AppMode::Translate, HotkeyEvent::KeyUp)));
        assert!(events.contains(&(AppMode::Dictate, HotkeyEvent::KeyDown)));
    }

    #[test]
    fn set_targets_clears_satisfied_state() {
        let mut tracker = ModifierTracker::new();
        tracker.set_targets(vec![(AppMode::Dictate, MOD_FN)]);
        tracker.update(MOD_FN);
        // Rebinding must not leave a stale "satisfied" flag behind.
        tracker.set_targets(vec![(AppMode::Dictate, MOD_FN)]);
        assert_eq!(
            tracker.update(MOD_FN),
            vec![(AppMode::Dictate, HotkeyEvent::KeyDown)]
        );
    }
}
