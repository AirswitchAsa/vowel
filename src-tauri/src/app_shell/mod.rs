use serde::{Deserialize, Serialize};

use crate::{pipeline::PipelineStatus, platform_macos::PermissionSnapshot, settings::AppSettings};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BootstrapState {
    pub settings: AppSettings,
    pub status: PipelineStatus,
    pub permissions: PermissionSnapshot,
    pub api_key_configured: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AppSurface {
    MenuBar,
    SettingsWindow,
    OnboardingWindow,
    RecordingOverlay,
}
