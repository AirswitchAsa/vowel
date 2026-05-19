use serde::{Deserialize, Serialize};

use crate::settings::AppMode;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SecretRef {
    pub provider_id: String,
    pub account: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub id: String,
    pub created_at: String,
    pub mode: AppMode,
    pub final_text: String,
    pub target_language: Option<String>,
    pub status: String,
}

pub trait SecretStore {
    fn get_secret(&self, secret_ref: &SecretRef) -> Result<Option<String>, SecretStoreError>;
    fn set_secret(&self, secret_ref: &SecretRef, value: &str) -> Result<(), SecretStoreError>;
    fn delete_secret(&self, secret_ref: &SecretRef) -> Result<(), SecretStoreError>;
}

#[derive(Debug, thiserror::Error)]
pub enum SecretStoreError {
    #[error("secret storage is not implemented yet")]
    NotImplemented,
}

#[derive(Debug, Clone, Default)]
pub struct MacOsKeychainStore;

impl SecretStore for MacOsKeychainStore {
    fn get_secret(&self, _secret_ref: &SecretRef) -> Result<Option<String>, SecretStoreError> {
        Err(SecretStoreError::NotImplemented)
    }

    fn set_secret(&self, _secret_ref: &SecretRef, _value: &str) -> Result<(), SecretStoreError> {
        Err(SecretStoreError::NotImplemented)
    }

    fn delete_secret(&self, _secret_ref: &SecretRef) -> Result<(), SecretStoreError> {
        Err(SecretStoreError::NotImplemented)
    }
}
