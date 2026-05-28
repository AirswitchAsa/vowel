use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::settings::AppMode;

const MAX_HISTORY_ENTRIES: usize = 50;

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
    #[error("keychain error: {0}")]
    Keychain(String),
    #[error("not found")]
    NotFound,
}

/// Keychain service prefix. Namespacing the service under Vowel's bundle id
/// keeps its secrets from colliding with a generic `openai` entry another tool
/// on the same machine might own.
pub const KEYCHAIN_NAMESPACE: &str = "app.vowel.desktop";

/// The Keychain service name for a provider, e.g. `app.vowel.desktop.openai`.
pub fn keychain_service(provider_id: &str) -> String {
    format!("{KEYCHAIN_NAMESPACE}.{provider_id}")
}

pub struct MacOsKeychainStore;

impl MacOsKeychainStore {
    fn keychain_entry(
        provider_id: &str,
        account: &str,
    ) -> Result<keyring::Entry, SecretStoreError> {
        let entry = keyring::Entry::new(&keychain_service(provider_id), account)
            .map_err(|e| SecretStoreError::Keychain(e.to_string()))?;
        Ok(entry)
    }
}

impl SecretStore for MacOsKeychainStore {
    fn get_secret(&self, secret_ref: &SecretRef) -> Result<Option<String>, SecretStoreError> {
        let entry = Self::keychain_entry(&secret_ref.provider_id, &secret_ref.account)?;
        match entry.get_password() {
            Ok(password) => Ok(Some(password)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(SecretStoreError::Keychain(e.to_string())),
        }
    }

    fn set_secret(&self, secret_ref: &SecretRef, value: &str) -> Result<(), SecretStoreError> {
        let entry = Self::keychain_entry(&secret_ref.provider_id, &secret_ref.account)?;
        entry
            .set_password(value)
            .map_err(|e| SecretStoreError::Keychain(e.to_string()))
    }

    fn delete_secret(&self, secret_ref: &SecretRef) -> Result<(), SecretStoreError> {
        let entry = Self::keychain_entry(&secret_ref.provider_id, &secret_ref.account)?;
        match entry.delete_credential() {
            Ok(()) => Ok(()),
            Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(SecretStoreError::Keychain(e.to_string())),
        }
    }
}

pub struct HistoryStore {
    path: PathBuf,
    entries: std::sync::Mutex<Vec<HistoryEntry>>,
}

impl HistoryStore {
    pub fn new(app_data_dir: &std::path::Path) -> Result<Self, String> {
        std::fs::create_dir_all(app_data_dir)
            .map_err(|e| format!("Failed to create data directory: {}", e))?;

        let path = app_data_dir.join("history.json");
        let entries = if path.exists() {
            let contents = std::fs::read_to_string(&path)
                .map_err(|e| format!("Failed to read history: {}", e))?;
            match serde_json::from_str(&contents) {
                Ok(v) => v,
                Err(e) => {
                    let backup = path.with_extension("json.bak");
                    let _ = std::fs::rename(&path, &backup);
                    eprintln!(
                        "History file corrupted ({}). Backed up to {}. Starting fresh.",
                        e,
                        backup.display()
                    );
                    Vec::new()
                }
            }
        } else {
            Vec::new()
        };

        Ok(Self {
            path,
            entries: std::sync::Mutex::new(entries),
        })
    }

    fn save(&self) -> Result<(), String> {
        let entries = self
            .entries
            .lock()
            .map_err(|_| "history lock poisoned".to_string())?;
        let json = serde_json::to_string_pretty(&*entries)
            .map_err(|e| format!("Failed to serialize history: {}", e))?;
        let tmp = self.path.with_extension("tmp");
        std::fs::write(&tmp, &json).map_err(|e| format!("Failed to write history: {}", e))?;
        std::fs::rename(&tmp, &self.path).map_err(|e| format!("Failed to finalize history: {}", e))
    }

    pub fn add_entry(&self, entry: &HistoryEntry) -> Result<(), String> {
        {
            let mut entries = self
                .entries
                .lock()
                .map_err(|_| "history lock poisoned".to_string())?;
            entries.insert(0, entry.clone());
            entries.truncate(MAX_HISTORY_ENTRIES);
        }
        self.save()
    }

    pub fn get_entries(&self, limit: usize) -> Result<Vec<HistoryEntry>, String> {
        let entries = self
            .entries
            .lock()
            .map_err(|_| "history lock poisoned".to_string())?;
        let count = limit.min(entries.len());
        Ok(entries[..count].to_vec())
    }

