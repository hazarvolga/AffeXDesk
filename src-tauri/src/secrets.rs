//! Storage for Git provider tokens. Tokens live in the operating system keychain, never in the
//! SQLite settings table. Older installs kept them in SQLite; `migrate_legacy_tokens` moves them.

use std::collections::HashMap;
use std::sync::Mutex;

use crate::db::Database;

pub const SECRET_KEYS: [&str; 2] = ["github_token", "gitlab_token"];
const SERVICE: &str = "com.affexai.affexdesk";

pub trait SecretStore: Send + Sync {
    fn get(&self, key: &str) -> Result<Option<String>, String>;
    fn set(&self, key: &str, value: &str) -> Result<(), String>;
    fn delete(&self, key: &str) -> Result<(), String>;
}

/// OS keychain (macOS Keychain, Windows Credential Manager, Secret Service on Linux).
pub struct KeychainStore;

impl KeychainStore {
    fn entry(key: &str) -> Result<keyring::Entry, String> {
        keyring::Entry::new(SERVICE, key).map_err(|e| format!("keychain_unavailable:{e}"))
    }
}

impl SecretStore for KeychainStore {
    fn get(&self, key: &str) -> Result<Option<String>, String> {
        match Self::entry(key)?.get_password() {
            Ok(value) => Ok(Some(value)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(format!("keychain_read_failed:{e}")),
        }
    }

    fn set(&self, key: &str, value: &str) -> Result<(), String> {
        Self::entry(key)?
            .set_password(value)
            .map_err(|e| format!("keychain_write_failed:{e}"))
    }

    fn delete(&self, key: &str) -> Result<(), String> {
        match Self::entry(key)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(format!("keychain_delete_failed:{e}")),
        }
    }
}

/// In-memory store, used by tests.
#[derive(Default)]
pub struct MemoryStore {
    items: Mutex<HashMap<String, String>>,
    fail_writes: Mutex<bool>,
}

impl MemoryStore {
    pub fn failing() -> Self {
        Self {
            items: Mutex::default(),
            fail_writes: Mutex::new(true),
        }
    }
}

impl SecretStore for MemoryStore {
    fn get(&self, key: &str) -> Result<Option<String>, String> {
        Ok(self.items.lock().expect("lock").get(key).cloned())
    }

    fn set(&self, key: &str, value: &str) -> Result<(), String> {
        if *self.fail_writes.lock().expect("lock") {
            return Err("keychain_write_failed:test".to_string());
        }
        self.items
            .lock()
            .expect("lock")
            .insert(key.to_string(), value.to_string());
        Ok(())
    }

    fn delete(&self, key: &str) -> Result<(), String> {
        self.items.lock().expect("lock").remove(key);
        Ok(())
    }
}

/// Saves a token; an empty value removes it.
pub fn save_token(store: &dyn SecretStore, key: &str, value: &str) -> Result<(), String> {
    if value.trim().is_empty() {
        store.delete(key)
    } else {
        store.set(key, value.trim())
    }
}

/// Copies keychain tokens into a settings map (for code that reads `settings["github_token"]`).
pub fn overlay_tokens(
    settings: &mut HashMap<String, String>,
    store: &dyn SecretStore,
) -> Result<(), String> {
    for key in SECRET_KEYS {
        settings.remove(key);
        if let Some(value) = store.get(key)? {
            settings.insert(key.to_string(), value);
        }
    }
    Ok(())
}

/// True for each token key that currently has a value in the store.
pub fn configured_tokens(store: &dyn SecretStore) -> Vec<&'static str> {
    SECRET_KEYS
        .into_iter()
        .filter(|key| matches!(store.get(key), Ok(Some(v)) if !v.trim().is_empty()))
        .collect()
}

/// Moves tokens that older versions wrote into SQLite to the keychain. A database value is
/// deleted only after the keychain write succeeded; a failed write leaves it untouched.
pub fn migrate_legacy_tokens(db: &Database, store: &dyn SecretStore) -> Result<usize, String> {
    let mut moved = 0;
    for key in SECRET_KEYS {
        let legacy = db
            .get_setting(key)
            .map_err(|e| format!("legacy_read_failed:{e}"))?
            .unwrap_or_default();
        if legacy.trim().is_empty() {
            if db.get_setting(key).ok().flatten().is_some() {
                let _ = db.delete_setting(key);
            }
            continue;
        }
        if store.get(key)?.is_none() {
            store.set(key, legacy.trim())?;
        }
        db.delete_setting(key)
            .map_err(|e| format!("legacy_delete_failed:{e}"))?;
        moved += 1;
    }
    Ok(moved)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_db() -> Database {
        Database::open_in_memory().expect("in-memory db")
    }

    #[test]
    fn legacy_tokens_move_to_the_store_and_leave_the_database() {
        let db = temp_db();
        db.set_setting("github_token", "ghp_legacy").expect("set");
        db.set_setting("theme", "dark").expect("set");
        let store = MemoryStore::default();

        let moved = migrate_legacy_tokens(&db, &store).expect("migrate");

        assert_eq!(moved, 1);
        assert_eq!(
            store.get("github_token").unwrap().as_deref(),
            Some("ghp_legacy")
        );
        assert_eq!(db.get_setting("github_token").unwrap(), None);
        assert_eq!(db.get_setting("theme").unwrap().as_deref(), Some("dark"));
    }

    #[test]
    fn a_failed_keychain_write_keeps_the_legacy_value() {
        let db = temp_db();
        db.set_setting("gitlab_token", "glpat-legacy").expect("set");
        let store = MemoryStore::failing();

        assert!(migrate_legacy_tokens(&db, &store).is_err());
        assert_eq!(
            db.get_setting("gitlab_token").unwrap().as_deref(),
            Some("glpat-legacy")
        );
    }

    #[test]
    fn an_existing_keychain_token_is_not_overwritten_by_a_stale_database_row() {
        let db = temp_db();
        db.set_setting("github_token", "stale").expect("set");
        let store = MemoryStore::default();
        store.set("github_token", "fresh").unwrap();

        migrate_legacy_tokens(&db, &store).expect("migrate");

        assert_eq!(store.get("github_token").unwrap().as_deref(), Some("fresh"));
        assert_eq!(db.get_setting("github_token").unwrap(), None);
    }

    #[test]
    fn saving_an_empty_token_removes_it() {
        let store = MemoryStore::default();
        save_token(&store, "github_token", " ghp_x ").unwrap();
        assert_eq!(store.get("github_token").unwrap().as_deref(), Some("ghp_x"));
        save_token(&store, "github_token", "  ").unwrap();
        assert_eq!(store.get("github_token").unwrap(), None);
    }

    #[test]
    fn overlay_replaces_database_values_with_keychain_values() {
        let store = MemoryStore::default();
        store.set("gitlab_token", "from-keychain").unwrap();
        let mut settings = HashMap::new();
        settings.insert("github_token".to_string(), "from-db".to_string());
        settings.insert("gitlab_token".to_string(), "from-db".to_string());

        overlay_tokens(&mut settings, &store).unwrap();

        assert_eq!(
            settings.get("gitlab_token").map(String::as_str),
            Some("from-keychain")
        );
        assert!(!settings.contains_key("github_token"));
        assert_eq!(configured_tokens(&store), vec!["gitlab_token"]);
    }
}
