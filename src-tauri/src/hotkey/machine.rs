use std::time::{Duration, Instant};

/// A press shorter than this becomes a toggle; a longer press is treated as a
/// hold that stops on release.
pub const TAP_THRESHOLD: Duration = Duration::from_millis(250);

/// A raw key transition for one hotkey, already normalized off the OS layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyEvent {
    KeyDown,
    KeyUp,
}

/// What the caller should do in response to an event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyAction {
    None,
    StartRecording,
    StopAndProcess,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Idle,
    Holding,
    Toggled,
}

/// Pure, OS-independent hybrid hold/toggle state machine for a single hotkey.
///
/// ```text
/// Idle    --key-down-->            Holding   (start recording)
/// Holding --key-up, held >= tap--> Idle      (stop + process)
/// Holding --key-up, held <  tap--> Toggled   (keep recording)
/// Toggled --key-down-->            Idle      (stop + process)
/// ```
///
/// A key-up in `Idle` and a key-up in `Toggled` are ignored, as is a repeated
/// key-down while `Holding` (OS key repeat).
pub struct HotkeyMachine {
    phase: Phase,
    pressed_at: Option<Instant>,
    tap_threshold: Duration,
}

impl HotkeyMachine {
    pub fn new() -> Self {
        Self {
            phase: Phase::Idle,
            pressed_at: None,
            tap_threshold: TAP_THRESHOLD,
        }
    }

    /// Force the machine back to idle. Used by the max-duration watchdog after
    /// it auto-submits a recording that a missed key-up would otherwise strand.
    pub fn reset(&mut self) {
        self.phase = Phase::Idle;
        self.pressed_at = None;
    }

    /// Advance the machine with an event observed at `now`.
    pub fn on_event(&mut self, event: HotkeyEvent, now: Instant) -> HotkeyAction {
        match (self.phase, event) {
            (Phase::Idle, HotkeyEvent::KeyDown) => {
                self.phase = Phase::Holding;
                self.pressed_at = Some(now);
                HotkeyAction::StartRecording
            }
            (Phase::Idle, HotkeyEvent::KeyUp) => HotkeyAction::None,
            (Phase::Holding, HotkeyEvent::KeyUp) => {
                let held = self
                    .pressed_at
                    .map(|start| now.saturating_duration_since(start))
                    .unwrap_or_default();
                self.pressed_at = None;
                if held >= self.tap_threshold {
                    self.phase = Phase::Idle;
                    HotkeyAction::StopAndProcess
                } else {
                    self.phase = Phase::Toggled;
                    HotkeyAction::None
                }
            }
            // OS key repeat while the key is physically held: ignore.
            (Phase::Holding, HotkeyEvent::KeyDown) => HotkeyAction::None,
            (Phase::Toggled, HotkeyEvent::KeyDown) => {
                self.phase = Phase::Idle;
                self.pressed_at = None;
                HotkeyAction::StopAndProcess
            }
            (Phase::Toggled, HotkeyEvent::KeyUp) => HotkeyAction::None,
        }
    }
}

