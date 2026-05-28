#![allow(unexpected_cfgs)]

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum PermissionState {
    NotRequested,
    Granted,
    Denied,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionSnapshot {
    pub microphone: PermissionState,
    pub accessibility: PermissionState,
    pub input_monitoring: PermissionState,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum PermissionPane {
    Microphone,
    Accessibility,
    InputMonitoring,
}

impl PermissionSnapshot {
    pub fn not_requested() -> Self {
        Self {
            microphone: PermissionState::NotRequested,
            accessibility: PermissionState::NotRequested,
            input_monitoring: PermissionState::NotRequested,
        }
    }

    pub fn check() -> Self {
        Self {
            microphone: check_microphone(),
            accessibility: check_accessibility(),
            input_monitoring: check_input_monitoring(),
        }
    }
}

fn check_microphone() -> PermissionState {
    check_microphone_authorization()
}

#[cfg(target_os = "macos")]
#[allow(unexpected_cfgs)]
fn check_microphone_authorization() -> PermissionState {
    use objc::{class, msg_send, sel, sel_impl};

    let media_type = unsafe {
        let ns_string = class!(NSString);
        let s: *mut objc::runtime::Object = msg_send![ns_string, alloc];
        let c = b"soun\0";
        let s: *mut objc::runtime::Object = msg_send![s, initWithUTF8String: c.as_ptr()];
        s
    };

    let status: i64 = unsafe {
        let device = class!(AVCaptureDevice);
        msg_send![device, authorizationStatusForMediaType: media_type]
    };

    match status {
        0 => PermissionState::NotRequested,
        1 | 2 => PermissionState::Denied,
        3 => PermissionState::Granted,
        _ => PermissionState::Unknown,
    }
}

#[cfg(not(target_os = "macos"))]
fn check_microphone_authorization() -> PermissionState {
    use cpal::traits::{DeviceTrait, HostTrait};
    let host = cpal::default_host();
    match host.default_input_device() {
        Some(_) => PermissionState::Granted,
        None => match host.devices() {
            Ok(mut devices) => {
                let has_input = devices.any(|d| d.default_input_config().is_ok());
                if has_input {
                    PermissionState::Granted
                } else {
                    PermissionState::Unknown
                }
            }
            Err(_) => PermissionState::Denied,
        },
    }
}

#[cfg(target_os = "macos")]
#[link(name = "AVFoundation", kind = "framework")]
extern "C" {}

#[cfg(target_os = "macos")]
fn check_accessibility() -> PermissionState {
    let trusted = unsafe { AXIsProcessTrusted() };
    if trusted {
        PermissionState::Granted
    } else {
        PermissionState::NotRequested
    }
}

#[cfg(not(target_os = "macos"))]
fn check_accessibility() -> PermissionState {
    PermissionState::Unknown
}

#[cfg(target_os = "macos")]
extern "C" {
    fn AXIsProcessTrusted() -> bool;
}

/// Input Monitoring is required for the `CGEventTap` that captures modifier-only
/// hotkeys such as bare `fn`.
#[cfg(target_os = "macos")]
fn check_input_monitoring() -> PermissionState {
    // IOHIDCheckAccess(kIOHIDRequestTypeListenEvent) -> IOHIDAccessType.
    match unsafe { IOHIDCheckAccess(1) } {
        0 => PermissionState::Granted, // kIOHIDAccessTypeGranted
        1 => PermissionState::Denied,  // kIOHIDAccessTypeDenied
        _ => PermissionState::NotRequested, // kIOHIDAccessTypeUnknown
    }
}

#[cfg(not(target_os = "macos"))]
fn check_input_monitoring() -> PermissionState {
    PermissionState::Unknown
}

#[cfg(target_os = "macos")]
#[link(name = "IOKit", kind = "framework")]
extern "C" {
    fn IOHIDCheckAccess(request: i32) -> i32;
}

/// Whether the process currently holds macOS Accessibility trust.
///
/// `#OutputInserter` must call this before any synthetic keystroke: enigo drops
/// key events silently when this permission is missing, so failure cannot be
/// detected after the fact.
#[cfg(target_os = "macos")]
pub fn accessibility_granted() -> bool {
    unsafe { AXIsProcessTrusted() }
}

#[cfg(not(target_os = "macos"))]
pub fn accessibility_granted() -> bool {
    true
}

/// Read the currently selected text from the focused UI element through the
/// macOS Accessibility API.
///
/// Command mode needs the selection while the user is still holding the Command
/// hotkey. A synthetic `Cmd+C` would merge with the held modifier keys and fail,
/// so the selection is read directly via `AXSelectedText` instead — no keystroke
/// is simulated. Returns `None` when nothing is selected or the focused app does
/// not expose its selection to the Accessibility API.
#[cfg(target_os = "macos")]
pub fn selected_text() -> Option<String> {
    use core_foundation::base::{CFRelease, CFTypeRef, TCFType};
    use core_foundation::string::{CFString, CFStringRef};

    unsafe {
        let system = AXUIElementCreateSystemWide();
        if system.is_null() {
            return None;
        }

        let focused_attr = CFString::from_static_string("AXFocusedUIElement");
        let mut focused: CFTypeRef = std::ptr::null();
        let focused_err =
            AXUIElementCopyAttributeValue(system, focused_attr.as_concrete_TypeRef(), &mut focused);
        CFRelease(system);

        if focused_err != 0 || focused.is_null() {
            return None;
        }

        let selected_attr = CFString::from_static_string("AXSelectedText");
        let mut selected: CFTypeRef = std::ptr::null();
        let selected_err = AXUIElementCopyAttributeValue(
            focused,
            selected_attr.as_concrete_TypeRef(),
            &mut selected,
        );
        CFRelease(focused);

        if selected_err != 0 || selected.is_null() {
            return None;
        }

        let text = CFString::wrap_under_create_rule(selected as CFStringRef)
            .to_string()
            .trim()
            .to_string();
        (!text.is_empty()).then_some(text)
    }
}

#[cfg(not(target_os = "macos"))]
pub fn selected_text() -> Option<String> {
    None
}

/// Whether the currently focused UI element can receive inserted text.
///
/// `#Pipeline` calls this before pasting: a focused text field means the result
/// can be inserted, while a button, an element with no exposed role, no focused
/// element at all, or missing Accessibility trust all mean it cannot — and the
/// result must surface through the overlay fallback instead of pasting into
/// nothing. When in doubt this returns `false`, since an unnecessary fallback
/// is recoverable but a lost result is not.
#[cfg(target_os = "macos")]
pub fn focus_accepts_text() -> bool {
    use core_foundation::base::{CFRelease, CFTypeRef, TCFType};
    use core_foundation::string::{CFString, CFStringRef};

    unsafe {
        let system = AXUIElementCreateSystemWide();
        if system.is_null() {
            return false;
        }

        let focused_attr = CFString::from_static_string("AXFocusedUIElement");
        let mut focused: CFTypeRef = std::ptr::null();
        let focused_err =
            AXUIElementCopyAttributeValue(system, focused_attr.as_concrete_TypeRef(), &mut focused);
        CFRelease(system);

        if focused_err != 0 || focused.is_null() {
            return false;
        }

        // Two independent acceptance signals, so a non-whitelisted but genuinely
        // editable element (common in browsers and Electron apps) is not missed:
        //   1. the element's Accessibility role names a known text control, or
        //   2. its AXValue attribute is settable — the API's own "this can take
        //      text" signal, which web content areas expose even without a
        //      classic text-field role.
        let role_attr = CFString::from_static_string("AXRole");
        let mut role_ref: CFTypeRef = std::ptr::null();
        let role_err =
            AXUIElementCopyAttributeValue(focused, role_attr.as_concrete_TypeRef(), &mut role_ref);
        let role_ok = if role_err == 0 && !role_ref.is_null() {
            let role = CFString::wrap_under_create_rule(role_ref as CFStringRef).to_string();
            role_accepts_text(&role)
        } else {
            false
        };

        let accepts = role_ok || value_is_settable(focused);
        CFRelease(focused);
        accepts
    }
}

/// Whether the element's `AXValue` attribute can be written, i.e. it is an
/// editable target that can receive inserted text. Used as a fallback when the
/// role alone does not identify a text control.
#[cfg(target_os = "macos")]
unsafe fn value_is_settable(element: core_foundation::base::CFTypeRef) -> bool {
    use core_foundation::base::TCFType;
    use core_foundation::string::CFString;

    let value_attr = CFString::from_static_string("AXValue");
    let mut settable: u8 = 0;
    let err =
        AXUIElementIsAttributeSettable(element, value_attr.as_concrete_TypeRef(), &mut settable);
    err == 0 && settable != 0
}

#[cfg(not(target_os = "macos"))]
pub fn focus_accepts_text() -> bool {
    false
}

/// Whether an Accessibility role names a text-editable element that can receive
/// pasted output.
#[cfg(target_os = "macos")]
fn role_accepts_text(role: &str) -> bool {
    matches!(
        role,
        "AXTextField"
            | "AXTextArea"
            | "AXTextView"
            | "AXComboBox"
            | "AXSearchField"
            | "AXSecureTextField"
    )
}

#[cfg(target_os = "macos")]
#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXUIElementCreateSystemWide() -> core_foundation::base::CFTypeRef;
    fn AXUIElementCopyAttributeValue(
        element: core_foundation::base::CFTypeRef,
        attribute: core_foundation::string::CFStringRef,
        value: *mut core_foundation::base::CFTypeRef,
    ) -> i32;
    fn AXUIElementIsAttributeSettable(
        element: core_foundation::base::CFTypeRef,
        attribute: core_foundation::string::CFStringRef,
        settable: *mut u8,
    ) -> i32;
}

pub fn open_permission_pane(pane: PermissionPane) -> Result<(), String> {
    let url = match pane {
        PermissionPane::Microphone => {
            "x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone"
        }
        PermissionPane::Accessibility => {
            "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility"
        }
        PermissionPane::InputMonitoring => {
            "x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent"
        }
    };

    std::process::Command::new("open")
        .arg(url)
        .spawn()
        .map_err(|e| format!("Failed to open System Settings: {}", e))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selected_text_is_safe_to_call() {
        // Exercises the Accessibility FFI: with no selection (or no trust) it
        // must return `None` rather than panic or leak memory.
        let _ = selected_text();
    }

    #[test]
    fn focus_accepts_text_is_safe_to_call() {
        // Exercises the Accessibility FFI: it must resolve to a concrete bool
        // rather than panic or leak, whatever the current focus state.
        let _ = focus_accepts_text();
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn role_accepts_text_classifies_editable_roles() {
        for role in [
            "AXTextField",
            "AXTextArea",
            "AXTextView",
            "AXComboBox",
            "AXSearchField",
            "AXSecureTextField",
        ] {
            assert!(role_accepts_text(role), "{role} should accept text");
        }
        for role in ["AXButton", "AXSlider", "AXStaticText", "AXGroup", ""] {
            assert!(!role_accepts_text(role), "{role} should not accept text");
        }
    }

    #[test]
    fn permission_snapshot_check_returns_states() {
        let snapshot = PermissionSnapshot::check();
        // Every field resolves to a concrete state without panicking.
        for state in [
            snapshot.microphone,
            snapshot.accessibility,
            snapshot.input_monitoring,
        ] {
            assert!(matches!(
                state,
                PermissionState::NotRequested
                    | PermissionState::Granted
                    | PermissionState::Denied
                    | PermissionState::Unknown
            ));
        }
    }
}
