//! Which secret store gaki uses: the OS keyring, or memory.

use gaki_steam_session::{App, Keyring, Memory};
use std::sync::{Arc, OnceLock};

pub use gaki_steam_session::{SecretStore, refresh_token_key, web_token_key};

/// gaki, as the keyring and Steam's list of authorized devices know it.
pub const APP: App = App {
    name: "gaki",
    login_command: "gaki-cli login",
    keyring_hint: "gaki keeps tokens only there, never in a file. Start a Secret Service \
                   keyring (e.g. gnome-keyring or KeePassXC), or run `gaki-cli config set \
                   secret_store memory` to keep them in the running daemon only",
};

static STORE: OnceLock<Arc<dyn SecretStore>> = OnceLock::new();

/// The process's secret store: [`Memory`] when `GAKI_SECRET_STORE=memory`, `secret_store = "memory"` in
/// `config.toml` (or in unit tests), else the [`Keyring`].
pub fn session_store() -> Arc<dyn SecretStore> {
    let store = STORE.get_or_init(|| {
        let memory = cfg!(test)
            || std::env::var("GAKI_SECRET_STORE").is_ok_and(|v| v.eq_ignore_ascii_case("memory"))
            || crate::core::config::read_config_toml_lenient().secret_store
                == crate::config::SecretStoreKind::Memory;
        if memory {
            Arc::new(Memory::default())
        } else {
            Arc::new(Keyring::new(APP))
        }
    });
    Arc::clone(store)
}

/// The keyring item older gaki versions kept the `session.json` key in.
pub const LEGACY_SESSION_KEY: &str = "session-key";
