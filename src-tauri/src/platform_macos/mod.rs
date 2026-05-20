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
