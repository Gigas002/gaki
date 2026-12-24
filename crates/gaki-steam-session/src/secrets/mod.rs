//! Secret storage: the OS keyring, or memory.

use crate::{App, Error};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock, PoisonError};

/// Holds secrets by key. Calls may block (D-Bus), so async callers use
/// `spawn_blocking`; [`crate::AccountStore`] does.
pub trait SecretStore: Send + Sync {
    /// The secret for `key`; `None` when there is none.
    fn get(&self, key: &str) -> Result<Option<String>, Error>;
    /// Store `secret` under `key`, replacing any there.
    fn set(&self, key: &str, secret: &str) -> Result<(), Error>;
    /// Remove `key`; no error when it was not there.
    fn delete(&self, key: &str) -> Result<(), Error>;
    /// For messages: where the secrets are.
    fn describe(&self) -> &'static str;
}

/// The OS keyring (Secret Service): one item per secret, with the program's name as the
/// service and the key as the user.
#[derive(Debug, Clone, Copy)]
pub struct Keyring {
    app: App,
}

impl Keyring {
    /// The keyring items of `app`.
    pub const fn new(app: App) -> Self {
        Self { app }
    }

    fn entry(&self, key: &str) -> Result<keyring_core::Entry, Error> {
        install_store().map_err(|reason| self.unavailable(reason))?;
        keyring_core::Entry::new(self.app.name, key).map_err(|e| self.unavailable(e.to_string()))
    }

    fn unavailable(&self, reason: String) -> Error {
        Error::Keyring {
            reason,
            hint: self.app.keyring_hint,
        }
    }
}

/// Make the Secret Service the keyring's store, once per process. A failure
/// (no D-Bus session, no Secret Service) is remembered and reported on every
/// use, so a program that keeps its secrets in memory works without one.
fn install_store() -> Result<(), String> {
    static INSTALLED: OnceLock<Result<(), String>> = OnceLock::new();
    INSTALLED
        .get_or_init(|| {
            zbus_secret_service_keyring_store::Store::new()
                .map(|store| keyring_core::set_default_store(store))
                .map_err(|e| e.to_string())
        })
        .clone()
}

impl SecretStore for Keyring {
    fn get(&self, key: &str) -> Result<Option<String>, Error> {
        match self.entry(key)?.get_password() {
            Ok(secret) => Ok(Some(secret)),
            Err(keyring_core::Error::NoEntry) => Ok(None),
            Err(e) => Err(self.unavailable(e.to_string())),
        }
    }

    fn set(&self, key: &str, secret: &str) -> Result<(), Error> {
        self.entry(key)?
            .set_password(secret)
            .map_err(|e| self.unavailable(e.to_string()))
    }

    fn delete(&self, key: &str) -> Result<(), Error> {
        match self.entry(key)?.delete_credential() {
            Ok(()) | Err(keyring_core::Error::NoEntry) => Ok(()),
            Err(e) => Err(self.unavailable(e.to_string())),
        }
    }

    fn describe(&self) -> &'static str {
        "the OS keyring"
    }
}

/// Secrets kept in this process only: gone when it exits.
#[derive(Default)]
pub struct Memory(Mutex<HashMap<String, String>>);

impl SecretStore for Memory {
    fn get(&self, key: &str) -> Result<Option<String>, Error> {
        Ok(self.lock().get(key).cloned())
    }

    fn set(&self, key: &str, secret: &str) -> Result<(), Error> {
        self.lock().insert(key.to_owned(), secret.to_owned());
        Ok(())
    }

    fn delete(&self, key: &str) -> Result<(), Error> {
        self.lock().remove(key);
        Ok(())
    }

    fn describe(&self) -> &'static str {
        "memory (`secret_store = \"memory\"`)"
    }
}

impl Memory {
    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, String>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The key of the Steam refresh token for `steam_id`.
pub fn refresh_token_key(steam_id: u64) -> String {
    format!("refresh-token:{steam_id}")
}

/// The key of the browser web token for `steam_id`.
pub fn web_token_key(steam_id: u64) -> String {
    format!("web-token:{steam_id}")
}

#[cfg(test)]
mod tests;