impl Default for HotkeyMachine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(base: Instant, millis: u64) -> Instant {
        base + Duration::from_millis(millis)
    }

    #[test]
    fn key_down_in_idle_starts_recording() {
        let mut m = HotkeyMachine::new();
        let t0 = Instant::now();
        assert_eq!(m.on_event(HotkeyEvent::KeyDown, t0), HotkeyAction::StartRecording);
    }

    #[test]
    fn key_up_in_idle_is_ignored() {
        let mut m = HotkeyMachine::new();
        let t0 = Instant::now();
        assert_eq!(m.on_event(HotkeyEvent::KeyUp, t0), HotkeyAction::None);
    }

    #[test]
    fn long_press_stops_on_release() {
        let mut m = HotkeyMachine::new();
        let t0 = Instant::now();
        assert_eq!(m.on_event(HotkeyEvent::KeyDown, t0), HotkeyAction::StartRecording);
        assert_eq!(
            m.on_event(HotkeyEvent::KeyUp, at(t0, 400)),
            HotkeyAction::StopAndProcess
        );
    }

    #[test]
    fn short_tap_keeps_recording_and_enters_toggled() {
        let mut m = HotkeyMachine::new();
        let t0 = Instant::now();
        assert_eq!(m.on_event(HotkeyEvent::KeyDown, t0), HotkeyAction::StartRecording);
        // Short release: still recording, no action emitted.
        assert_eq!(m.on_event(HotkeyEvent::KeyUp, at(t0, 80)), HotkeyAction::None);
        // Next press toggles off and processes.
        assert_eq!(
            m.on_event(HotkeyEvent::KeyDown, at(t0, 2000)),
            HotkeyAction::StopAndProcess
        );
    }

    #[test]
    fn key_up_in_toggled_is_ignored() {
        let mut m = HotkeyMachine::new();
        let t0 = Instant::now();
        m.on_event(HotkeyEvent::KeyDown, t0);
        m.on_event(HotkeyEvent::KeyUp, at(t0, 80)); // -> Toggled
        // The key-up that follows the toggling press, and any later key-up.
        assert_eq!(m.on_event(HotkeyEvent::KeyUp, at(t0, 90)), HotkeyAction::None);
        assert_eq!(m.on_event(HotkeyEvent::KeyUp, at(t0, 5000)), HotkeyAction::None);
    }

    #[test]
    fn threshold_boundary_counts_as_long_press() {
        let mut m = HotkeyMachine::new();
        let t0 = Instant::now();
        m.on_event(HotkeyEvent::KeyDown, t0);
        assert_eq!(
            m.on_event(HotkeyEvent::KeyUp, t0 + TAP_THRESHOLD),
            HotkeyAction::StopAndProcess
        );
    }

    #[test]
    fn key_repeat_while_holding_is_ignored() {
        let mut m = HotkeyMachine::new();
        let t0 = Instant::now();
        m.on_event(HotkeyEvent::KeyDown, t0);
        assert_eq!(m.on_event(HotkeyEvent::KeyDown, at(t0, 30)), HotkeyAction::None);
        // The original hold still resolves correctly on release.
        assert_eq!(
            m.on_event(HotkeyEvent::KeyUp, at(t0, 400)),
            HotkeyAction::StopAndProcess
        );
    }

    #[test]
    fn machine_is_reusable_after_a_hold_cycle() {
        let mut m = HotkeyMachine::new();
        let t0 = Instant::now();
        m.on_event(HotkeyEvent::KeyDown, t0);
        m.on_event(HotkeyEvent::KeyUp, at(t0, 400));
        // Second, independent hold cycle.
        assert_eq!(
            m.on_event(HotkeyEvent::KeyDown, at(t0, 1000)),
            HotkeyAction::StartRecording
        );
        assert_eq!(
            m.on_event(HotkeyEvent::KeyUp, at(t0, 1400)),
            HotkeyAction::StopAndProcess
        );
    }

    #[test]
    fn machine_is_reusable_after_a_toggle_cycle() {
        let mut m = HotkeyMachine::new();
        let t0 = Instant::now();
        m.on_event(HotkeyEvent::KeyDown, t0);
        m.on_event(HotkeyEvent::KeyUp, at(t0, 80)); // -> Toggled
        m.on_event(HotkeyEvent::KeyDown, at(t0, 3000)); // -> Idle (stop)
        assert_eq!(
            m.on_event(HotkeyEvent::KeyDown, at(t0, 4000)),
            HotkeyAction::StartRecording
        );
    }

    #[test]
    fn reset_returns_machine_to_idle() {
        let mut m = HotkeyMachine::new();
        let t0 = Instant::now();
        m.on_event(HotkeyEvent::KeyDown, t0); // -> Holding
        m.reset();
        // A key-up no longer resolves a hold; a key-down starts fresh.
        assert_eq!(m.on_event(HotkeyEvent::KeyUp, at(t0, 10)), HotkeyAction::None);
        assert_eq!(
            m.on_event(HotkeyEvent::KeyDown, at(t0, 20)),
            HotkeyAction::StartRecording
        );
    }
}