    pub fn clear_entries(&self) -> Result<(), String> {
        {
            let mut entries = self
                .entries
                .lock()
                .map_err(|_| "history lock poisoned".to_string())?;
            entries.clear();
        }
        self.save()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir() -> std::path::PathBuf {
        std::env::temp_dir().join("vowel_test_history")
    }

    fn cleanup(dir: &std::path::PathBuf) {
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn history_crud() {
        let dir = temp_dir().join("crud");
        cleanup(&dir);

        let store = HistoryStore::new(&dir).expect("create store");

        let entry = HistoryEntry {
            id: "test-1".to_string(),
            created_at: "2026-01-01T00:00:00Z".to_string(),
            mode: AppMode::Dictate,
            final_text: "Hello world".to_string(),
            target_language: Some("English".to_string()),
            status: "completed".to_string(),
        };

        store.add_entry(&entry).expect("add entry");
        let entries = store.get_entries(10).expect("get entries");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].id, "test-1");
        assert_eq!(entries[0].final_text, "Hello world");

        store.clear_entries().expect("clear entries");
        let empty = store.get_entries(10).expect("get entries");
        assert_eq!(empty.len(), 0);

        cleanup(&dir);
    }

    #[test]
    fn history_limit_enforced() {
        let dir = temp_dir().join("limit");
        cleanup(&dir);

        let store = HistoryStore::new(&dir).expect("create store");

        for i in 0..5 {
            store
                .add_entry(&HistoryEntry {
                    id: format!("id-{}", i),
                    created_at: format!("2026-01-0{}T00:00:00Z", i + 1),
                    mode: AppMode::Dictate,
                    final_text: format!("Entry {}", i),
                    target_language: None,
                    status: "completed".to_string(),
                })
                .expect("add entry");
        }

        let entries = store.get_entries(2).expect("get entries");
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].final_text, "Entry 4");
        assert_eq!(entries[1].final_text, "Entry 3");

        cleanup(&dir);
    }

    #[test]
    fn history_mode_mapping() {
        let dir = temp_dir().join("mode_mapping");
        cleanup(&dir);

        let store = HistoryStore::new(&dir).expect("create store");

        store
            .add_entry(&HistoryEntry {
                id: "translate-1".to_string(),
                created_at: "2026-01-01T00:00:00Z".to_string(),
                mode: AppMode::Translate,
                final_text: "Hola mundo".to_string(),
                target_language: Some("Spanish".to_string()),
                status: "completed".to_string(),
            })
            .expect("add entry");

        let entries = store.get_entries(1).expect("get entries");
        assert_eq!(entries[0].mode, AppMode::Translate);

        cleanup(&dir);
    }

    #[test]
    fn history_truncates_at_50() {
        let dir = temp_dir().join("truncate");
        cleanup(&dir);

        let store = HistoryStore::new(&dir).expect("create store");

        for i in 0..55 {
            store
                .add_entry(&HistoryEntry {
                    id: format!("id-{}", i),
                    created_at: format!("2026-01-{}T00:00:00Z", i + 1),
                    mode: AppMode::Dictate,
                    final_text: format!("Entry {}", i),
                    target_language: None,
                    status: "completed".to_string(),
                })
                .expect("add entry");
        }

        let entries = store.get_entries(100).expect("get entries");
        assert_eq!(entries.len(), 50);
        assert_eq!(entries[0].final_text, "Entry 54");

        cleanup(&dir);
    }

    #[test]
    fn history_persists_to_disk() {
        let dir = temp_dir().join("persist");
        cleanup(&dir);

        {
            let store = HistoryStore::new(&dir).expect("create store");
            store
                .add_entry(&HistoryEntry {
                    id: "persist-1".to_string(),
                    created_at: "2026-01-01T00:00:00Z".to_string(),
                    mode: AppMode::Dictate,
                    final_text: "Persisted entry".to_string(),
                    target_language: None,
                    status: "completed".to_string(),
                })
                .expect("add entry");
        }

        {
            let store = HistoryStore::new(&dir).expect("reopen store");
            let entries = store.get_entries(10).expect("get entries");
            assert_eq!(entries.len(), 1);
            assert_eq!(entries[0].final_text, "Persisted entry");
        }

        cleanup(&dir);
    }

    #[test]
    fn keychain_round_trip() {
        let store = MacOsKeychainStore;
        let secret_ref = SecretRef {
            provider_id: "vowel-test".to_string(),
            account: "test-key".to_string(),
        };

        let _ = store.delete_secret(&secret_ref);

        match store.set_secret(&secret_ref, "test-api-key-sk-1234") {
            Ok(()) => match store.get_secret(&secret_ref) {
                Ok(Some(val)) => {
                    assert_eq!(val, "test-api-key-sk-1234");

                    store
                        .set_secret(&secret_ref, "updated-key-5678")
                        .expect("set_secret updated");
                    let updated = store.get_secret(&secret_ref).expect("get_secret updated");
                    assert_eq!(updated, Some("updated-key-5678".to_string()));

                    store.delete_secret(&secret_ref).expect("delete_secret");
                    let deleted = store
                        .get_secret(&secret_ref)
                        .expect("get_secret after delete");
                    assert!(deleted.is_none(), "key should be deleted");

                    store
                        .delete_secret(&secret_ref)
                        .expect("delete non-existent");
                }
                _ => {
                    eprintln!(
                            "Keychain read-back not available in this environment — skipping round-trip test"
                        );
                }
            },
            Err(SecretStoreError::Keychain(_)) => {
                eprintln!("Keychain unavailable in this environment — skipping round-trip test");
            }
            Err(e) => panic!("unexpected error: {}", e),
        }
    }
}
